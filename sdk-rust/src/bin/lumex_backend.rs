//! Runs a Lumex backend written in Lumex: `lumex_backend <project-root> <entry.lumex>`.
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(args.get(1).cloned().unwrap_or_else(|| ".".to_string()));
    let entry = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| "backend_main.lumex".to_string());
    if let Err(error) = lumex_sdk::lumex_native::run_backend_server(&root, &entry) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
