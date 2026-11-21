use clap::Parser;
use fuq::args::Args;

fn main() {
    let config = Args::parse();
    if let Err(e) = fuq::run(config) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
