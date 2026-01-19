# Implementation Plan

**Generated:** 2026-01-18
**Updated:** 2026-01-18
**Based on:** specs/*.md
**Status:** Cargo project initialized, zero functional implementation

## Overview

The Carve project has comprehensive specifications and a minimal project skeleton. Cargo.toml exists with all dependencies declared, and src/main.rs contains a placeholder "Hello, carve!" program. This plan covers implementing all functionality from scratch based on the six complete specifications.

---

## Gap Analysis Summary

| Component | Spec Status | Implementation Status |
|-----------|-------------|----------------------|
| CLI Interface | Complete | ❌ Not started |
| Video Ingestion | Complete | ❌ Not started |
| Silence Detection | Complete | ❌ Not started |
| Chunk Planning | Complete | ❌ Not started |
| Audio Extraction | Complete | ❌ Not started |
| Output Management | Complete | ❌ Not started |

**Total Gaps Identified:** 6 major components, ~25 individual tasks

---

## Priority 1: Project Foundation

These tasks establish the basic project structure and must be completed first.

### 1.1 Create Cargo.toml ✅
- **Status:** COMPLETE
- **Refs:** specs/cli-interface.md, CLAUDE.md
- **Dependencies:** none
- **Complexity:** low
- **Description:** Initialize Cargo project with required dependencies:
  - `clap` with derive feature for CLI parsing
  - `serde` and `serde_json` for manifest serialization
  - `thiserror` for error handling
  - `regex` for silence detection parsing

### 1.2 Create project directory structure
- **Refs:** CLAUDE.md (Architecture section)
- **Dependencies:** 1.1
- **Complexity:** low
- **Description:** Create module skeleton:
  ```
  src/
  ├── main.rs
  ├── cli.rs
  ├── config.rs
  ├── error.rs
  ├── ingestion/
  │   └── mod.rs
  ├── silence/
  │   └── mod.rs
  ├── planning/
  │   └── mod.rs
  ├── extraction/
  │   └── mod.rs
  └── output/
      └── mod.rs
  ```

### 1.3 Implement error types
- **Refs:** All specs (error handling sections)
- **Dependencies:** 1.1, 1.2
- **Complexity:** low
- **Description:** Create unified error type using `thiserror` that covers:
  - Input validation errors
  - ffprobe/ffmpeg execution errors
  - Parsing errors
  - IO errors
  - Configuration errors

---

## Priority 2: CLI and Configuration

Core user interface that all other components depend on.

### 2.1 Implement AudioFormat enum
- **Refs:** specs/cli-interface.md, specs/audio-extraction.md
- **Dependencies:** 1.2
- **Complexity:** low
- **Description:** Create `AudioFormat` enum with variants: Mp3, M4a, Wav, Flac, Ogg, Webm. Include methods:
  - `extension() -> &str`
  - `codec() -> &str`
  - `default_bitrate() -> Option<u32>`
  - Implement `FromStr` and `Display` for clap integration

### 2.2 Implement CLI argument parsing
- **Refs:** specs/cli-interface.md
- **Dependencies:** 1.2, 2.1
- **Complexity:** low
- **Description:** Create `Args` struct with clap derive:
  - `input: PathBuf` (required positional)
  - `--output/-o: Option<PathBuf>`
  - `--max-size/-s: u32` (default 25)
  - `--format/-f: AudioFormat` (default Mp3)
  - `--bitrate/-b: Option<u32>`
  - `--silence-threshold: f32` (default -30.0)
  - `--silence-duration: f32` (default 0.5)
  - `--no-silence-detection: bool`
  - `--verbose/-v: bool`

### 2.3 Implement Config validation
- **Refs:** specs/cli-interface.md (Validation section)
- **Dependencies:** 2.2
- **Complexity:** low
- **Description:** Create `Config` struct that validates Args:
  - Input file exists
  - max_size: 1-500 MB
  - silence_threshold: -60 to 0 dB
  - silence_duration: 0.1-5.0 seconds
  - Resolve output directory path (default: input filename without extension)

### 2.4 Implement basic main.rs with CLI
- **Refs:** specs/cli-interface.md
- **Dependencies:** 2.2, 2.3
- **Complexity:** low
- **Description:** Wire up CLI parsing and config validation in main.rs. Print parsed config in verbose mode. This creates a runnable binary for testing CLI behavior.

---

## Priority 3: Video Ingestion

Required for understanding input files and estimating chunk sizes.

### 3.1 Implement ffprobe subprocess execution
- **Refs:** specs/video-ingestion.md
- **Dependencies:** 1.3
- **Complexity:** low
- **Description:** Create function to run ffprobe:
  ```bash
  ffprobe -v quiet -print_format json -show_format -show_streams <input>
  ```
  Capture stdout, handle non-zero exit codes.

### 3.2 Implement MediaInfo struct and parsing
- **Refs:** specs/video-ingestion.md
- **Dependencies:** 3.1
- **Complexity:** medium
- **Description:** Create `MediaInfo` struct with fields:
  - `path: PathBuf`
  - `duration_secs: f64`
  - `audio_codec: String`
  - `sample_rate: u32`
  - `channels: u8`
  - `bit_rate: Option<u64>`
  - `format_name: String`

  Parse ffprobe JSON output, find first audio stream, extract metadata.

### 3.3 Implement input validation via ffprobe
- **Refs:** specs/video-ingestion.md (Validation section)
- **Dependencies:** 3.2
- **Complexity:** low
- **Description:** Validate:
  - At least one audio stream exists
  - Duration > 0
  - Sample rate > 0
  - Provide actionable error messages

### 3.4 Implement duration estimation
- **Refs:** specs/video-ingestion.md, specs/chunk-planning.md
- **Dependencies:** 3.2
- **Complexity:** low
- **Description:** Add method to estimate chunk duration given max size and bitrate:
  ```
  target_duration = (max_size_bytes * 8) / bits_per_second
  ```
  Apply 10-15% safety margin.

---

## Priority 4: Silence Detection

Enables intelligent splitting at natural break points.

### 4.1 Implement SilenceInterval type
- **Refs:** specs/silence-detection.md
- **Dependencies:** 1.2
- **Complexity:** low
- **Description:** Create `SilenceInterval` struct:
  - `start: f64`
  - `end: f64`
  - Methods: `duration()`, `midpoint()`, `contains(timestamp)`

### 4.2 Implement silence detection subprocess
- **Refs:** specs/silence-detection.md
- **Dependencies:** 1.3, 4.1
- **Complexity:** medium
- **Description:** Run ffmpeg with silencedetect filter:
  ```bash
  ffmpeg -i <input> -af silencedetect=noise=<threshold>dB:d=<duration> -f null - 2>&1
  ```
  Capture stderr for parsing.

### 4.3 Implement silence output parsing
- **Refs:** specs/silence-detection.md (Output Parsing section)
- **Dependencies:** 4.2
- **Complexity:** medium
- **Description:** Parse ffmpeg stderr using regex:
  - Match `silence_start: <timestamp>`
  - Match `silence_end: <timestamp>`
  - Pair sequential start/end values into SilenceInterval structs
  - Handle edge cases: no silence, silence at start/end

### 4.4 Implement SilenceDetector API
- **Refs:** specs/silence-detection.md
- **Dependencies:** 4.2, 4.3
- **Complexity:** low
- **Description:** Create `SilenceDetector` struct with:
  - `threshold_db: f32`
  - `min_duration: f32`
  - Method: `detect(path: &Path) -> Result<Vec<SilenceInterval>>`

---

## Priority 5: Chunk Planning

Core algorithm for determining split points.

### 5.1 Implement Chunk and ChunkPlan types
- **Refs:** specs/chunk-planning.md
- **Dependencies:** 1.2
- **Complexity:** low
- **Description:** Create types:
  - `Chunk { index: usize, start: f64, end: f64, estimated_size_bytes: u64 }`
  - `ChunkPlan { chunks: Vec<Chunk>, total_duration: f64, silence_splits: usize, forced_splits: usize }`

### 5.2 Implement silence interval search
- **Refs:** specs/chunk-planning.md (Finding Best Silence Split section)
- **Dependencies:** 4.1, 5.1
- **Complexity:** medium
- **Description:** Implement function to find best silence interval near target time:
  - Search within tolerance window (e.g., ±10% of target duration)
  - Return midpoint of closest silence interval
  - Return None if no suitable silence found

### 5.3 Implement greedy chunk planning algorithm
- **Refs:** specs/chunk-planning.md (Algorithm section)
- **Dependencies:** 5.1, 5.2
- **Complexity:** medium
- **Description:** Implement main planning loop:
  1. Calculate target duration from size/bitrate
  2. Start at position 0
  3. Find ideal end point (current + target_duration)
  4. Search for silence near ideal end
  5. Create chunk at silence midpoint or ideal end (forced)
  6. Track silence_splits vs forced_splits
  7. Handle final chunk

### 5.4 Implement fixed-interval fallback
- **Refs:** specs/chunk-planning.md (Edge Cases section)
- **Dependencies:** 5.3
- **Complexity:** low
- **Description:** When `--no-silence-detection` is set or no silence found:
  - Split at fixed intervals based on target duration
  - All splits marked as "forced"

### 5.5 Handle planning edge cases
- **Refs:** specs/chunk-planning.md (Edge Cases section)
- **Dependencies:** 5.3
- **Complexity:** low
- **Description:** Handle:
  - Very short remaining duration (< 1 second) → merge with previous
  - Long silence spanning multiple targets → split within silence
  - Empty silence list → fallback to fixed intervals

---

## Priority 6: Audio Extraction

Converts planned chunks into actual audio files.

### 6.1 Implement ffmpeg extraction command builder
- **Refs:** specs/audio-extraction.md
- **Dependencies:** 2.1
- **Complexity:** low
- **Description:** Build ffmpeg command:
  ```bash
  ffmpeg -y -ss <start> -i <input> -t <duration> -vn -acodec <codec> -b:a <bitrate>k <output>
  ```
  Handle format-specific codec selection and bitrate defaults.

### 6.2 Implement single chunk extraction
- **Refs:** specs/audio-extraction.md
- **Dependencies:** 6.1
- **Complexity:** low
- **Description:** Execute ffmpeg to extract one chunk:
  - Run command
  - Verify output file created
  - Return actual file size
  - Handle errors

### 6.3 Implement chunk batch extraction
- **Refs:** specs/audio-extraction.md
- **Dependencies:** 6.2
- **Complexity:** low
- **Description:** Extract all chunks from ChunkPlan:
  - Iterate through chunks
  - Call single extraction for each
  - Collect results (paths, sizes)
  - Report progress in verbose mode

### 6.4 Implement size validation
- **Refs:** specs/audio-extraction.md (Size Validation section)
- **Dependencies:** 6.2
- **Complexity:** low
- **Description:** After extraction:
  - Check actual file size against limit
  - Log warning if exceeded (but continue)
  - Track for summary reporting

---

## Priority 7: Output Management

Directory handling and manifest generation.

### 7.1 Implement OutputManager
- **Refs:** specs/output-management.md
- **Dependencies:** 1.2
- **Complexity:** low
- **Description:** Create `OutputManager` struct:
  - `output_dir: PathBuf`
  - Methods: `prepare()`, `chunk_path(index, format)`, `manifest_path()`
  - Chunk filename pattern: `chunk_{index+1:03}.{ext}`

### 7.2 Implement directory preparation
- **Refs:** specs/output-management.md (Directory Preparation section)
- **Dependencies:** 7.1
- **Complexity:** low
- **Description:** Implement `prepare()`:
  - Check if directory exists
  - Error if exists (no overwrite support initially)
  - Create directory and any parent directories

### 7.3 Implement Manifest types
- **Refs:** specs/output-management.md (Manifest section)
- **Dependencies:** 1.2
- **Complexity:** low
- **Description:** Create serde-serializable types:
  - `Manifest { input, config, chunks, summary }`
  - `ManifestInput { path, duration_secs, format }`
  - `ManifestConfig { max_size_mb, format, bitrate_kbps, silence_detection }`
  - `ManifestChunk { index, filename, start_secs, end_secs, duration_secs, size_bytes, split_type }`
  - `ManifestSummary { total_chunks, total_size_bytes, silence_splits, forced_splits, largest_chunk_bytes, smallest_chunk_bytes }`

### 7.4 Implement manifest generation
- **Refs:** specs/output-management.md
- **Dependencies:** 7.1, 7.3
- **Complexity:** low
- **Description:** Generate and write manifest.json:
  - Collect all chunk information
  - Calculate summary statistics
  - Serialize to pretty-printed JSON
  - Write to output directory

---

## Priority 8: Integration

Wire everything together into working pipeline.

### 8.1 Implement main processing pipeline
- **Refs:** All specs
- **Dependencies:** All previous tasks
- **Complexity:** medium
- **Description:** In main.rs, orchestrate full workflow:
  1. Parse CLI args → Config
  2. Probe input → MediaInfo
  3. Detect silence (if enabled) → Vec<SilenceInterval>
  4. Plan chunks → ChunkPlan
  5. Prepare output directory
  6. Extract all chunks
  7. Generate manifest
  8. Print summary

### 8.2 Implement progress reporting
- **Refs:** specs/cli-interface.md
- **Dependencies:** 8.1
- **Complexity:** low
- **Description:** Add user feedback:
  - Print input file info
  - Show silence detection progress
  - Report extraction progress (chunk X of Y)
  - Print final summary (chunks created, total size, any warnings)

### 8.3 Implement verbose mode output
- **Refs:** specs/cli-interface.md
- **Dependencies:** 8.1
- **Complexity:** low
- **Description:** When `--verbose` flag set:
  - Print ffprobe/ffmpeg commands being run
  - Show detailed silence intervals found
  - Print each chunk's split type and timing

---

## Priority 9: Polish and Edge Cases

Final refinements for production quality.

### 9.1 Add comprehensive input validation messages
- **Refs:** specs/cli-interface.md, specs/video-ingestion.md
- **Dependencies:** 2.3, 3.3
- **Complexity:** low
- **Description:** Ensure all validation errors are user-friendly:
  - "File not found: {path}"
  - "No audio stream found in {path}"
  - "max-size must be between 1 and 500 MB"
  - etc.

### 9.2 Handle ffmpeg/ffprobe not installed
- **Refs:** All specs using ffmpeg
- **Dependencies:** 3.1, 4.2
- **Complexity:** low
- **Description:** Detect when ffmpeg/ffprobe not found:
  - Provide clear error message
  - Suggest installation instructions

### 9.3 Add integration tests
- **Refs:** All specs
- **Dependencies:** 8.1
- **Complexity:** medium
- **Description:** Create test cases:
  - CLI argument parsing
  - Config validation
  - Silence interval parsing (with sample output)
  - Chunk planning algorithm
  - Manifest JSON structure

---

## Implementation Order Summary

```
Week 1: Foundation + CLI
├── 1.1 Cargo.toml
├── 1.2 Project structure
├── 1.3 Error types
├── 2.1 AudioFormat enum
├── 2.2 CLI parsing
├── 2.3 Config validation
└── 2.4 Basic main.rs

Week 2: Ingestion + Silence Detection
├── 3.1 ffprobe execution
├── 3.2 MediaInfo parsing
├── 3.3 Input validation
├── 3.4 Duration estimation
├── 4.1 SilenceInterval type
├── 4.2 Silence subprocess
├── 4.3 Output parsing
└── 4.4 SilenceDetector API

Week 3: Planning + Extraction
├── 5.1 Chunk types
├── 5.2 Silence search
├── 5.3 Planning algorithm
├── 5.4 Fixed-interval fallback
├── 5.5 Edge cases
├── 6.1 Command builder
├── 6.2 Single extraction
├── 6.3 Batch extraction
└── 6.4 Size validation

Week 4: Output + Integration
├── 7.1 OutputManager
├── 7.2 Directory prep
├── 7.3 Manifest types
├── 7.4 Manifest generation
├── 8.1 Main pipeline
├── 8.2 Progress reporting
├── 8.3 Verbose mode
├── 9.1 Validation messages
├── 9.2 ffmpeg detection
└── 9.3 Integration tests
```

---

## Notes

- All tasks reference their source specifications for traceability
- Tasks are sized to be completable in one focused session
- Dependencies are explicit to enable parallel work where possible
- Complexity ratings help prioritize simpler tasks first within each priority level
- The project uses subprocess calls to ffmpeg/ffprobe for maximum portability

## Implementation Log

### 2026-01-18: Task 1.1 Complete
- Created Cargo.toml with all required dependencies (clap, serde, serde_json, thiserror, regex)
- Created minimal src/main.rs placeholder
- Note: Rust toolchain not available in this environment - TOML syntax validated via Python tomllib
