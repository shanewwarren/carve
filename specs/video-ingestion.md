# Video Ingestion Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The video ingestion module validates input files and extracts metadata needed for chunk planning. It uses ffprobe to gather information about duration, audio streams, and codec details without fully decoding the media.

### Goals

- **Fast validation** - Quickly verify file is processable without decoding
- **Metadata extraction** - Get duration, audio codec, sample rate, channels
- **Error clarity** - Provide actionable error messages for unsupported files

### Non-Goals

- **Video decoding** - Only audio stream is processed
- **Format conversion** - Input format validation only; conversion happens in extraction
- **Remote URLs** - Local files only (no HTTP/S3 support)

---

## 2. Architecture

### Component Structure

```
src/
├── ingestion/
│   ├── mod.rs           # Module exports
│   ├── probe.rs         # ffprobe wrapper
│   └── metadata.rs      # Metadata types
```

### Data Flow

```
Input Path → ffprobe → JSON Parse → MediaInfo struct
```

---

## 3. Core Types

### 3.1 MediaInfo

```rust
pub struct MediaInfo {
    pub path: PathBuf,
    pub duration_secs: f64,
    pub audio_codec: String,
    pub sample_rate: u32,
    pub channels: u8,
    pub bit_rate: Option<u64>,
    pub format_name: String,
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| path | PathBuf | Yes | Absolute path to input file |
| duration_secs | f64 | Yes | Total duration in seconds |
| audio_codec | String | Yes | Audio codec name (e.g., "aac", "mp3") |
| sample_rate | u32 | Yes | Audio sample rate in Hz |
| channels | u8 | Yes | Number of audio channels |
| bit_rate | Option<u64> | No | Audio bitrate if available |
| format_name | String | Yes | Container format (e.g., "mov,mp4,m4a") |

### 3.2 ProbeError

```rust
#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("ffprobe not found. Please install ffmpeg.")]
    FfprobeNotFound,

    #[error("No audio stream found in file")]
    NoAudioStream,

    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("Failed to parse ffprobe output: {0}")]
    ParseError(String),

    #[error("ffprobe failed: {0}")]
    CommandFailed(String),
}
```

---

## 4. Behaviors

### 4.1 Probe Input File

**Purpose:** Extract metadata from input file using ffprobe.

**Command:**
```bash
ffprobe -v quiet -print_format json -show_format -show_streams <input>
```

**Process:**
1. Spawn ffprobe as subprocess
2. Capture JSON output
3. Parse format and stream information
4. Extract first audio stream metadata
5. Return MediaInfo or ProbeError

### 4.2 Validate Audio Stream

**Checks:**
1. At least one audio stream exists
2. Audio stream has valid duration (> 0)
3. Audio stream has valid sample rate (> 0)

### 4.3 Estimate Output Size

Given target bitrate, estimate output chunk duration to stay under size limit:

```rust
impl MediaInfo {
    pub fn estimate_duration_for_size(&self, target_bytes: u64, bitrate_kbps: u32) -> f64 {
        let bits_per_second = bitrate_kbps as u64 * 1000;
        let target_bits = target_bytes * 8;
        target_bits as f64 / bits_per_second as f64
    }
}
```

---

## 5. ffprobe Output Example

```json
{
  "format": {
    "filename": "input.mp4",
    "duration": "3600.123",
    "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
    "bit_rate": "5000000"
  },
  "streams": [
    {
      "codec_type": "audio",
      "codec_name": "aac",
      "sample_rate": "48000",
      "channels": 2,
      "bit_rate": "128000"
    }
  ]
}
```

---

## 6. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | ffprobe subprocess wrapper | None | Low |
| 2 | JSON parsing and MediaInfo creation | Phase 1 | Medium |
| 3 | Error handling and validation | Phase 2 | Low |

---

## 7. Open Questions

- [ ] Should we support files without duration metadata (live recordings)?
- [ ] Should we warn if video has multiple audio tracks?
