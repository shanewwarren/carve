# CLI Interface Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The CLI interface provides a user-friendly command-line experience for splitting video files into audio chunks. It handles argument parsing, validation, and configuration with sensible defaults optimized for OpenAI Whisper API usage.

### Goals

- **Intuitive defaults** - Work out of the box for common Whisper API use case (25MB chunks, MP3 output)
- **Full configurability** - Allow users to customize chunk size, format, output location, and detection parameters
- **Clear feedback** - Provide progress indication and helpful error messages

### Non-Goals

- **GUI interface** - This is a CLI-only tool
- **Interactive mode** - All configuration via command-line arguments
- **Config file support** - Deferred to future version

---

## 2. Architecture

### Component Structure

```
src/
├── main.rs              # Entry point, CLI parsing
├── cli.rs               # Clap argument definitions
└── config.rs            # Validated configuration struct
```

### Data Flow

```
CLI Args → Clap Parser → Validation → Config struct → Processing pipeline
```

---

## 3. Core Types

### 3.1 CLI Arguments

```rust
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "carve")]
#[command(about = "Split video files into transcription-ready audio chunks")]
#[command(version)]
pub struct Args {
    /// Input video file path
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,

    /// Output directory (default: input filename without extension)
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Maximum chunk size in MB (default: 25 for Whisper API)
    #[arg(short = 's', long, default_value = "25")]
    pub max_size: u32,

    /// Output audio format
    #[arg(short, long, default_value = "mp3", value_parser = ["mp3", "m4a", "wav", "flac", "ogg", "webm"])]
    pub format: String,

    /// Audio bitrate in kbps (default: 64 for mp3, ignored for wav)
    #[arg(short, long)]
    pub bitrate: Option<u32>,

    /// Silence detection noise threshold in dB (default: -30)
    #[arg(long, default_value = "-30")]
    pub silence_threshold: i32,

    /// Minimum silence duration in seconds (default: 0.5)
    #[arg(long, default_value = "0.5")]
    pub silence_duration: f32,

    /// Disable silence detection (use fixed-interval splitting)
    #[arg(long)]
    pub no_silence_detection: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| input | PathBuf | Yes | Path to input video file |
| output | Option<PathBuf> | No | Output directory path |
| max_size | u32 | No | Maximum chunk size in MB |
| format | String | No | Output audio format |
| bitrate | Option<u32> | No | Audio bitrate in kbps |
| silence_threshold | i32 | No | Noise threshold for silence detection |
| silence_duration | f32 | No | Minimum silence duration |
| no_silence_detection | bool | No | Disable smart splitting |
| verbose | bool | No | Enable verbose output |

### 3.2 Config

Validated configuration after CLI parsing:

```rust
pub struct Config {
    pub input: PathBuf,
    pub output: PathBuf,
    pub max_chunk_bytes: u64,
    pub format: AudioFormat,
    pub bitrate_kbps: u32,
    pub silence_threshold_db: i32,
    pub silence_duration_secs: f32,
    pub use_silence_detection: bool,
    pub verbose: bool,
}

pub enum AudioFormat {
    Mp3,
    M4a,
    Wav,
    Flac,
    Ogg,
    Webm,
}
```

---

## 4. Behaviors

### 4.1 Default Output Directory

When `--output` is not specified, create a directory named after the input file:

```
input: /path/to/video.mp4
output: /path/to/video/
```

### 4.2 Default Bitrate Selection

| Format | Default Bitrate |
|--------|-----------------|
| mp3 | 64 kbps |
| m4a | 64 kbps |
| ogg | 64 kbps |
| webm | 64 kbps |
| flac | N/A (lossless) |
| wav | N/A (uncompressed) |

### 4.3 Input Validation

1. Verify input file exists
2. Verify input file is a supported video/audio format (via ffprobe)
3. Verify max_size is between 1 and 500 MB
4. Verify silence_threshold is between -60 and 0 dB
5. Verify silence_duration is between 0.1 and 5.0 seconds

---

## 5. Usage Examples

```bash
# Basic usage with defaults (25MB MP3 chunks)
carve video.mp4

# Custom chunk size and format
carve video.mp4 --max-size 20 --format m4a

# Custom output directory
carve video.mp4 --output ./chunks

# Higher quality audio
carve video.mp4 --bitrate 128

# Adjust silence detection sensitivity
carve video.mp4 --silence-threshold -25 --silence-duration 0.3

# Disable silence detection (fixed intervals)
carve video.mp4 --no-silence-detection

# Verbose output for debugging
carve video.mp4 --verbose
```

---

## 6. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Basic clap setup with input/output args | None | Low |
| 2 | Add format and size configuration | Phase 1 | Low |
| 3 | Add silence detection parameters | Phase 1 | Low |
| 4 | Validation and Config conversion | Phase 2, 3 | Medium |

---

## 7. Open Questions

- [ ] Should we support reading from stdin for piping?
- [x] Should we add a `--dry-run` flag to preview chunks without creating files? **Implemented in Task 14.1**
