#![allow(dead_code, unused_imports)]
#![recursion_limit = "256"]

// Dedicated test harness for the code indexer and Qdrant/PostgreSQL integrity
// proofs. It intentionally excludes the unrelated observe/dashboard runtime so
// indexer proofs can compile and run independently of that application surface.

#[path = "../atomic_file.rs"]
mod atomic_file;
#[path = "../cli.rs"]
mod cli;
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
#[path = "../qdrant.rs"]
mod qdrant;
#[path = "../resource_governor.rs"]
mod resource_governor;
#[path = "../resource_governor_config.rs"]
mod resource_governor_config;
#[path = "../syntax.rs"]
mod syntax;

fn main() {}
