mod cli;
mod config;
mod error;
mod extraction;
mod ingestion;
mod output;
mod planning;
mod silence;
mod upgrade;

use clap::Parser;
use cli::{Cli, Command};
use config::Config;
use error::Result;
use extraction::extract_all_chunks;
use ingestion::{probe_file, MediaInfo};
use output::{
    Manifest, ManifestChunk, ManifestConfig, ManifestInput, ManifestSummary, OutputManager,
};
use planning::plan_chunks;
use silence::SilenceDetector;

fn main() {
    // Parse command-line arguments
    let cli = Cli::parse();

    // Resolve the command (handles backward compatibility)
    match cli.resolve_command() {
        Some(Command::Split(args)) => {
            // Split command: validate and run the processing pipeline
            let config = match Config::from_args(args) {
                Ok(config) => config,
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            };

            if let Err(e) = run_pipeline(&config) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Some(Command::Upgrade(args)) => {
            // Upgrade command: check for and install updates
            if let Err(e) = run_upgrade(args.check) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        None => {
            // No command and no input file - show help
            eprintln!("No input file specified.");
            eprintln!();
            eprintln!("Usage: carve <INPUT> [OPTIONS]");
            eprintln!("       carve split <INPUT> [OPTIONS]");
            eprintln!("       carve upgrade [--check]");
            eprintln!();
            eprintln!("For more information, try '--help'.");
            std::process::exit(1);
        }
    }
}

/// Runs the upgrade command.
///
/// If `check_only` is true, only displays version information.
/// Otherwise, downloads and installs the latest version.
fn run_upgrade(check_only: bool) -> Result<()> {
    // Check for updates
    let info = upgrade::check_for_update()?;

    if check_only {
        // Just display version information
        info.print_check_result();
        return Ok(());
    }

    // Display version comparison
    println!("Current version: v{}", info.current_version);
    println!("Latest version:  v{}", info.latest_version);

    if !info.is_update_available {
        if info.current_version > info.latest_version {
            println!("You're running a development version ahead of the latest release.");
        } else {
            println!("You're already running the latest version.");
        }
        return Ok(());
    }

    // Get the download URL
    let download_url = info.download_url.ok_or_else(|| {
        let target = upgrade::get_platform_target();
        error::CarveError::UpgradeNoBinary {
            os: target.clone(),
            arch: target,
        }
    })?;

    println!();
    println!("Downloading...");

    // Download and extract the new binary
    let new_binary = upgrade::download_and_extract(&download_url)?;

    println!("Installing...");

    // Replace the current binary
    upgrade::replace_binary(&new_binary)?;

    println!();
    println!("Successfully upgraded to v{}!", info.latest_version);

    Ok(())
}

/// Main processing pipeline that orchestrates all stages of carve.
///
/// Pipeline stages:
/// 1. Parse CLI args → Config (done before this function)
/// 2. Probe input → MediaInfo
/// 3. Detect silence (if enabled) → Vec<SilenceInterval>
/// 4. Plan chunks → ChunkPlan
/// 5. Prepare output directory
/// 6. Extract all chunks
/// 7. Generate manifest
/// 8. Print summary
fn run_pipeline(config: &Config) -> Result<()> {
    // Print configuration in verbose mode
    if config.verbose {
        print_config(config);
    }

    // Stage 1: Print start message
    println!("Processing: {}", config.input.display());

    // Stage 2: Probe input file with ffprobe
    if config.verbose {
        println!("Probing input file...");
    }
    let json_output = probe_file(&config.input, config.verbose)?;
    let media_info = MediaInfo::from_ffprobe_json(&config.input, &json_output)?;

    println!(
        "Input: {} ({:.1}s, {})",
        config.input.display(),
        media_info.duration_secs,
        media_info.audio_codec
    );

    // Stage 3: Detect silence (if enabled)
    let silence_intervals = if config.use_silence_detection {
        // Show silence detection in progress
        if config.verbose {
            println!(
                "Detecting silence (threshold: {}dB, duration: {}s)...",
                config.silence_threshold_db, config.silence_duration_secs
            );
        } else {
            print!("Detecting silence...");
            use std::io::Write;
            std::io::stdout().flush().ok();
        }
        let detector = SilenceDetector::new(
            config.silence_threshold_db,
            config.silence_duration_secs,
        );
        let intervals = detector.detect(&config.input, config.verbose)?;
        if config.verbose {
            println!("Found {} silence intervals", intervals.len());
        } else {
            println!(" found {} intervals", intervals.len());
        }
        intervals
    } else {
        if config.verbose {
            println!("Silence detection disabled, using fixed-interval splitting");
        }
        vec![]
    };

    // Stage 4: Plan chunks
    if config.verbose {
        println!("Planning chunks...");
    }
    let chunk_plan = plan_chunks(
        media_info.duration_secs,
        config.max_chunk_bytes,
        config.bitrate_kbps,
        &silence_intervals,
        0.1, // 10% tolerance for silence search
    );

    if config.verbose {
        println!(
            "Planned {} chunks ({} silence splits, {} forced splits)",
            chunk_plan.chunk_count(),
            chunk_plan.silence_splits,
            chunk_plan.forced_splits
        );

        // Print detailed chunk information
        println!("  Chunk details:");
        let mut silence_split_budget = chunk_plan.silence_splits;
        for (i, chunk) in chunk_plan.chunks.iter().enumerate() {
            // Determine split type (same logic as build_manifest)
            let split_type = if i == 0 {
                "start"
            } else if silence_split_budget > 0 {
                silence_split_budget -= 1;
                "silence"
            } else {
                "forced"
            };

            println!(
                "    [{:3}] {:.2}s - {:.2}s (duration: {:.2}s, est. {:.2} MB, split: {})",
                i + 1,
                chunk.start,
                chunk.end,
                chunk.duration(),
                chunk.estimated_size_bytes as f64 / 1_000_000.0,
                split_type
            );
        }
    }

    // Handle edge case: no chunks to create
    if chunk_plan.chunks.is_empty() {
        println!("No chunks to create (input file may be empty)");
        return Ok(());
    }

    // Dry-run mode: print chunk plan preview without creating files
    if config.dry_run {
        print_dry_run_preview(&chunk_plan, config);
        return Ok(());
    }

    // Stage 5: Prepare output directory
    if config.verbose {
        println!("Preparing output directory: {}", config.output.display());
        if config.overwrite {
            println!("  (overwrite mode enabled)");
        }
    }
    let output_manager = OutputManager::new(config.output.clone(), config.overwrite);
    output_manager.prepare()?;

    // Stage 6: Extract all chunks
    println!(
        "Extracting {} chunks to {}...",
        chunk_plan.chunk_count(),
        config.output.display()
    );
    let extraction_results = extract_all_chunks(
        &config.input,
        &chunk_plan.chunks,
        &config.output,
        config.format,
        config.bitrate_kbps,
        config.max_chunk_bytes,
        config.verbose,
    )?;

    // Stage 7: Generate manifest
    if config.verbose {
        println!("Generating manifest...");
    }
    let manifest = build_manifest(
        config,
        &media_info,
        &chunk_plan,
        &extraction_results,
    );
    output_manager.write_manifest(&manifest)?;

    // Stage 8: Print summary
    print_summary(&manifest, &config.output, config.verbose);

    Ok(())
}

/// Prints the configuration details in verbose mode.
fn print_config(config: &Config) {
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
        println!("    Threshold: {} dB", config.silence_threshold_db);
        println!("    Duration: {} seconds", config.silence_duration_secs);
    }
    println!();
}

/// Builds the manifest from extraction results.
fn build_manifest(
    config: &Config,
    media_info: &MediaInfo,
    chunk_plan: &planning::ChunkPlan,
    extraction_results: &[extraction::ExtractionResult],
) -> Manifest {
    // Create timestamp for manifest
    let created_at = chrono_timestamp();

    // Build input section
    let input = ManifestInput::new(
        config.input.display().to_string(),
        media_info.duration_secs,
        media_info.format_name.clone(),
    );

    // Build config section
    let manifest_config = ManifestConfig::new(
        (config.max_chunk_bytes / 1_000_000) as u32,
        config.format.to_string(),
        Some(config.bitrate_kbps),
        config.use_silence_detection,
    );

    // Build chunks section
    // Determine split type for each chunk based on whether it was a silence split or forced split
    // The first chunk doesn't have a "split" before it, so we track splits as we go
    let mut manifest_chunks = Vec::with_capacity(extraction_results.len());
    let mut silence_split_budget = chunk_plan.silence_splits;

    for (i, result) in extraction_results.iter().enumerate() {
        let chunk = &chunk_plan.chunks[i];
        let filename = format!("chunk_{:03}.{}", i + 1, config.format.extension());

        // Determine split type: the split is what happened BEFORE this chunk
        // First chunk has no preceding split
        // For subsequent chunks, we consume from silence_split_budget first
        let split_type = if i == 0 {
            "start".to_string()
        } else if silence_split_budget > 0 {
            silence_split_budget -= 1;
            "silence".to_string()
        } else {
            "forced".to_string()
        };

        manifest_chunks.push(ManifestChunk::new(
            i,
            filename,
            chunk.start,
            chunk.end,
            result.actual_size_bytes,
            split_type,
        ));
    }

    // Build summary section
    let chunk_sizes: Vec<u64> = extraction_results
        .iter()
        .map(|r| r.actual_size_bytes)
        .collect();
    let summary = ManifestSummary::from_chunk_sizes(
        &chunk_sizes,
        chunk_plan.silence_splits,
        chunk_plan.forced_splits,
    );

    Manifest::with_current_version(created_at, input, manifest_config, manifest_chunks, summary)
}

/// Generates an ISO 8601 timestamp for the current time.
fn chrono_timestamp() -> String {
    // Simple timestamp generation without external chrono dependency
    // Format: YYYY-MM-DDTHH:MM:SSZ
    use std::time::{SystemTime, UNIX_EPOCH};

    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();

    // Calculate date/time components (simplified UTC calculation)
    let days = secs / 86400;
    let remaining = secs % 86400;
    let hours = remaining / 3600;
    let minutes = (remaining % 3600) / 60;
    let seconds = remaining % 60;

    // Calculate year, month, day from days since epoch (1970-01-01)
    let (year, month, day) = days_to_ymd(days);

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hours, minutes, seconds
    )
}

/// Converts days since Unix epoch to year, month, day.
fn days_to_ymd(days: u64) -> (u32, u32, u32) {
    // Days since 1970-01-01
    let mut remaining_days = days as i64;
    let mut year = 1970;

    // Find the year
    loop {
        let days_in_year = if is_leap_year(year) { 366 } else { 365 };
        if remaining_days < days_in_year {
            break;
        }
        remaining_days -= days_in_year;
        year += 1;
    }

    // Find the month
    let days_in_months: [i64; 12] = if is_leap_year(year) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut month = 1;
    for days_in_month in days_in_months.iter() {
        if remaining_days < *days_in_month {
            break;
        }
        remaining_days -= days_in_month;
        month += 1;
    }

    let day = remaining_days as u32 + 1;

    (year, month, day)
}

/// Checks if a year is a leap year.
fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// Prints a summary of the extraction.
fn print_summary(manifest: &Manifest, output_dir: &std::path::Path, verbose: bool) {
    println!();
    println!("Complete!");
    println!("  Chunks created: {}", manifest.summary.total_chunks);
    println!(
        "  Total size: {:.2} MB",
        manifest.summary.total_size_bytes as f64 / 1_000_000.0
    );

    if verbose {
        println!(
            "  Silence splits: {}",
            manifest.summary.silence_splits
        );
        println!(
            "  Forced splits: {}",
            manifest.summary.forced_splits
        );
        println!(
            "  Largest chunk: {:.2} MB",
            manifest.summary.largest_chunk_bytes as f64 / 1_000_000.0
        );
        println!(
            "  Smallest chunk: {:.2} MB",
            manifest.summary.smallest_chunk_bytes as f64 / 1_000_000.0
        );
    }

    println!("  Output: {}", output_dir.display());
    println!("  Manifest: {}/manifest.json", output_dir.display());
}

/// Prints a preview of the chunk plan in dry-run mode.
fn print_dry_run_preview(chunk_plan: &planning::ChunkPlan, config: &Config) {
    println!();
    println!("=== DRY RUN - No files will be created ===");
    println!();
    println!("Chunk Plan Preview:");
    println!("  Total chunks: {}", chunk_plan.chunk_count());
    println!("  Silence splits: {}", chunk_plan.silence_splits);
    println!("  Forced splits: {}", chunk_plan.forced_splits);
    println!("  Output format: {}", config.format);
    println!("  Output directory: {}", config.output.display());
    println!();

    // Calculate total estimated size
    let total_estimated_bytes: u64 = chunk_plan
        .chunks
        .iter()
        .map(|c| c.estimated_size_bytes)
        .sum();

    println!("Chunks:");
    let mut silence_split_budget = chunk_plan.silence_splits;
    for (i, chunk) in chunk_plan.chunks.iter().enumerate() {
        // Determine split type (same logic as build_manifest)
        let split_type = if i == 0 {
            "start"
        } else if silence_split_budget > 0 {
            silence_split_budget -= 1;
            "silence"
        } else {
            "forced"
        };

        let filename = format!("chunk_{:03}.{}", i + 1, config.format.extension());
        println!(
            "  [{:3}] {} | {:.2}s - {:.2}s | duration: {:.2}s | ~{:.2} MB | split: {}",
            i + 1,
            filename,
            chunk.start,
            chunk.end,
            chunk.duration(),
            chunk.estimated_size_bytes as f64 / 1_000_000.0,
            split_type
        );
    }

    println!();
    println!("Summary:");
    println!(
        "  Total estimated size: {:.2} MB",
        total_estimated_bytes as f64 / 1_000_000.0
    );
    println!(
        "  Max chunk size limit: {} MB",
        config.max_chunk_bytes / 1_000_000
    );
    println!();
    println!("Run without --dry-run to create these files.");
}
