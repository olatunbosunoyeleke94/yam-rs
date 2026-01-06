// src/p2p.rs

use bitcoin::consensus::{Decodable, Encodable};
use bitcoin::p2p::address::Address;
use bitcoin::p2p::message::{NetworkMessage, RawNetworkMessage};
use bitcoin::p2p::message_network::VersionMessage;
use bitcoin::p2p::ServiceFlags;
use bitcoin::Network;
use rand::Rng;
use std::io::Cursor;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{lookup_host, TcpStream};
use tokio::time::timeout;

const DNS_SEEDS: [&str; 9] = [
    "seed.bitcoin.sipa.be",
    "dnsseed.bluematt.me",
    "dnsseed.bitcoin.dashjr.org",
    "seed.bitcoinstats.com",
    "seed.bitcoin.jonasschnelli.ch",
    "seed.btc.petertodd.org",
    "seed.bitcoin.sprovoost.nl",
    "dnsseed.emzy.de",
    "seed.bitcoin.wiz.biz",
];

/// Discover reachable Bitcoin nodes using the official DNS seeds.
///
/// This function queries the 9 hardcoded Bitcoin DNS seeds on port 8333,
/// collects all resolved addresses, removes duplicates, and returns them
/// sorted.
///
/// # Returns
///
/// A `Vec<SocketAddr>` containing unique Bitcoin node addresses.
///
/// # Example
///
/// ```no_run
/// use yam_rs::discover_peers;
///
/// #[tokio::main]
/// async fn main() {
///     let peers = discover_peers().await;
///     println!("Discovered {} peers", peers.len());
/// }
/// ```
pub async fn discover_peers() -> Vec<SocketAddr> {
    let mut peers = Vec::new();

    for seed in DNS_SEEDS {
        let host = format!("{}:8333", seed);
        if let Ok(addrs) = lookup_host(host).await {
            peers.extend(addrs);
        }
    }

    peers.sort_unstable();
    peers.dedup();
    peers
}

/// Connect to a Bitcoin peer, complete the P2P handshake, extract the user agent,
/// measure round-trip latency via ping/pong, and return the results.
///
/// This function:
/// - Sends a `version` message
/// - Waits for the peer's `version` (to extract user agent) and `verack`
/// - Sends a `ping` and measures time until `pong`
/// - Returns latency in milliseconds and the peer's user agent string
///
/// # Arguments
///
/// * `peer` - The `SocketAddr` of the Bitcoin node to connect to
/// * `timeout_secs` - Maximum time to wait for the entire operation
///
/// # Returns
///
/// `Ok((latency_ms, user_agent))` on success, or `Err` on timeout or failure.
///
/// # Example
///
/// ```no_run
/// use yam_rs::connect_and_ping;
/// use std::net::SocketAddr;
///
/// #[tokio::main]
/// async fn main() {
///     let peer: SocketAddr = "1.2.3.4:8333".parse().unwrap();
///     match connect_and_ping(peer, 12).await {
///         Ok((latency, agent)) => {
///             println!("Latency: {}ms, Client: {}", latency, agent);
///         }
///         Err(e) => println!("Failed: {}", e),
///     }
/// }
/// ```
pub async fn connect_and_ping(
    peer: SocketAddr,
    timeout_secs: u64,
) -> Result<(u64, String), Box<dyn std::error::Error + Send + Sync>> {
    let result = timeout(Duration::from_secs(timeout_secs), async move {
        let mut stream = TcpStream::connect(peer).await?;

        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
        let version_nonce = rand::thread_rng().gen::<u64>();

        let local_addr: SocketAddr = "0.0.0.0:0".to_socket_addrs()?.next().unwrap();

        let version = VersionMessage::new(
            ServiceFlags::NETWORK,
            timestamp,
            Address::new(&peer, ServiceFlags::NONE),
            Address::new(&local_addr, ServiceFlags::NETWORK),
            version_nonce,
            "/yam-rs:0.1.0/".to_string(),
            0,
        );

        let raw_version = RawNetworkMessage::new(Network::Bitcoin.magic(), NetworkMessage::Version(version));
        let mut out_buf = Vec::new();
        raw_version.consensus_encode(&mut out_buf)?;
        stream.write_all(&out_buf).await?;

        let mut buf = [0u8; 8192];
        let mut received_verack = false;
        let mut user_agent = "/unknown/".to_string();

        while !received_verack {
            let n = stream.read(&mut buf).await?;
            if n == 0 {
                return Err("connection closed during handshake".into());
            }

            let data = &buf[..n];
            let mut offset = 0;

            while offset + 24 <= data.len() {
                let magic_u32 = u32::from_le_bytes(data[offset..offset + 4].try_into().map_err(|_| "bad magic")?);
                let expected_u32 = u32::from_le_bytes(Network::Bitcoin.magic().to_bytes());

                if magic_u32 != expected_u32 {
                    offset += 1;
                    continue;
                }

                let payload_len = u32::from_le_bytes(data[offset + 16..offset + 20].try_into().map_err(|_| "bad len")?) as usize;
                if offset + 24 + payload_len > data.len() {
                    break;
                }

                let cmd = String::from_utf8_lossy(&data[offset + 4..offset + 16])
                    .trim_end_matches('\0')
                    .to_string();

                if cmd == "version" {
                    let payload = &data[offset + 24..offset + 24 + payload_len];
                    let mut cursor = Cursor::new(payload);
                    if let Ok(vmsg) = VersionMessage::consensus_decode(&mut cursor) {
                        user_agent = vmsg.user_agent;
                    }
                } else if cmd == "verack" {
                    received_verack = true;
                    let verack = RawNetworkMessage::new(Network::Bitcoin.magic(), NetworkMessage::Verack);
                    let mut verack_bytes = Vec::new();
                    verack.consensus_encode(&mut verack_bytes)?;
                    stream.write_all(&verack_bytes).await?;
                }

                offset += 24 + payload_len;
            }
        }

        let ping_nonce = rand::thread_rng().gen::<u64>();
        let ping = RawNetworkMessage::new(Network::Bitcoin.magic(), NetworkMessage::Ping(ping_nonce));
        let mut ping_bytes = Vec::new();
        ping.consensus_encode(&mut ping_bytes)?;
        let start = Instant::now();
        stream.write_all(&ping_bytes).await?;

        let mut pong_received = false;
        let mut latency = 0u64;

        while !pong_received {
            let n = stream.read(&mut buf).await?;
            if n == 0 {
                return Err("connection closed before pong".into());
            }

            let data = &buf[..n];
            let mut offset = 0;

            while offset + 24 <= data.len() {
                let magic_u32 = u32::from_le_bytes(data[offset..offset + 4].try_into().map_err(|_| "bad magic")?);
                if magic_u32 != u32::from_le_bytes(Network::Bitcoin.magic().to_bytes()) {
                    offset += 1;
                    continue;
                }

                let payload_len = u32::from_le_bytes(data[offset + 16..offset + 20].try_into().map_err(|_| "bad len")?) as usize;
                if offset + 24 + payload_len > data.len() {
                    break;
                }

                let cmd = String::from_utf8_lossy(&data[offset + 4..offset + 16])
                    .trim_end_matches('\0')
                    .to_string();

                if cmd == "pong" && payload_len == 8 {
                    let recv_nonce = u64::from_le_bytes(data[offset + 24..offset + 32].try_into().map_err(|_| "bad nonce")?);
                    if recv_nonce == ping_nonce {
                        pong_received = true;
                        latency = start.elapsed().as_millis() as u64;
                    }
                }

                offset += 24 + payload_len;
            }
        }

        Ok((latency, user_agent))
    })
    .await;

    result.unwrap_or(Err("timeout".into()))
}
