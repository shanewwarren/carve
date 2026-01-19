# Chunk Planning Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The chunk planning module calculates optimal split points that satisfy size constraints while avoiding cuts during speech. It combines duration-based size estimation with silence interval data to produce a list of time ranges for extraction.

### Goals

- **Size compliance** - All chunks stay under configured maximum size
- **Speech preservation** - Prefer cutting during silence intervals
- **Efficiency** - Minimize number of chunks while respecting constraints

### Non-Goals

- **Perfect size prediction** - Estimates may vary; actual extraction validates
- **Equal chunk sizes** - Chunks vary based on silence locations
- **Semantic splitting** - No understanding of content/topics

---

## 2. Architecture

### Component Structure

```
src/
├── planning/
│   ├── mod.rs           # Module exports
│   ├── planner.rs       # Chunk planning algorithm
│   └── chunk.rs         # Chunk type definitions
```

### Data Flow

```
MediaInfo + SilenceIntervals + Config → Planner → Vec<Chunk>
```

---

## 3. Core Types

### 3.1 Chunk

```rust
#[derive(Debug, Clone)]
pub struct Chunk {
    pub index: usize,
    pub start: f64,
    pub end: f64,
    pub estimated_size_bytes: u64,
}

impl Chunk {
    pub fn duration(&self) -> f64 {
        self.end - self.start
    }
}
```

| Field | Type | Description |
|-------|------|-------------|
| index | usize | Zero-based chunk index |
| start | f64 | Start time in seconds |
| end | f64 | End time in seconds |
| estimated_size_bytes | u64 | Estimated output file size |

### 3.2 ChunkPlan

```rust
pub struct ChunkPlan {
    pub chunks: Vec<Chunk>,
    pub total_duration: f64,
    pub silence_splits: usize,
    pub forced_splits: usize,
}
```

| Field | Type | Description |
|-------|------|-------------|
| chunks | Vec<Chunk> | Ordered list of chunks to extract |
| total_duration | f64 | Total input duration |
| silence_splits | usize | Number of splits at silence intervals |
| forced_splits | usize | Number of splits not at silence (fallback) |

### 3.3 PlannerConfig

```rust
pub struct PlannerConfig {
    pub max_chunk_bytes: u64,
    pub bitrate_kbps: u32,
    pub silence_intervals: Vec<SilenceInterval>,
    pub total_duration: f64,
    pub split_tolerance_secs: f64,  // How far from ideal to search for silence
}
```

---

## 4. Algorithm

### 4.1 Planning Algorithm (Greedy)

```
1. Calculate target_duration = max_chunk_bytes / (bitrate_kbps * 1000 / 8)
2. Set current_position = 0
3. While current_position < total_duration:
   a. ideal_end = current_position + target_duration
   b. If ideal_end >= total_duration:
      - Create final chunk [current_position, total_duration]
      - Break
   c. Find best split point near ideal_end:
      - Search silence intervals within [ideal_end - tolerance, ideal_end + tolerance]
      - If found: use silence midpoint as split
      - If not found: use ideal_end (forced split)
   d. Create chunk [current_position, split_point]
   e. current_position = split_point
4. Return chunk list
```

### 4.2 Finding Best Silence Split

```rust
fn find_best_silence_split(
    silences: &[SilenceInterval],
    target: f64,
    tolerance: f64,
) -> Option<f64> {
    let search_start = target - tolerance;
    let search_end = target + tolerance;

    silences
        .iter()
        .filter(|s| s.end > search_start && s.start < search_end)
        .min_by(|a, b| {
            let dist_a = (a.midpoint() - target).abs();
            let dist_b = (b.midpoint() - target).abs();
            dist_a.partial_cmp(&dist_b).unwrap()
        })
        .map(|s| s.midpoint())
}
```

### 4.3 Size Estimation

```rust
fn estimate_chunk_size(duration_secs: f64, bitrate_kbps: u32) -> u64 {
    let bits = duration_secs * (bitrate_kbps as f64 * 1000.0);
    (bits / 8.0) as u64
}
```

**Note:** This is an approximation. Actual compressed size depends on:
- Audio complexity
- Codec overhead
- Container overhead

A 10-15% safety margin is applied to target duration.

---

## 5. Behaviors

### 5.1 Plan with Silence Detection

Standard flow using detected silence intervals.

**Input:**
- MediaInfo (duration, etc.)
- SilenceIntervals from detection
- Config (max size, bitrate)

**Output:**
- ChunkPlan with optimized split points

### 5.2 Plan without Silence Detection

Fallback when `--no-silence-detection` is used.

**Behavior:**
- Use fixed intervals based on size calculation
- All splits are "forced splits"
- silence_splits = 0 in output

### 5.3 Handle Edge Cases

**No silence intervals provided:**
- Fall back to fixed-interval splitting
- Log warning to user

**Chunk would be too small (< 1 second):**
- Merge with previous chunk
- May exceed size limit slightly

**Single silence spans multiple target chunks:**
- Split at multiple points within silence
- All count as "silence splits"

---

## 6. Example

**Input:**
- Duration: 300 seconds (5 minutes)
- Max size: 25 MB
- Bitrate: 64 kbps
- Silence intervals: [(45.2, 46.0), (89.5, 90.3), (145.0, 146.2), (198.3, 199.1), (250.5, 251.8)]

**Calculation:**
- Target duration per chunk: 25 MB / (64 kbps / 8) = 3125 seconds (way over total)
- With 64 kbps: 25 * 1024 * 1024 * 8 / 64000 = 3276.8 seconds
- Actually: At 64 kbps, 25 MB = ~52 minutes, so single chunk works

**With 128 kbps:**
- 25 MB at 128 kbps = ~26 minutes per chunk
- 5 minute video = single chunk

**With 10 MB limit at 64 kbps:**
- ~21 minutes per chunk = still single chunk for 5 min video

**With 2 MB limit at 64 kbps:**
- ~4.2 minutes (252 seconds) per chunk
- Split near 250.5s silence → chunks: [0, 251.15], [251.15, 300]

---

## 7. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Basic fixed-interval planning | Chunk types | Low |
| 2 | Silence-aware split finding | Phase 1, Silence detection | Medium |
| 3 | Edge case handling | Phase 2 | Medium |
| 4 | Size estimation refinement | Phase 1 | Low |

---

## 8. Open Questions

- [ ] Should we implement a "quality" mode that prioritizes silence splits over size optimization?
- [ ] Should chunk overlap be supported for transcription context continuity?
