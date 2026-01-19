# Silence Detection Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The silence detection module identifies natural break points in audio where no speech occurs. These silence intervals are used by the chunk planner to avoid cutting mid-sentence, resulting in cleaner transcription boundaries.

### Goals

- **Accurate detection** - Find genuine pauses between speech, not just quiet moments
- **Configurable sensitivity** - Allow tuning for different audio characteristics
- **Efficient processing** - Single pass through audio stream

### Non-Goals

- **Voice Activity Detection (VAD)** - Using simpler amplitude-based detection
- **Speaker diarization** - Not identifying individual speakers
- **Speech-to-text** - Only detecting silence, not transcribing

---

## 2. Architecture

### Component Structure

```
src/
├── silence/
│   ├── mod.rs           # Module exports
│   ├── detect.rs        # ffmpeg silencedetect wrapper
│   └── intervals.rs     # Interval types and operations
```

### Data Flow

```
Input File → ffmpeg silencedetect → stderr parsing → SilenceInterval list
```

---

## 3. Core Types

### 3.1 SilenceInterval

```rust
#[derive(Debug, Clone, Copy)]
pub struct SilenceInterval {
    pub start: f64,
    pub end: f64,
}

impl SilenceInterval {
    pub fn duration(&self) -> f64 {
        self.end - self.start
    }

    pub fn midpoint(&self) -> f64 {
        (self.start + self.end) / 2.0
    }

    pub fn contains(&self, timestamp: f64) -> bool {
        timestamp >= self.start && timestamp <= self.end
    }
}
```

| Field | Type | Description |
|-------|------|-------------|
| start | f64 | Start time of silence in seconds |
| end | f64 | End time of silence in seconds |

### 3.2 SilenceDetector

```rust
pub struct SilenceDetector {
    threshold_db: i32,
    min_duration: f32,
}

impl SilenceDetector {
    pub fn new(threshold_db: i32, min_duration: f32) -> Self;
    pub fn detect(&self, input: &Path) -> Result<Vec<SilenceInterval>, DetectionError>;
}
```

### 3.3 DetectionError

```rust
#[derive(Debug, thiserror::Error)]
pub enum DetectionError {
    #[error("ffmpeg not found. Please install ffmpeg.")]
    FfmpegNotFound,

    #[error("ffmpeg failed: {0}")]
    CommandFailed(String),

    #[error("Failed to parse silence detection output: {0}")]
    ParseError(String),
}
```

---

## 4. Behaviors

### 4.1 Detect Silence Intervals

**Purpose:** Run ffmpeg silencedetect filter and parse output.

**Command:**
```bash
ffmpeg -i <input> -af silencedetect=noise=<threshold>dB:d=<duration> -f null - 2>&1
```

**Example:**
```bash
ffmpeg -i video.mp4 -af silencedetect=noise=-30dB:d=0.5 -f null - 2>&1
```

**Output format (stderr):**
```
[silencedetect @ 0x...] silence_start: 10.5
[silencedetect @ 0x...] silence_end: 11.2 | silence_duration: 0.7
[silencedetect @ 0x...] silence_start: 45.3
[silencedetect @ 0x...] silence_end: 46.1 | silence_duration: 0.8
```

**Parsing:**
1. Capture stderr output
2. Regex match `silence_start: (\d+\.?\d*)`
3. Regex match `silence_end: (\d+\.?\d*)`
4. Pair starts with ends sequentially
5. Return list of SilenceInterval

### 4.2 Parameter Guidelines

| Audio Type | Threshold | Min Duration |
|------------|-----------|--------------|
| Clean studio audio | -40 dB | 0.3s |
| Typical video/podcast | -30 dB | 0.5s |
| Noisy environment | -25 dB | 0.7s |
| Background music present | -20 dB | 1.0s |

### 4.3 Edge Cases

**No silence detected:**
- Return empty list
- Chunk planner falls back to fixed-interval splitting

**Very long silence (> 5s):**
- Treat as valid interval
- Chunk planner may split within long silence

**Silence at start/end:**
- Include in list
- Chunk planner uses for clean boundaries

---

## 5. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | ffmpeg subprocess wrapper | None | Low |
| 2 | stderr parsing with regex | Phase 1 | Medium |
| 3 | SilenceInterval operations | Phase 2 | Low |

---

## 6. References

- [FFmpeg silencedetect filter](https://ffmpeg.org/ffmpeg-filters.html#silencedetect)
- [Splitting Audio by Silence](https://efcomputer.net.au/blog/splitting-audio-files-by-detecting-silence-using-ffmpeg/)

---

## 7. Open Questions

- [ ] Should we provide a way to preview/visualize detected silence intervals?
- [ ] Should we cache silence detection results for re-runs with different chunk sizes?
