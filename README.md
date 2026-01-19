# Carve

A CLI tool that splits large video files into transcription-ready audio chunks without cutting mid-speech.

## Features

- **Intelligent splitting** at silence intervals (avoids cutting during speech)
- **Configurable chunk size** (default: 25MB for Whisper API limit)
- **Multiple output formats** (mp3, m4a, wav, flac, ogg, webm)
- **JSON manifest** for automation workflows

## Requirements

- **ffmpeg** - Required for audio extraction and silence detection
  - macOS: `brew install ffmpeg`
  - Ubuntu/Debian: `sudo apt install ffmpeg`
  - Fedora: `sudo dnf install ffmpeg`

## Installation

### Quick Install (Recommended)

```bash
curl -fsSL https://raw.githubusercontent.com/shanewwarren/carve/main/scripts/install.sh | sh
```

This installs carve to `~/.local/bin`. Make sure this directory is in your PATH.

### Using Cargo

If you have Rust installed:

```bash
cargo install --git https://github.com/shanewwarren/carve.git
```

### Manual Download

Download the latest release for your platform from [GitHub Releases](https://github.com/shanewwarren/carve/releases):

| Platform | Architecture | Download |
|----------|--------------|----------|
| macOS | Intel (x86_64) | `carve-*-x86_64-apple-darwin.tar.gz` |
| macOS | Apple Silicon (arm64) | `carve-*-aarch64-apple-darwin.tar.gz` |
| Linux | x86_64 | `carve-*-x86_64-unknown-linux-gnu.tar.gz` |

Extract and move to your PATH:

```bash
tar -xzf carve-*.tar.gz
mv carve ~/.local/bin/
chmod +x ~/.local/bin/carve
```

### Updating

To update to the latest version:

```bash
carve upgrade
```

Or check for updates without installing:

```bash
carve upgrade --check
```

## Usage

### Basic Usage

```bash
# Split video into 25MB MP3 chunks (default)
carve video.mp4

# Output goes to ./video/ directory by default
```

### Custom Configuration

```bash
# Specify output directory and format
carve video.mp4 --output ./chunks --format m4a

# Smaller chunks for faster uploads
carve video.mp4 --max-size 10

# Higher quality audio
carve video.mp4 --bitrate 128 --format m4a
```

### Silence Detection Options

```bash
# Adjust silence detection threshold (default: -30 dB)
carve video.mp4 --silence-threshold -25

# Adjust minimum silence duration (default: 0.5 seconds)
carve video.mp4 --silence-duration 1.0

# Disable silence detection (fixed-interval splitting)
carve video.mp4 --no-silence-detection
```

### All Options

```
Usage: carve [OPTIONS] <INPUT>
       carve <COMMAND>

Arguments:
  <INPUT>  Input video file path

Options:
  -o, --output <OUTPUT>              Output directory (default: input filename)
  -s, --max-size <MAX_SIZE>          Maximum chunk size in MB [default: 25]
  -f, --format <FORMAT>              Output audio format [default: mp3]
                                     [possible values: mp3, m4a, wav, flac, ogg, webm]
  -b, --bitrate <BITRATE>            Audio bitrate in kbps (default: 64 for mp3)
      --silence-threshold <DB>       Silence detection threshold in dB [default: -30]
      --silence-duration <SECONDS>   Minimum silence duration [default: 0.5]
      --no-silence-detection         Disable silence detection
  -v, --verbose                      Verbose output
      --overwrite                    Overwrite output directory if exists
  -h, --help                         Print help
  -V, --version                      Print version

Commands:
  split    Split a video file into audio chunks
  upgrade  Check for and install updates
```

## Output

Carve creates an output directory containing:

- **Audio chunks**: `chunk_001.mp3`, `chunk_002.mp3`, etc.
- **JSON manifest**: `manifest.json` with metadata for automation

### Manifest Format

```json
{
  "version": "1.0",
  "input": {
    "path": "video.mp4",
    "duration_seconds": 3600.5,
    "audio_codec": "aac",
    "sample_rate": 44100,
    "channels": 2
  },
  "config": {
    "max_size_bytes": 26214400,
    "format": "mp3",
    "bitrate_kbps": 64,
    "silence_detection": true,
    "silence_threshold_db": -30,
    "silence_duration_seconds": 0.5
  },
  "chunks": [
    {
      "index": 0,
      "filename": "chunk_001.mp3",
      "start_seconds": 0.0,
      "end_seconds": 520.5,
      "duration_seconds": 520.5,
      "split_type": "silence"
    }
  ],
  "summary": {
    "total_chunks": 7,
    "total_duration_seconds": 3600.5,
    "silence_splits": 5,
    "forced_splits": 2
  }
}
```

## Use Cases

### Transcription with OpenAI Whisper API

The Whisper API has a 25MB file size limit. Carve splits long videos into chunks that fit within this limit:

```bash
# Prepare video for Whisper API
carve interview.mp4

# Then upload each chunk to Whisper API
for chunk in interview/*.mp3; do
  curl https://api.openai.com/v1/audio/transcriptions \
    -H "Authorization: Bearer $OPENAI_API_KEY" \
    -F file="@$chunk" \
    -F model="whisper-1"
done
```

### Batch Processing

Use the JSON manifest for automation:

```python
import json

with open('video/manifest.json') as f:
    manifest = json.load(f)

for chunk in manifest['chunks']:
    print(f"Processing {chunk['filename']}: {chunk['start_seconds']}s - {chunk['end_seconds']}s")
```

## License

MIT
