// src/lib.rs

//! # yam-rs 🥔
//!
//! A fast, lightweight Bitcoin P2P network explorer written in Rust.
//!
//! yam-rs connects directly to Bitcoin nodes, measures latency, extracts user agents
//! (Bitcoin Core versions), and displays results in a beautiful terminal table —
//! all without running a full Bitcoin node.
//!
//! ## Features
//! - Peer discovery via DNS seeds
//! - Full P2P handshake and ping/pong latency measurement
//! - User agent detection (e.g., `/Satoshi:30.0.0/`)
//! - Colored terminal output with ranking
//! - Accurate statistics (min, median, average, max)
//! - JSON export with `--output`
//! - Professional CLI with `--count`, `--timeout`, `--top N`
//!
//! ## Quick Example
//! ```bash
//! yam-rs --count 30 --top 10 --output results.json
//! ```
//!
//! See the [GitHub repository](https://github.com/yourusername/yam-rs) for more.

pub mod p2p;

pub use p2p::{connect_and_ping, discover_peers};
