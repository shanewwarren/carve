mod cli;
mod config;
mod error;
mod extraction;
mod ingestion;
mod output;
mod planning;
mod silence;

use clap::Parser;
use cli::Args;
use config::Config;

fn main() {
    // Parse command-line arguments
    let args = Args::parse();

    // Validate arguments and create configuration
    let config = match Config::from_args(args) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    // Print configuration in verbose mode
    if config.verbose {
        println!("Configuration:");
        println!("  Input: {}", config.input.display());
        println!("  Output: {}", config.output.display());
        println!(
            "  Max chunk size: {} MB ({} bytes)",
            config.max_chunk_bytes / 1_000_000,
            config.max_chunk_bytes
        );
        println!("  Format: {}", config.format);
        println!("  Bitrate: {} kbps", config.bitrate_kbps);
        println!(
            "  Silence detection: {}",
            if config.use_silence_detection {
                "enabled"
            } else {
                "disabled"
            }
        );
        if config.use_silence_detection {
            println!(
                "    Threshold: {} dB",
                config.silence_threshold_db
            );
            println!(
                "    Duration: {} seconds",
                config.silence_duration_secs
            );
        }
        println!();
    }

    // TODO: Implement processing pipeline
    println!("Carve: Ready to process {}", config.input.display());
    println!("Output will be written to: {}", config.output.display());
}
