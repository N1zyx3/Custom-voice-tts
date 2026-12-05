use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceProfile {
    pub id: String,
    pub name: String,
    pub ref_audio_path: PathBuf,
    pub text: String,
    pub ref_text: String,
    pub text_preview: String,
    pub created_at: String,
}

impl VoiceProfile {
    pub fn new(
        name: &str,
        audio_path: &Path,
        text: &str,
        ref_text: &str,
        text_preview: &str,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            ref_audio_path: audio_path.to_path_buf(),
            text: text.to_string(),
            ref_text: ref_text.to_string(),
            text_preview: text_preview.to_string(),
            created_at: Utc::now().to_rfc3339(),
        }
    }
}

pub struct CustomVoiceManager {
    profiles_dir: PathBuf,
}

impl CustomVoiceManager {
    pub fn new(profiles_dir: &Path) -> Self {
        let _ = std::fs::create_dir_all(profiles_dir);
        Self {
            profiles_dir: profiles_dir.to_path_buf(),
        }
    }

    pub fn save_profile(&self, profile: &VoiceProfile) -> Result<(), String> {
        std::fs::create_dir_all(&self.profiles_dir)
            .map_err(|e| format!("Failed to create profiles directory: {e}"))?;

        let file_path = self.profiles_dir.join(format!("{}.json", profile.id));
        let content = serde_json::to_string_pretty(profile)
            .map_err(|e| format!("Failed to serialize profile: {e}"))?;

        std::fs::write(file_path, content).map_err(|e| format!("Failed to write profile: {e}"))
    }

    pub fn load_profiles(&self) -> Result<Vec<VoiceProfile>, String> {
        let mut profiles = Vec::new();

        if !self.profiles_dir.exists() {
            return Ok(profiles);
        }

        let entries = std::fs::read_dir(&self.profiles_dir)
            .map_err(|e| format!("Failed to read profiles directory: {e}"))?;

        for entry in entries.flatten() {
            let path = entry.path();
            if !path
                .extension()
                .is_some_and(|ext| ext.to_str() == Some("json"))
            {
                continue;
            }

            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };

            if let Ok(profile) = serde_json::from_str::<VoiceProfile>(&content) {
                profiles.push(profile);
            }
        }

        profiles.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(profiles)
    }

    pub fn delete_profile(&self, profile_id: &str) -> Result<(), String> {
        let file_path = self.profiles_dir.join(format!("{profile_id}.json"));

        if file_path.exists() {
            std::fs::remove_file(file_path)
                .map_err(|e| format!("Failed to delete profile: {e}"))?;
        }

        Ok(())
    }
}
