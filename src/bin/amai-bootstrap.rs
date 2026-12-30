#![recursion_limit = "256"]
#![allow(dead_code, unused_imports)]

#[path = "../atomic_file.rs"]
mod atomic_file;
#[path = "../bootstrap.rs"]
mod bootstrap;
#[path = "../bootstrap_compact.rs"]
mod bootstrap_compact;
#[path = "../cli.rs"]
mod cli;
#[path = "../compatibility.rs"]
mod compatibility;
#[path = "../config.rs"]
mod config;
#[path = "../edge_cache.rs"]
mod edge_cache;
#[path = "../embed.rs"]
mod embed;
#[path = "../indexer.rs"]
mod indexer;
#[path = "../language.rs"]
mod language;
#[path = "../memory_card_decay.rs"]
mod memory_card_decay;
#[path = "../memory_ranking.rs"]
mod memory_ranking;
#[path = "../nats.rs"]
mod nats;
#[path = "../observability_policy.rs"]
mod observability_policy;
#[path = "../postgres.rs"]
mod postgres;
#[path = "../profiles.rs"]
mod profiles;
#[path = "../qdrant.rs"]
mod qdrant;
#[path = "../resource_governor.rs"]
mod resource_governor;
#[path = "../resource_governor_config.rs"]
mod resource_governor_config;
#[path = "../s3.rs"]
mod s3;
#[path = "../syntax.rs"]
mod syntax;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let args = bootstrap_compact::parse_args(std::env::args().skip(1).collect::<Vec<_>>())?;
    bootstrap_compact::run(args).await
}
