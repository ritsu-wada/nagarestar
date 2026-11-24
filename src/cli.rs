use chrono::*;
use clap::{Parser, Subcommand};

use crate::models::*;

#[derive(Parser)]
#[command(
    name= "ns",
    after_help = format!("Local now: {}", Local::now().date_naive() /* .to_rfc3339() */)
)]
pub struct Cli {
    #[command(subcommand)]
    pub args: Option<Args>,
}

#[derive(Subcommand)]
pub enum Args {
    #[command(alias = "a")]
    Add { content: String },
    #[command(alias = "ls,l")] // alias for list
    List,
    #[command(alias = "d")]
    Delete { id: Option<i32> },
}
