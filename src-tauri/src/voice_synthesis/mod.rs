use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SynthesisError {
    #[error("Failed to generate voice: {0}")]
    GenerationFailed(String),

    #[error("Python bridge error: {0}")]
    PythonBridgeError(String),
}

pub type Result<T> = std::result::Result<T, SynthesisError>;

#[derive(Debug, Deserialize)]
struct BridgeOutput {
    #[serde(default)]
    output: Option<String>,
    #[serde(default)]
    duration_ms: Option<u64>,
}

pub struct SynthesisResult {
    pub output_path: String,
    pub duration_ms: u64,
}

fn python_executable() -> String {
    std::env::var("CUSTOM_VOICE_TTS_PYTHON").unwrap_or_else(|_| {
        if cfg!(windows) {
            "python".to_string()
        } else {
            "python3".to_string()
        }
    })
}

/// Run the Python Qwen3-TTS bridge and return the generated WAV metadata.
pub fn generate_voice_clone(
    bridge_path: &Path,
    text_file: &Path,
    ref_audio: &Path,
    ref_text_file: &Path,
    output_path: &Path,
) -> Result<SynthesisResult> {
    let python = python_executable();

    let output = Command::new(&python)
        .arg(bridge_path)
        .arg("--text-file")
        .arg(text_file)
        .arg("--ref-audio")
        .arg(ref_audio)
        .arg("--ref-text-file")
        .arg(ref_text_file)
        .arg("--output")
        .arg(output_path)
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                SynthesisError::PythonBridgeError(format!(
                    "Python executable '{python}' was not found. Install Python 3 and the qwen-tts packages, or set CUSTOM_VOICE_TTS_PYTHON."
                ))
            } else {
                SynthesisError::PythonBridgeError(error.to_string())
            }
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        return Err(SynthesisError::PythonBridgeError(format!(
            "Python bridge failed.\nstdout: {}\nstderr: {}",
            stdout.trim(),
            stderr.trim()
        )));
    }

    let metadata = stdout
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with('{'))
        .ok_or_else(|| {
            SynthesisError::PythonBridgeError(format!(
                "Python bridge produced no JSON output.\nstdout: {}",
                stdout.trim()
            ))
        })?;

    let parsed: BridgeOutput = serde_json::from_str(metadata.trim()).map_err(|error| {
        SynthesisError::PythonBridgeError(format!(
            "Invalid JSON from Python bridge: {error}\nline: {metadata}"
        ))
    })?;

    if !output_path.exists() {
        return Err(SynthesisError::GenerationFailed(format!(
            "Python bridge reported success but '{}' does not exist.\nstderr: {}",
            output_path.display(),
            stderr.trim()
        )));
    }

    Ok(SynthesisResult {
        output_path: parsed
            .output
            .unwrap_or_else(|| output_path.to_string_lossy().to_string()),
        duration_ms: parsed.duration_ms.unwrap_or(0),
    })
}
