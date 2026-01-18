# Carve

A CLI tool that splits large video files into transcription-ready audio chunks without cutting mid-speech.

## Project Overview

**Language:** Rust
**Purpose:** Prepare video/audio files for transcription with OpenAI Whisper API

### Key Features

- Intelligent splitting at silence intervals (avoids cutting during speech)
- Configurable chunk size (default: 25MB for Whisper API limit)
- Multiple output formats (mp3, m4a, wav, flac, ogg, webm)
- JSON manifest for automation

### Dependencies

- **ffmpeg** - Required for audio extraction and silence detection (subprocess)
- **clap** - CLI argument parsing
- **serde** - JSON serialization for manifest
- **thiserror** - Error handling

## Specifications

**IMPORTANT:** Before implementing any feature, consult `specs/README.md`.

- **Assume NOT implemented.** Specs describe intent; code describes reality.
- **Check the codebase first.** Search actual code before concluding.
- **Use specs as guidance.** Follow design patterns in relevant spec.
- **Spec index:** `specs/README.md` lists all specs by category.

### Spec Files

| Spec | Purpose |
|------|---------|
| [cli-interface](specs/cli-interface.md) | Command-line arguments and configuration |
| [video-ingestion](specs/video-ingestion.md) | Input validation and metadata extraction |
| [silence-detection](specs/silence-detection.md) | Finding natural break points |
| [chunk-planning](specs/chunk-planning.md) | Optimal split point calculation |
| [audio-extraction](specs/audio-extraction.md) | Converting segments to audio files |
| [output-management](specs/output-management.md) | File organization and manifest |

## Architecture

```
src/
├── main.rs              # Entry point
├── cli.rs               # Clap argument definitions
├── config.rs            # Validated configuration
├── ingestion/           # Video probing (ffprobe)
├── silence/             # Silence detection (silencedetect)
├── planning/            # Chunk planning algorithm
├── extraction/          # Audio extraction (ffmpeg)
└── output/              # Directory and manifest management
```

## Usage Example

```bash
# Basic usage (25MB MP3 chunks with silence detection)
carve video.mp4

# Custom configuration
carve video.mp4 --max-size 20 --format m4a --output ./chunks

# Disable silence detection
carve video.mp4 --no-silence-detection
```

## Development Notes

- Use subprocess for ffmpeg/ffprobe (not bindings) for portability
- Default to 64kbps MP3 for optimal Whisper file size
- Silence detection uses ffmpeg's `silencedetect` filter with -30dB threshold
