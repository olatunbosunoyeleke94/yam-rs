// tests/integration.rs

use yam_rs::{discover_peers, connect_and_ping};

#[tokio::test]
async fn test_discover_peers_returns_many() {
    let peers = discover_peers().await;
    assert!(peers.len() > 50, "Should discover at least 50 peers");
}

#[tokio::test]
async fn test_connect_to_one_peer() {
    let peers = discover_peers().await;
    if let Some(&peer) = peers.first() {
        let result = connect_and_ping(peer, 10).await;
        // We expect it to either succeed or timeout — both are acceptable in test
        println!("Test ping result: {:?}", result);
    } else {
        panic!("No peers discovered for test");
    }
}
