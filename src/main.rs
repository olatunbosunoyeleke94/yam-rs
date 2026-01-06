// src/main.rs

use yam_rs::{connect_and_ping, discover_peers};
use clap::Parser;
use colored::*;
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Color as TableColor, ContentArrangement, Table};
use serde::{Deserialize, Serialize};
use std::fs;
use tokio::task::JoinHandle;

#[derive(Parser, Debug)]
#[command(version, about = "Bitcoin P2P network explorer — discover nodes, measure latency, show versions")]
struct Args {
    #[arg(short, long, default_value_t = 100)]
    count: usize,

    #[arg(short, long, default_value_t = 12)]
    timeout: u64,

    #[arg(long, default_value_t = 0)]
    top: usize,

    #[arg(short, long)]
    output: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct NodeResult {
    ip: String,
    latency_ms: u64,
    user_agent: String,
}

#[derive(Serialize)]
struct ScanSummary {
    successful: usize,
    total_requested: usize,
    min_ms: u64,
    median_ms: u64,
    avg_ms: f64,
    max_ms: u64,
    nodes: Vec<NodeResult>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    println!("{}", "yam-rs starting... 🚀".bold().cyan());
    println!();

    println!(
        "{} {} {} {}",
        "Scanning".bold().yellow(),
        args.count.to_string().bold().white(),
        "nodes".bold().yellow(),
        format!("(timeout: {}s)", args.timeout).bold().white()
    );
    println!();

    let peers = discover_peers().await;
    println!(
        "{} {} {}",
        "Discovered".bold().green(),
        peers.len().to_string().bold().magenta(),
        "unique peers".bold().green()
    );
    println!();

    if peers.is_empty() {
        println!("{}", "No peers found — check your internet connection.".red().bold());
        return;
    }

    let mut tasks: Vec<JoinHandle<Option<NodeResult>>> = Vec::new();

    for &peer in peers.iter().take(args.count) {
        let timeout_secs = args.timeout;
        let task = tokio::spawn(async move {
            match connect_and_ping(peer, timeout_secs).await {
                Ok((latency, user_agent)) => Some(NodeResult {
                    ip: peer.ip().to_string(),
                    latency_ms: latency,
                    user_agent,
                }),
                Err(_) => None,
            }
        });
        tasks.push(task);
    }

    let mut results: Vec<NodeResult> = Vec::new();
    let mut success_count = 0;

    for task in tasks {
        if let Ok(Some(node)) = task.await {
            let latency_color = if node.latency_ms < 300 {
                colored::Color::Green
            } else if node.latency_ms < 600 {
                colored::Color::Yellow
            } else {
                colored::Color::Red
            };

            println!(
                "{} {} — {} — {}",
                "✓".bold().green(),
                node.ip.bold().white(),
                format!("{}ms", node.latency_ms).bold().color(latency_color),
                node.user_agent.bold().magenta()
            );

            results.push(node);
            success_count += 1;
        }
    }

    results.sort_by_key(|r| r.latency_ms);

    let display_count = if args.top > 0 {
        args.top.min(results.len())
    } else {
        results.len()
    };

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Rank").fg(TableColor::Cyan),
            Cell::new("IP Address").fg(TableColor::Cyan),
            Cell::new("Latency (ms)").fg(TableColor::Cyan),
            Cell::new("Client").fg(TableColor::Cyan),
        ]);

    for (i, node) in results.iter().take(display_count).enumerate() {
        let rank = i + 1;
        let latency_color = if node.latency_ms < 300 {
            TableColor::Green
        } else if node.latency_ms < 600 {
            TableColor::Yellow
        } else {
            TableColor::Red
        };

        table.add_row(vec![
            Cell::new(rank.to_string()).fg(TableColor::White),
            Cell::new(&node.ip).fg(TableColor::White),
            Cell::new(node.latency_ms.to_string()).fg(latency_color),
            Cell::new(&node.user_agent).fg(TableColor::Magenta),
        ]);
    }

    println!();
    if args.top > 0 {
        println!("{}", format!("TOP {} FASTEST NODES", display_count).bold().underline().cyan());
    } else {
        println!("{}", "ALL RESULTS TABLE".bold().underline().cyan());
    }
    println!("{}", table);

    if !results.is_empty() {
        let min = results[0].latency_ms;
        let max = results.last().unwrap().latency_ms;
        let sum: u64 = results.iter().map(|r| r.latency_ms).sum();
        let avg = sum as f64 / results.len() as f64;
        let median = results[results.len() / 2].latency_ms;

        println!();
        println!("{}", "=== SUMMARY ===".bold().underline().cyan());
        println!(
            "{} {}/{}",
            "Successful:".bold().white(),
            success_count.to_string().bold().green(),
            args.count.to_string().bold().white()
        );
        println!("{}", "Latency stats (ms):".bold().white());
        println!("  {} {:>8}", "Min:".bold().cyan(), min.to_string().green().bold());
        println!("  {} {:>8}", "Median:".bold().cyan(), median.to_string().yellow().bold());
        println!("  {} {:>8}", "Avg:".bold().cyan(), format!("{:.1}", avg).white().bold());
        println!("  {} {:>8}", "Max:".bold().cyan(), max.to_string().red().bold());
    }

    if let Some(path) = &args.output {
        let sum_for_json: u64 = results.iter().map(|r| r.latency_ms).sum();
        let avg_for_json = if results.is_empty() { 0.0 } else { sum_for_json as f64 / results.len() as f64 };

        let summary = ScanSummary {
            successful: success_count,
            total_requested: args.count,
            min_ms: results.first().map_or(0, |r| r.latency_ms),
            median_ms: results.get(results.len() / 2).map_or(0, |r| r.latency_ms),
            avg_ms: avg_for_json,
            max_ms: results.last().map_or(0, |r| r.latency_ms),
            nodes: results.clone(),
        };

        match fs::write(path, serde_json::to_string_pretty(&summary).unwrap()) {
            Ok(_) => println!("\n{} Results saved to {}", "✔".green().bold(), path.bold().white()),
            Err(e) => eprintln!("\n{} Failed to save JSON: {}", "✗".red().bold(), e),
        }
    }

    println!();
    println!("{}", "yam-rs scan complete! 🔥".bold().magenta());
}
