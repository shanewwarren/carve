# Audio Extraction Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The audio extraction module converts video segments into audio files using ffmpeg. It handles format conversion, bitrate configuration, and extraction of specific time ranges defined by the chunk plan.

### Goals

- **Format flexibility** - Support all Whisper-compatible formats (mp3, m4a, wav, etc.)
- **Quality control** - Configurable bitrate with format-appropriate defaults
- **Efficient extraction** - Use ffmpeg seeking for fast chunk extraction

### Non-Goals

- **Video output** - Audio only
- **Audio processing** - No normalization, noise reduction, etc.
- **Streaming output** - Files written to disk only

---

## 2. Architecture

### Component Structure

```
src/
├── extraction/
│   ├── mod.rs           # Module exports
│   ├── extractor.rs     # Extraction orchestration
│   └── ffmpeg.rs        # ffmpeg command building
```

### Data Flow

```
Chunk + Config → ffmpeg command → Audio file
```

---

## 3. Core Types

### 3.1 ExtractionConfig

```rust
pub struct ExtractionConfig {
    pub format: AudioFormat,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
}

pub enum AudioFormat {
    Mp3,
    M4a,
    Wav,
    Flac,
    Ogg,
    Webm,
}

impl AudioFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "mp3",
            AudioFormat::M4a => "m4a",
            AudioFormat::Wav => "wav",
            AudioFormat::Flac => "flac",
            AudioFormat::Ogg => "ogg",
            AudioFormat::Webm => "webm",
        }
    }

    pub fn codec(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "libmp3lame",
            AudioFormat::M4a => "aac",
            AudioFormat::Wav => "pcm_s16le",
            AudioFormat::Flac => "flac",
            AudioFormat::Ogg => "libvorbis",
            AudioFormat::Webm => "libopus",
        }
    }

    pub fn default_bitrate(&self) -> Option<u32> {
        match self {
            AudioFormat::Mp3 => Some(64),
            AudioFormat::M4a => Some(64),
            AudioFormat::Ogg => Some(64),
            AudioFormat::Webm => Some(64),
            AudioFormat::Wav => None,  // Uncompressed
            AudioFormat::Flac => None, // Lossless
        }
    }
}
```

### 3.2 ExtractionResult

```rust
pub struct ExtractionResult {
    pub path: PathBuf,
    pub chunk_index: usize,
    pub actual_size_bytes: u64,
    pub duration_secs: f64,
}
```

### 3.3 ExtractionError

```rust
#[derive(Debug, thiserror::Error)]
pub enum ExtractionError {
    #[error("ffmpeg not found. Please install ffmpeg.")]
    FfmpegNotFound,

    #[error("ffmpeg failed: {0}")]
    CommandFailed(String),

    #[error("Output file exceeds size limit: {actual} > {limit}")]
    SizeExceeded { actual: u64, limit: u64 },

    #[error("Failed to write output: {0}")]
    IoError(#[from] std::io::Error),
}
```

---

## 4. Behaviors

### 4.1 Extract Single Chunk

**Command template:**
```bash
ffmpeg -y -ss <start> -i <input> -t <duration> \
    -vn -acodec <codec> -b:a <bitrate>k \
    <output>
```

**Example (MP3 at 64kbps):**
```bash
ffmpeg -y -ss 45.5 -i video.mp4 -t 120.3 \
    -vn -acodec libmp3lame -b:a 64k \
    output/chunk_001.mp3
```

**Parameters:**
| Flag | Purpose |
|------|---------|
| -y | Overwrite output without asking |
| -ss | Seek to start position (before -i for fast seek) |
| -i | Input file |
| -t | Duration to extract |
| -vn | Disable video |
| -acodec | Audio codec |
| -b:a | Audio bitrate |

### 4.2 Extract All Chunks

```rust
impl Extractor {
    pub fn extract_all(
        &self,
        input: &Path,
        chunks: &[Chunk],
        output_dir: &Path,
        config: &ExtractionConfig,
    ) -> Result<Vec<ExtractionResult>, ExtractionError> {
        chunks
            .iter()
            .map(|chunk| self.extract_chunk(input, chunk, output_dir, config))
            .collect()
    }
}
```

### 4.3 Output Filename Pattern

```
{output_dir}/chunk_{index:03}.{extension}
```

Examples:
- `output/chunk_001.mp3`
- `output/chunk_002.mp3`
- `output/chunk_010.mp3`

### 4.4 Size Validation

After extraction, verify output file size:

```rust
fn validate_size(path: &Path, limit: u64) -> Result<u64, ExtractionError> {
    let size = std::fs::metadata(path)?.len();
    if size > limit {
        Err(ExtractionError::SizeExceeded {
            actual: size,
            limit,
        })
    } else {
        Ok(size)
    }
}
```

If size exceeded:
1. Log warning with actual size
2. Continue (don't fail entire process)
3. Report in final summary

---

## 5. Format Recommendations

| Use Case | Recommended Format | Bitrate | Notes |
|----------|-------------------|---------|-------|
| Whisper API | MP3 | 64 kbps | Best size/quality balance |
| Local Whisper | M4A | 128 kbps | Better quality, no size limit |
| Archival | FLAC | N/A | Lossless, larger files |
| Maximum compatibility | WAV | N/A | No codec dependencies |

### Whisper Internal Processing

Per [OpenAI documentation](https://github.com/openai/whisper/discussions/41):
> Whisper internally converts all audio to 16kHz mono WAV before processing.

This means input format doesn't affect transcription quality, only file size.

---

## 6. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Basic ffmpeg command building | None | Low |
| 2 | Single chunk extraction | Phase 1 | Low |
| 3 | Batch extraction with progress | Phase 2 | Medium |
| 4 | Size validation and reporting | Phase 3 | Low |

---

## 7. Open Questions

- [ ] Should we support parallel extraction for faster processing?
- [ ] Should we add audio normalization option (-filter:a loudnorm)?
- [ ] Should we retry extraction with lower bitrate if size exceeded?
