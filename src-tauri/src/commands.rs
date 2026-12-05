use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{ipc::Response, AppHandle, Manager};
use uuid::Uuid;

use crate::audio_engine::{AudioEngine, AudioError};
use crate::custom_voice::{CustomVoiceManager, VoiceProfile};
use crate::voice_synthesis;

#[derive(Debug, Clone, Serialize)]
pub struct ValidateResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SynthesizeResponse {
    pub output_path: String,
    pub duration_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct ExportResponse {
    pub success: bool,
    pub message: String,
}

fn validate_audio_path(audio_path: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(audio_path);

    if !path.exists() {
        return Err("Reference audio file not found".to_string());
    }

    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if !AudioEngine::is_supported_format(&extension) {
        return Err(format!("Unsupported audio format: {extension}"));
    }

    Ok(path)
}

fn app_cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_cache_dir()
        .map_err(|e| format!("Failed to resolve app cache directory: {e}"))
}

fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data directory: {e}"))
}

fn locate_bridge(app: &AppHandle) -> Result<PathBuf, String> {
    if let Ok(resource_dir) = app.path().resource_dir() {
        let candidate = resource_dir.join("python_bridge.py");
        if candidate.exists() {
            return Ok(candidate);
        }
    }

    let fallback = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("python_bridge.py");
    if fallback.exists() {
        return Ok(fallback);
    }

    Err("python_bridge.py was not found".to_string())
}

#[tauri::command]
pub fn get_supported_formats() -> Vec<String> {
    AudioEngine::SUPPORTED_FORMATS
        .iter()
        .map(|format| (*format).to_string())
        .collect()
}

#[tauri::command]
pub fn validate_files(audio_path: String, ref_text: String) -> ValidateResult {
    let mut errors = Vec::new();

    if let Err(error) = validate_audio_path(&audio_path) {
        errors.push(error);
    }

    if ref_text.trim().is_empty() {
        errors.push("Reference text is empty".to_string());
    }

    ValidateResult {
        is_valid: errors.is_empty(),
        errors,
    }
}

#[tauri::command]
pub async fn synthesize(
    app: AppHandle,
    text: String,
    ref_audio_path: String,
    ref_text: String,
) -> Result<SynthesizeResponse, String> {
    if text.trim().is_empty() {
        return Err("Text to synthesize is empty".to_string());
    }

    if ref_text.trim().is_empty() {
        return Err("Reference text is empty".to_string());
    }

    let audio_path = validate_audio_path(&ref_audio_path)?;
    let bridge_path = locate_bridge(&app)?;
    let cache_dir = app_cache_dir(&app)?;
    let work_dir = cache_dir.join(format!("work-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&work_dir)
        .map_err(|e| format!("Failed to create work directory: {e}"))?;

    let normalized_audio = AudioEngine::normalize_reference_audio(&audio_path, &work_dir).map_err(
        |error| match error {
            AudioError::FfmpegNotFound => {
                "ffmpeg was not found in PATH. Install ffmpeg and restart the application."
                    .to_string()
            }
            other => other.to_string(),
        },
    )?;

    let text_file = work_dir.join("input.txt");
    let ref_text_file = work_dir.join("ref-text.txt");
    let raw_output = work_dir.join(format!("output-{}.wav", Uuid::new_v4()));

    std::fs::write(&text_file, text.as_bytes())
        .map_err(|e| format!("Failed to write input text: {e}"))?;
    std::fs::write(&ref_text_file, ref_text.as_bytes())
        .map_err(|e| format!("Failed to write reference text: {e}"))?;

    let generated = tokio::task::spawn_blocking(move || {
        voice_synthesis::generate_voice_clone(
            &bridge_path,
            &text_file,
            &normalized_audio,
            &ref_text_file,
            &raw_output,
        )
    })
    .await
    .map_err(|e| format!("Synthesis task failed: {e}"))?
    .map_err(|e| e.to_string())?;

    let stable_output = cache_dir.join("output.wav");
    std::fs::copy(&generated.output_path, &stable_output)
        .map_err(|e| format!("Failed to store generated audio: {e}"))?;

    let _ = std::fs::remove_dir_all(&work_dir);

    Ok(SynthesizeResponse {
        output_path: stable_output.to_string_lossy().to_string(),
        duration_ms: generated.duration_ms,
    })
}

#[tauri::command]
pub fn read_audio(path: String) -> Result<Response, String> {
    let data = std::fs::read(&path).map_err(|e| format!("Failed to read audio file: {e}"))?;
    Ok(Response::new(data))
}

#[tauri::command]
pub fn save_project(
    app: AppHandle,
    project_name: String,
    text: String,
    ref_audio_path: String,
    ref_text: String,
) -> Result<VoiceProfile, String> {
    let name = project_name.trim();
    if name.is_empty() {
        return Err("Project name is empty".to_string());
    }

    let audio_path = validate_audio_path(&ref_audio_path)?;

    let preview: String = text.trim().chars().take(120).collect();
    let profile = VoiceProfile::new(name, &audio_path, &text, &ref_text, &preview);

    let profiles_dir = app_data_dir(&app)?.join("profiles");
    let manager = CustomVoiceManager::new(&profiles_dir);
    manager.save_profile(&profile)?;

    Ok(profile)
}

#[tauri::command]
pub fn load_projects(app: AppHandle) -> Result<Vec<VoiceProfile>, String> {
    let profiles_dir = app_data_dir(&app)?.join("profiles");
    let manager = CustomVoiceManager::new(&profiles_dir);
    manager.load_profiles()
}

#[tauri::command]
pub fn delete_project(app: AppHandle, project_id: String) -> Result<(), String> {
    let profiles_dir = app_data_dir(&app)?.join("profiles");
    let manager = CustomVoiceManager::new(&profiles_dir);
    manager.delete_profile(&project_id)
}

#[tauri::command]
pub fn export_audio(input_path: String, output_path: String) -> Result<ExportResponse, String> {
    let input = Path::new(&input_path);
    if !input.exists() {
        return Err("Generated audio file was not found".to_string());
    }

    let output = PathBuf::from(&output_path);
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create output directory: {e}"))?;
    }

    let output_is_wav = output
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("wav"));

    if output_is_wav {
        std::fs::copy(input, &output).map_err(|e| format!("Failed to export audio: {e}"))?;
    } else {
        let result = std::process::Command::new("ffmpeg")
            .arg("-y")
            .arg("-loglevel")
            .arg("error")
            .arg("-i")
            .arg(&input_path)
            .arg("-ar")
            .arg("24000")
            .arg("-ac")
            .arg("1")
            .arg(&output_path)
            .output()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    "ffmpeg was not found in PATH".to_string()
                } else {
                    format!("Failed to run ffmpeg: {e}")
                }
            })?;

        if !result.status.success() {
            return Err(format!(
                "ffmpeg conversion failed: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            ));
        }
    }

    Ok(ExportResponse {
        success: true,
        message: format!("Audio exported to {output_path}"),
    })
}
