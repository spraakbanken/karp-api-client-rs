#[derive(Debug, clap::Parser)]
pub struct Args {
    #[clap(subcommand)]
    pub cmd: Command,
}

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Query(Query),
}

#[derive(Debug, clap::Args)]
pub struct Query {
    pub resources: String,
}
