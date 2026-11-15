pub mod args;

use clap::Parser;
use uniq::args::Args;

fn main() {
    let config = Args::parse();
    if let Err(e) = uniq::run(config) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
