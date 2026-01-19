// Validated configuration

use std::fmt;
use std::str::FromStr;

/// Audio output format options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum AudioFormat {
    Mp3,
    M4a,
    Wav,
    Flac,
    Ogg,
    Webm,
}

impl AudioFormat {
    /// Returns the file extension for this format
    #[allow(dead_code)]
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

    /// Returns the ffmpeg codec name for this format
    #[allow(dead_code)]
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

    /// Returns the default bitrate in kbps for this format
    /// Returns None for lossless/uncompressed formats (WAV, FLAC)
    #[allow(dead_code)]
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

impl FromStr for AudioFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "mp3" => Ok(AudioFormat::Mp3),
            "m4a" => Ok(AudioFormat::M4a),
            "wav" => Ok(AudioFormat::Wav),
            "flac" => Ok(AudioFormat::Flac),
            "ogg" => Ok(AudioFormat::Ogg),
            "webm" => Ok(AudioFormat::Webm),
            _ => Err(format!("Invalid audio format: {}", s)),
        }
    }
}

impl fmt::Display for AudioFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.extension())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension() {
        assert_eq!(AudioFormat::Mp3.extension(), "mp3");
        assert_eq!(AudioFormat::M4a.extension(), "m4a");
        assert_eq!(AudioFormat::Wav.extension(), "wav");
        assert_eq!(AudioFormat::Flac.extension(), "flac");
        assert_eq!(AudioFormat::Ogg.extension(), "ogg");
        assert_eq!(AudioFormat::Webm.extension(), "webm");
    }

    #[test]
    fn test_codec() {
        assert_eq!(AudioFormat::Mp3.codec(), "libmp3lame");
        assert_eq!(AudioFormat::M4a.codec(), "aac");
        assert_eq!(AudioFormat::Wav.codec(), "pcm_s16le");
        assert_eq!(AudioFormat::Flac.codec(), "flac");
        assert_eq!(AudioFormat::Ogg.codec(), "libvorbis");
        assert_eq!(AudioFormat::Webm.codec(), "libopus");
    }

    #[test]
    fn test_default_bitrate() {
        assert_eq!(AudioFormat::Mp3.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::M4a.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::Ogg.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::Webm.default_bitrate(), Some(64));
        assert_eq!(AudioFormat::Wav.default_bitrate(), None);
        assert_eq!(AudioFormat::Flac.default_bitrate(), None);
    }

    #[test]
    fn test_from_str() {
        assert_eq!("mp3".parse::<AudioFormat>().unwrap(), AudioFormat::Mp3);
        assert_eq!("m4a".parse::<AudioFormat>().unwrap(), AudioFormat::M4a);
        assert_eq!("wav".parse::<AudioFormat>().unwrap(), AudioFormat::Wav);
        assert_eq!("flac".parse::<AudioFormat>().unwrap(), AudioFormat::Flac);
        assert_eq!("ogg".parse::<AudioFormat>().unwrap(), AudioFormat::Ogg);
        assert_eq!("webm".parse::<AudioFormat>().unwrap(), AudioFormat::Webm);

        // Case insensitive
        assert_eq!("MP3".parse::<AudioFormat>().unwrap(), AudioFormat::Mp3);
        assert_eq!("M4A".parse::<AudioFormat>().unwrap(), AudioFormat::M4a);

        // Invalid format
        assert!("invalid".parse::<AudioFormat>().is_err());
    }

    #[test]
    fn test_display() {
        assert_eq!(AudioFormat::Mp3.to_string(), "mp3");
        assert_eq!(AudioFormat::M4a.to_string(), "m4a");
        assert_eq!(AudioFormat::Wav.to_string(), "wav");
        assert_eq!(AudioFormat::Flac.to_string(), "flac");
        assert_eq!(AudioFormat::Ogg.to_string(), "ogg");
        assert_eq!(AudioFormat::Webm.to_string(), "webm");
    }
}
