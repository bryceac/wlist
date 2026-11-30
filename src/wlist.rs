use clap::Parser;

use crate::subcommand::SubCommand;

#[derive(Parser)]
#[clap(version = "0.3.3", author = "Bryce Campbell <tonyhawk2100@gmail.com>")]
pub struct WList {
    #[clap(subcommand)]
    pub subcommand: SubCommand
}
