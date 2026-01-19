# Output Management Specification

**Status:** ✅ Complete
**Version:** 1.0
**Last Updated:** 2026-01-19

---

## 1. Overview

### Purpose

The output management module handles directory creation, file naming, and generates a manifest of extracted chunks. It provides consistent output organization and metadata for downstream processing.

### Goals

- **Predictable structure** - Consistent naming and organization
- **Manifest generation** - JSON metadata for automation
- **Clean operation** - Handle existing outputs gracefully

### Non-Goals

- **Upload to Whisper** - Output files only, no API integration
- **Cleanup of temporary files** - No intermediate files created
- **Compression/archiving** - Individual files only

---

## 2. Architecture

### Component Structure

```
src/
├── output/
│   ├── mod.rs           # Module exports
│   ├── directory.rs     # Directory management
│   └── manifest.rs      # Manifest generation
```

### Output Structure

```
{output_dir}/
├── manifest.json        # Chunk metadata
├── chunk_001.mp3
├── chunk_002.mp3
├── chunk_003.mp3
└── ...
```

---

## 3. Core Types

### 3.1 OutputManager

```rust
pub struct OutputManager {
    output_dir: PathBuf,
    overwrite: bool,
}

impl OutputManager {
    pub fn new(output_dir: PathBuf) -> Self;
    pub fn prepare(&self) -> Result<(), OutputError>;
    pub fn chunk_path(&self, index: usize, format: &AudioFormat) -> PathBuf;
    pub fn manifest_path(&self) -> PathBuf;
}
```

### 3.2 Manifest

```rust
#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub created_at: String,
    pub input: ManifestInput,
    pub config: ManifestConfig,
    pub chunks: Vec<ManifestChunk>,
    pub summary: ManifestSummary,
}

#[derive(Serialize, Deserialize)]
pub struct ManifestInput {
    pub path: String,
    pub duration_secs: f64,
    pub format: String,
}

#[derive(Serialize, Deserialize)]
pub struct ManifestConfig {
    pub max_size_mb: u32,
    pub format: String,
    pub bitrate_kbps: Option<u32>,
    pub silence_detection: bool,
}

#[derive(Serialize, Deserialize)]
pub struct ManifestChunk {
    pub index: usize,
    pub filename: String,
    pub start_secs: f64,
    pub end_secs: f64,
    pub duration_secs: f64,
    pub size_bytes: u64,
    pub split_type: String,  // "silence" or "forced"
}

#[derive(Serialize, Deserialize)]
pub struct ManifestSummary {
    pub total_chunks: usize,
    pub total_size_bytes: u64,
    pub silence_splits: usize,
    pub forced_splits: usize,
    pub largest_chunk_bytes: u64,
    pub smallest_chunk_bytes: u64,
}
```

### 3.3 OutputError

```rust
#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    #[error("Output directory already exists: {0}")]
    DirectoryExists(PathBuf),

    #[error("Failed to create directory: {0}")]
    CreateFailed(#[from] std::io::Error),

    #[error("Failed to write manifest: {0}")]
    ManifestWriteFailed(String),
}
```

---

## 4. Behaviors

### 4.1 Prepare Output Directory

```rust
impl OutputManager {
    pub fn prepare(&self) -> Result<(), OutputError> {
        if self.output_dir.exists() {
            if self.overwrite {
                // Remove existing contents
                std::fs::remove_dir_all(&self.output_dir)?;
            } else {
                return Err(OutputError::DirectoryExists(self.output_dir.clone()));
            }
        }
        std::fs::create_dir_all(&self.output_dir)?;
        Ok(())
    }
}
```

### 4.2 Generate Chunk Filename

Pattern: `chunk_{index:03}.{extension}`

```rust
impl OutputManager {
    pub fn chunk_path(&self, index: usize, format: &AudioFormat) -> PathBuf {
        let filename = format!("chunk_{:03}.{}", index + 1, format.extension());
        self.output_dir.join(filename)
    }
}
```

**Examples:**
| Index | Format | Filename |
|-------|--------|----------|
| 0 | mp3 | chunk_001.mp3 |
| 1 | mp3 | chunk_002.mp3 |
| 9 | m4a | chunk_010.m4a |
| 99 | wav | chunk_100.wav |

### 4.3 Write Manifest

```rust
impl OutputManager {
    pub fn write_manifest(&self, manifest: &Manifest) -> Result<(), OutputError> {
        let path = self.manifest_path();
        let json = serde_json::to_string_pretty(manifest)
            .map_err(|e| OutputError::ManifestWriteFailed(e.to_string()))?;
        std::fs::write(path, json)?;
        Ok(())
    }
}
```

### 4.4 Default Output Directory

When not specified, derive from input filename:

```rust
fn default_output_dir(input: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default();
    input.parent().unwrap_or(Path::new(".")).join(stem)
}
```

**Examples:**
| Input | Default Output |
|-------|----------------|
| `/path/to/video.mp4` | `/path/to/video/` |
| `recording.mov` | `./recording/` |
| `/tmp/audio.wav` | `/tmp/audio/` |

---

## 5. Manifest Example

```json
{
  "version": "1.0",
  "created_at": "2026-01-18T10:30:00Z",
  "input": {
    "path": "/path/to/video.mp4",
    "duration_secs": 3600.5,
    "format": "mp4"
  },
  "config": {
    "max_size_mb": 25,
    "format": "mp3",
    "bitrate_kbps": 64,
    "silence_detection": true
  },
  "chunks": [
    {
      "index": 0,
      "filename": "chunk_001.mp3",
      "start_secs": 0.0,
      "end_secs": 890.5,
      "duration_secs": 890.5,
      "size_bytes": 7124000,
      "split_type": "silence"
    },
    {
      "index": 1,
      "filename": "chunk_002.mp3",
      "start_secs": 890.5,
      "end_secs": 1785.2,
      "duration_secs": 894.7,
      "size_bytes": 7157600,
      "split_type": "silence"
    }
  ],
  "summary": {
    "total_chunks": 4,
    "total_size_bytes": 28500000,
    "silence_splits": 3,
    "forced_splits": 0,
    "largest_chunk_bytes": 7200000,
    "smallest_chunk_bytes": 7050000
  }
}
```

---

## 6. Implementation Phases

| Phase | Description | Dependencies | Complexity |
|-------|-------------|--------------|------------|
| 1 | Directory creation and naming | None | Low |
| 2 | Manifest types and serialization | Phase 1 | Low |
| 3 | Manifest writing after extraction | Extraction module | Low |

---

## 7. Open Questions

- [ ] Should manifest include checksums (SHA256) for each chunk?
- [ ] Should we support custom filename patterns?
- [ ] Should we generate a simple shell script for Whisper batch processing?
