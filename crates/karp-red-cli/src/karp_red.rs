use clap::Parser;

use crate::core::Command;

mod core;
mod options;
mod query;

#[tokio::main]
async fn main() {
    let args = options::Args::parse();
    dbg!(&args);
    match args.cmd {
        options::Command::Query(cmd) => cmd.execute().await,
    }
}
