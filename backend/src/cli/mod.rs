use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "tx_sure", about = "Stellar transaction verifier")]
pub struct Cli {
    #[arg(long, global = true, default_value = "https://horizon-testnet.stellar.org")]
    pub horizon_url: String,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Verify {
        #[arg(long)]
        from: String,

        #[arg(long)]
        to: String,

        #[arg(long)]
        amount: f64,
        
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    Wait {
        #[arg(long)]
        from: String,

        #[arg(long)]
        to: String,

        #[arg(long)]
        amount: f64,

        #[arg(long, default_value_t = 60)]
        timeout: u64,

        #[arg(long, default_value_t = false)]
        json: bool,
    },
}

pub fn parse_args() -> Cli {
    Cli::parse()
}