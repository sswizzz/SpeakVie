use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::sidecar::protocol::PresetVoiceInfo;

#[derive(Debug, Clone, PartialEq)]
pub struct OutputFileEntry {
    pub path: PathBuf,
    pub file_name: String,
    pub is_srt: bool,
    pub size_bytes: u64,
    pub duration_sec: Option<f32>,
    pub modified_at: String,
    pub modified_epoch_secs: u64,
}

pub fn format_file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", (b / KB).max(1.0))
    } else {
        format!("{bytes} B")
    }
}

pub fn format_duration_short(sec: f32) -> String {
    let total = sec.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VoiceProfile {
    pub id: String,
    pub name: String,
    pub wav_path: String,
    pub duration_sec: f32,
    pub created_at: String,
    pub ref_text: Option<String>,
    #[serde(default = "default_style_tag")]
    pub style_tag: String,
    #[serde(default = "default_source")]
    pub source: String,
    #[serde(default)]
    pub enrolled: bool,
}

fn default_style_tag() -> String {
    "Tự nhiên".into()
}

fn default_source() -> String {
    "audio".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct UiSettings {
    pub language: String,
    pub theme: String,
    pub accent: String,
    pub editor_font_size: f32,
    pub density: String,
    pub corner_radius: u8,
    pub sidebar_left: bool,
    pub sidebar_width: f32,
    pub max_auto_speed: f32,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            language: "vi".into(),
            theme: "graphite".into(),
            accent: "mono".into(),
            editor_font_size: 15.0,
            density: "standard".into(),
            corner_radius: 6,
            sidebar_left: false,
            sidebar_width: 360.0,
            max_auto_speed: 1.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppSettings {
    pub device_mode: String,
    pub speed: f32,
    pub pitch_semitones: f32,
    pub sentence_pause_ms: u32,
    pub paragraph_pause_ms: u32,
    pub last_voice_mode: String,
    pub last_preset_voice: Option<String>,
    pub last_cloned_voice_id: Option<String>,
    pub ui: UiSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            device_mode: "auto".into(),
            speed: 1.0,
            pitch_semitones: 0.0,
            sentence_pause_ms: 250,
            paragraph_pause_ms: 550,
            last_voice_mode: "preset".into(),
            last_preset_voice: None,
            last_cloned_voice_id: None,
            ui: UiSettings::default(),
        }
    }
}

pub struct AppStorage {
    pub data_dir: PathBuf,
    pub voices_dir: PathBuf,
    pub previews_dir: PathBuf,
    pub outputs_dir: PathBuf,
    pub profiles_file: PathBuf,
    pub settings_file: PathBuf,
    pub preset_voices_cache_file: PathBuf,
}

impl AppStorage {
    pub fn new(base_dir: &Path) -> Self {
        let data_dir = base_dir.join("data");
        let voices_dir = data_dir.join("voices");
        let previews_dir = data_dir.join("previews");
        let outputs_dir = data_dir.join("outputs");
        let _ = fs::create_dir_all(&voices_dir);
        let _ = fs::create_dir_all(&previews_dir);
        let _ = fs::create_dir_all(&outputs_dir);

        Self {
            profiles_file: voices_dir.join("profiles.json"),
            settings_file: data_dir.join("settings.json"),
            preset_voices_cache_file: data_dir.join("preset_voices_cache.json"),
            data_dir,
            voices_dir,
            previews_dir,
            outputs_dir,
        }
    }

    pub fn load_preset_voices_cache(&self) -> Vec<PresetVoiceInfo> {
        let Ok(raw) = fs::read_to_string(&self.preset_voices_cache_file) else {
            return Vec::new();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_preset_voices_cache(&self, voices: &[PresetVoiceInfo]) {
        if let Ok(json) = serde_json::to_string_pretty(voices) {
            let _ = fs::write(&self.preset_voices_cache_file, json);
        }
    }

    pub fn preview_wav_path(&self, voice_id: &str) -> PathBuf {
        let slug: String = voice_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(24)
            .collect();
        let slug = if slug.is_empty() {
            "voice".to_string()
        } else {
            slug.to_lowercase()
        };
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in voice_id.as_bytes() {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        self.previews_dir
            .join(format!("preview_{slug}_{hash:016x}.wav"))
    }

    pub fn load_profiles(&self) -> Vec<VoiceProfile> {
        let Ok(raw) = fs::read_to_string(&self.profiles_file) else {
            return Vec::new();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_profiles(&self, profiles: &[VoiceProfile]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(profiles)
            .map_err(|e| format!("Lỗi lưu danh sách giọng: {e}"))?;
        fs::write(&self.profiles_file, json).map_err(|e| format!("Lỗi ghi profiles.json: {e}"))
    }

    #[cfg(test)]
    pub fn add_profile(
        &self,
        profiles: &mut Vec<VoiceProfile>,
        name: String,
        wav_path: String,
        duration_sec: f32,
        ref_text: Option<String>,
        style_tag: String,
        source: String,
        enrolled: bool,
    ) -> Result<VoiceProfile, String> {
        let id = format!("voice_{}", chrono::Local::now().format("%Y%m%d_%H%M%S_%3f"));
        let profile = VoiceProfile {
            id,
            name,
            wav_path,
            duration_sec,
            created_at: chrono::Local::now().format("%d/%m/%Y %H:%M").to_string(),
            ref_text,
            style_tag,
            source,
            enrolled,
        };
        profiles.push(profile.clone());
        self.save_profiles(profiles)?;
        Ok(profile)
    }

    pub fn upsert_profile(
        &self,
        profiles: &mut Vec<VoiceProfile>,
        profile: VoiceProfile,
    ) -> Result<(), String> {
        if let Some(existing) = profiles.iter_mut().find(|p| p.id == profile.id) {
            *existing = profile;
        } else {
            profiles.push(profile);
        }
        self.save_profiles(profiles)
    }

    pub fn remove_profile(
        &self,
        profiles: &mut Vec<VoiceProfile>,
        id: &str,
    ) -> Result<(), String> {
        if let Some(pos) = profiles.iter().position(|p| p.id == id) {
            let removed = profiles.remove(pos);
            let wav = PathBuf::from(&removed.wav_path);
            if wav.is_file() && wav.starts_with(&self.voices_dir) {
                let _ = fs::remove_file(wav);
            }
            self.save_profiles(profiles)?;
        }
        Ok(())
    }

    pub fn load_settings(&self) -> AppSettings {
        let Ok(raw) = fs::read_to_string(&self.settings_file) else {
            return AppSettings::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) {
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            let _ = fs::write(&self.settings_file, json);
        }
    }

    pub fn list_output_files(&self) -> Vec<OutputFileEntry> {
        let Ok(entries) = fs::read_dir(&self.outputs_dir) else {
            return Vec::new();
        };

        let mut items = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
            else {
                continue;
            };
            if file_name.eq_ignore_ascii_case("current_playback.wav") {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            let is_wav = ext.eq_ignore_ascii_case("wav");
            let is_mp3 = ext.eq_ignore_ascii_case("mp3");
            if !is_wav && !is_mp3 {
                continue;
            }

            let duration_sec = if is_wav {
                hound::WavReader::open(&path).ok().map(|reader| {
                    let sr = reader.spec().sample_rate.max(1) as f32;
                    reader.duration() as f32 / sr
                })
            } else {
                None
            };

            let (size_bytes, modified_at, modified_epoch_secs) = match entry.metadata() {
                Ok(meta) => {
                    let len = meta.len();
                    match meta.modified() {
                        Ok(mtime) => {
                            let epoch = mtime
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0);
                            let dt: chrono::DateTime<chrono::Local> = mtime.into();
                            (len, dt.format("%d/%m/%Y %H:%M").to_string(), epoch)
                        }
                        Err(_) => (len, "--".into(), 0),
                    }
                }
                Err(_) => (0, "--".into(), 0),
            };

            let is_srt = file_name.to_lowercase().starts_with("srt_");
            items.push(OutputFileEntry {
                path,
                file_name,
                is_srt,
                size_bytes,
                duration_sec,
                modified_at,
                modified_epoch_secs,
            });
        }

        items.sort_by(|a, b| {
            b.modified_epoch_secs
                .cmp(&a.modified_epoch_secs)
                .then_with(|| b.file_name.cmp(&a.file_name))
        });
        items
    }

    pub fn delete_output_file(&self, path: &Path) -> Result<(), String> {
        if path.components().any(|c| matches!(c, Component::ParentDir))
            || !path.starts_with(&self.outputs_dir)
        {
            return Err("Không thể xóa file nằm ngoài thư mục outputs.".into());
        }
        fs::remove_file(path).map_err(|e| format!("Không thể xóa file: {e}"))
    }

    pub fn clear_output_files(&self) -> Result<usize, String> {
        let items = self.list_output_files();
        let mut deleted = 0usize;
        for item in items {
            self.delete_output_file(&item.path)?;
            deleted += 1;
        }
        let playback_cache = self.outputs_dir.join("current_playback.wav");
        if playback_cache.is_file() {
            let _ = fs::remove_file(playback_cache);
        }
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_persistence() {
        let tmp = std::env::temp_dir().join("speakvie_storage_test");
        let _ = fs::remove_dir_all(&tmp);
        let storage = AppStorage::new(&tmp);
        let mut profiles = storage.load_profiles();
        assert!(profiles.is_empty());

        let p = storage
            .add_profile(
                &mut profiles,
                "Giọng mẫu test".into(),
                storage.voices_dir.join("test.wav").to_string_lossy().into(),
                4.5,
                None,
                "Review phim".into(),
                "video".into(),
                true,
            )
            .unwrap();
        assert_eq!(profiles.len(), 1);

        let reloaded = storage.load_profiles();
        assert_eq!(reloaded.len(), 1);
        assert_eq!(reloaded[0].name, "Giọng mẫu test");

        storage.remove_profile(&mut profiles, &p.id).unwrap();
        assert!(storage.load_profiles().is_empty());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_preview_wav_path_unique_ascii() {
        let tmp = std::env::temp_dir().join("speakvie_preview_path_test");
        let storage = AppStorage::new(&tmp);
        let p1 = storage.preview_wav_path("Adam bựa");
        let p2 = storage.preview_wav_path("Trúc Ly");
        assert_ne!(p1, p2);
        assert!(p1.starts_with(&storage.previews_dir));
        let f1 = p1.file_name().unwrap().to_string_lossy();
        assert!(f1.is_ascii() && f1.ends_with(".wav"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_preset_voices_cache_roundtrip() {
        let tmp = std::env::temp_dir().join("speakvie_preset_cache_test");
        let _ = fs::remove_dir_all(&tmp);
        let storage = AppStorage::new(&tmp);
        assert!(storage.load_preset_voices_cache().is_empty());

        let sample = vec![PresetVoiceInfo {
            id: "Trúc Ly".into(),
            name: "⭐ Trúc Ly — Nữ · Bắc · Phong cách tự nhiên".into(),
            description: "⭐ Trúc Ly — Nữ · Bắc · Phong cách tự nhiên".into(),
        }];
        storage.save_preset_voices_cache(&sample);

        let loaded = storage.load_preset_voices_cache();
        assert_eq!(loaded, sample);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_legacy_settings_loads_with_ui_defaults() {
        let tmp = std::env::temp_dir().join("speakvie_legacy_settings_test");
        let _ = fs::remove_dir_all(&tmp);
        let storage = AppStorage::new(&tmp);
        let legacy = r#"{
            "device_mode": "cuda",
            "speed": 1.1,
            "pitch_semitones": 0.0,
            "sentence_pause_ms": 250,
            "paragraph_pause_ms": 550,
            "last_voice_mode": "clone",
            "last_preset_voice": "Trúc Ly",
            "last_cloned_voice_id": "review_phim_nu"
        }"#;
        fs::write(&storage.settings_file, legacy).unwrap();
        let loaded = storage.load_settings();
        assert_eq!(loaded.last_cloned_voice_id.as_deref(), Some("review_phim_nu"));
        assert_eq!(loaded.ui, UiSettings::default());

        let mut updated = loaded.clone();
        updated.ui.theme = "light".into();
        updated.ui.editor_font_size = 18.0;
        storage.save_settings(&updated);

        let reloaded = storage.load_settings();
        assert_eq!(reloaded.ui.language, "vi");
        assert_eq!(reloaded.ui.theme, "light");
        assert_eq!(reloaded.ui.editor_font_size, 18.0);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_ui_language_default_and_roundtrip() {
        let tmp = std::env::temp_dir().join("speakvie_language_settings_test");
        let _ = fs::remove_dir_all(&tmp);
        let storage = AppStorage::new(&tmp);

        let defaults = UiSettings::default();
        assert_eq!(defaults.language, "vi");

        // Legacy settings without `language` field inside `ui` must fall back to `"vi"`
        let legacy_ui = r#"{
            "device_mode": "auto",
            "ui": {
                "theme": "obsidian",
                "accent": "blue"
            }
        }"#;
        fs::write(&storage.settings_file, legacy_ui).unwrap();
        let loaded_legacy = storage.load_settings();
        assert_eq!(loaded_legacy.ui.language, "vi");
        assert_eq!(loaded_legacy.ui.theme, "obsidian");

        // Saving and reloading `"en"`
        let mut updated = loaded_legacy;
        updated.ui.language = "en".into();
        storage.save_settings(&updated);

        let reloaded = storage.load_settings();
        assert_eq!(reloaded.ui.language, "en");
        let _ = fs::remove_dir_all(&tmp);
    }

    fn write_test_wav(path: &Path, sample_rate: u32, seconds: u32) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).unwrap();
        for _ in 0..(sample_rate * seconds) {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
    }

    #[test]
    fn test_output_files_list_delete_and_clear() {
        let tmp = std::env::temp_dir().join("speakvie_outputs_list_test");
        let _ = fs::remove_dir_all(&tmp);
        let storage = AppStorage::new(&tmp);

        // Hidden internal playback cache and non-audio file should be excluded
        write_test_wav(&storage.outputs_dir.join("current_playback.wav"), 24_000, 1);
        fs::write(storage.outputs_dir.join("notes.txt"), "ignore").unwrap();

        let job_wav = storage.outputs_dir.join("job_20261130_100000_raw.wav");
        let srt_wav = storage.outputs_dir.join("srt_20261130_100100_timeline.wav");
        write_test_wav(&job_wav, 24_000, 2);
        write_test_wav(&srt_wav, 48_000, 3);

        let list = storage.list_output_files();
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|f| f.file_name != "current_playback.wav"));

        let srt_entry = list.iter().find(|f| f.file_name.starts_with("srt_")).unwrap();
        assert!(srt_entry.is_srt);
        assert!((srt_entry.duration_sec.unwrap() - 3.0).abs() < 0.05);

        let job_entry = list.iter().find(|f| f.file_name.starts_with("job_")).unwrap();
        assert!(!job_entry.is_srt);
        assert!((job_entry.duration_sec.unwrap() - 2.0).abs() < 0.05);

        // Reject deleting outside outputs_dir
        let outside = tmp.join("outside.wav");
        fs::write(&outside, "keep").unwrap();
        assert!(storage.delete_output_file(&outside).is_err());
        assert!(outside.is_file());

        // Delete single output file
        storage.delete_output_file(&job_wav).unwrap();
        assert!(!job_wav.exists());
        assert_eq!(storage.list_output_files().len(), 1);

        // Clear remaining output files (also removes current_playback.wav)
        let cleared = storage.clear_output_files().unwrap();
        assert_eq!(cleared, 1);
        assert!(storage.list_output_files().is_empty());
        assert!(!storage.outputs_dir.join("current_playback.wav").exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_format_size_and_duration() {
        assert_eq!(format_file_size(512), "512 B");
        assert_eq!(format_file_size(2048), "2 KB");
        assert_eq!(format_file_size(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_duration_short(65.0), "01:05");
        assert_eq!(format_duration_short(3661.0), "01:01:01");
    }
}
