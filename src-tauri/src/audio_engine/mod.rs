use std::path::{Path, PathBuf};
use std::process::Command;

use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum AudioError {
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Invalid audio format: {0}")]
    InvalidFormat(String),

    #[error("FFmpeg not found in PATH")]
    FfmpegNotFound,

    #[error("Audio conversion failed: {0}")]
    ConversionFailed(String),
}

pub type Result<T> = std::result::Result<T, AudioError>;

pub struct AudioEngine;

impl AudioEngine {
    pub const SUPPORTED_FORMATS: &'static [&'static str] =
        &["wav", "mp3", "flac", "m4a", "ogg", "opus", "aiff"];

    pub fn is_supported_format(ext: &str) -> bool {
        let ext = ext.trim_start_matches('.').to_lowercase();
        Self::SUPPORTED_FORMATS.contains(&ext.as_str())
    }

    /// Convert any supported reference audio file into a 24 kHz mono WAV.
    pub fn normalize_reference_audio(audio_path: &Path, output_dir: &Path) -> Result<PathBuf> {
        if !audio_path.exists() {
            return Err(AudioError::FileNotFound(audio_path.to_path_buf()));
        }

        let ext = audio_path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        if !Self::is_supported_format(&ext) {
            return Err(AudioError::InvalidFormat(ext));
        }

        std::fs::create_dir_all(output_dir).map_err(|e| {
            AudioError::ConversionFailed(format!("Failed to create output directory: {e}"))
        })?;

        let output_path = output_dir.join(format!("ref-{}.wav", Uuid::new_v4()));

        let output = Command::new("ffmpeg")
            .arg("-y")
            .arg("-loglevel")
            .arg("error")
            .arg("-i")
            .arg(audio_path)
            .arg("-ar")
            .arg("24000")
            .arg("-ac")
            .arg("1")
            .arg(&output_path)
            .output();

        match output {
            Ok(output) if output.status.success() && output_path.exists() => Ok(output_path),
            Ok(output) => Err(AudioError::ConversionFailed(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            )),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Err(AudioError::FfmpegNotFound)
            }
            Err(error) => Err(AudioError::ConversionFailed(error.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supported_formats() {
        assert!(AudioEngine::is_supported_format("wav"));
        assert!(AudioEngine::is_supported_format(".MP3"));
        assert!(!AudioEngine::is_supported_format("txt"));
    }
}
