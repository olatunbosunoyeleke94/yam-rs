# yam-rs 🥔

**A lightweight, fast Bitcoin P2P network explorer written in Rust.**

yam-rs connects directly to real Bitcoin nodes, measures latency, discovers user agents (Bitcoin Core versions), and gives you a clear view of the network from your location — no full node required.

Perfect for:
- Checking your connectivity to the Bitcoin network
- Finding the fastest peers for your node/wallet
- Seeing which Bitcoin Core versions are running worldwide
- Network research and diagnostics

Inspired by the original Yam tool (in Zig), but faster, safer, and built for the long term in Rust.

## Features (v1)

- Discover hundreds of live Bitcoin nodes via DNS seeds
- Full P2P handshake + ping/pong latency measurement
- User agent detection (e.g., `/Satoshi:29.0.0/`, Knots, custom builds)
- Beautiful colored terminal table with comfy-table
- Accurate stats: min, median, average, max latency
- CLI with Clap: `--count`, `--timeout`, `--top N`, `--output json`
  - `--count N` — number of nodes to scan
  - `--timeout N` — connection timeout in seconds
  - `--top N` — show only the N fastest nodes
  - `--output file.json` — export full results as pretty JSON
- JSON export of full results
- Zero dependencies on running a Bitcoin node

## Installation

```bash
cargo install --git https://github.com/yourusername/yam-rs.git


## Usage

```bash
# Basic scan (default 100 nodes)
yam-rs

# Scan 30 nodes
yam-rs --count 30

# Show only top 10 fastest
yam-rs --top 10

# Save results to JSON
yam-rs --output results.json

# Custom scan + top 15 + JSON
yam-rs --count 200 --timeout 10 --top 15 --output my_scan.json


## Example Output

yam-rs starting... 🚀

Scanning 30 nodes (timeout: 12s)

Discovered 294 unique peers

✓ 5.9.5.171 — 292ms — /Satoshi:27.1.0/
✓ 2.206.26.109 — 294ms — /Satoshi:28.1.0/
...

ALL RESULTS TABLE
╭──────┬────────────────┬──────────────┬────────────────────────╮
│ Rank ┆ IP Address     ┆ Latency (ms) ┆ Client                 │
╞══════╪════════════════╪══════════════╪════════════════════════╡
│ 1    ┆ 5.9.5.171      ┆ 292          ┆ /Satoshi:27.1.0/       │
│ 2    ┆ 2.206.26.109   ┆ 294          ┆ /Satoshi:28.1.0/       │
│ ...  ┆ ...            ┆ ...          ┆ ...                    │
╰──────┴────────────────┴──────────────┴────────────────────────╯

=== SUMMARY ===
Successful: 28/30
Latency stats (ms):
  Min:      292
  Median:      412
  Avg:      528.3
  Max:      1214

Results saved to scan_result.json

yam-rs scan complete! 🔥

## JSON Output Example (scan_result.json)

{
  "successful": 28,
  "total_requested": 30,
  "min_ms": 292,
  "median_ms": 458,
  "avg_ms": 528.3,
  "max_ms": 1214,
  "nodes": [
    {
      "ip": "5.9.5.171",
      "latency_ms": 292,
      "user_agent": "/Satoshi:30.0.0/"
    },
    ...
  ]
}


## Roadmap (v2)

- Geolocation
- Country flags
- Transaction propagation monitoring
- Historical logging


