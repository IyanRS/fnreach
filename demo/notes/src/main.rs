//! notes: a tiny note keeper, built top-down from fnreach.toml.

pub mod cli;
pub mod model;
pub mod storage;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = match cli::parse(&args) {
        Ok(c) => c,
        Err(usage) => {
            eprintln!("{usage}");
            std::process::exit(2);
        }
    };
    if let Err(e) = cli::run(cmd) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
