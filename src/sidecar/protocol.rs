use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SrtCueInput {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SrtCueReport {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub placed_start_ms: u64,
    pub actual_duration_ms: u64,
    pub applied_speed: f32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EnrolledVoiceInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub wav_path: String,
    pub duration_sec: f32,
    pub style_tag: String,
    pub source: String,
    #[serde(default)]
    pub is_preset: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SidecarCommand {
    Init {
        device: String,
    },
    Synthesize {
        job_id: String,
        text: String,
        voice_mode: String,
        voice_id: Option<String>,
        ref_audio: Option<String>,
        ref_text: Option<String>,
        sentence_pause_ms: u32,
        paragraph_pause_ms: u32,
        output_wav: String,
    },
    SynthesizeSrt {
        job_id: String,
        cues: Vec<SrtCueInput>,
        voice_mode: String,
        voice_id: Option<String>,
        ref_audio: Option<String>,
        ref_text: Option<String>,
        base_speed: f32,
        pitch_semitones: f32,
        max_auto_speed: f32,
        output_wav: String,
    },
    PreviewVoice {
        voice_id: String,
        text: String,
        output_wav: String,
    },
    EnrollVoice {
        voice_id: String,
        name: String,
        wav_path: String,
        style_tag: String,
        source: String,
        duration_sec: f32,
    },
    PullEdgeVoice {
        template_id: String,
        output_wav: String,
    },
    BatchImportFolder {
        folder_path: String,
        voices_dir: String,
        style_tag: String,
    },
    ImportVoicePack {
        pack_path: String,
    },
    ExportVoicePack {
        output_path: String,
    },
    DeleteCustomVoice {
        voice_id: String,
    },
    Cancel {
        job_id: Option<String>,
    },
    SwitchDevice {
        device: String,
    },
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PresetVoiceInfo {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SidecarEvent {
    Status {
        message: String,
    },
    Ready {
        device: String,
        backend: String,
        #[serde(default)]
        torch_cuda: bool,
        gpu_name: Option<String>,
        vram_mb: Option<u64>,
        preset_voices: Vec<PresetVoiceInfo>,
        sample_rate: u32,
    },
    Progress {
        job_id: String,
        current: usize,
        total: usize,
        preview: String,
    },
    Done {
        job_id: String,
        wav_path: String,
        duration_sec: f32,
        sample_rate: u32,
        chunks_count: usize,
    },
    SrtDone {
        job_id: String,
        wav_path: String,
        duration_sec: f32,
        sample_rate: u32,
        cue_reports: Vec<SrtCueReport>,
    },
    PreviewReady {
        voice_id: String,
        wav_path: String,
    },
    VoiceEnrolled {
        voice: EnrolledVoiceInfo,
    },
    BatchVoicesImported {
        voices: Vec<EnrolledVoiceInfo>,
    },
    PackExported {
        output_path: String,
        count: usize,
    },
    Cancelled {
        job_id: String,
    },
    Error {
        job_id: Option<String>,
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_roundtrip() {
        let cmd = SidecarCommand::Synthesize {
            job_id: "job-1".into(),
            text: "Xin chào Việt Nam".into(),
            voice_mode: "preset".into(),
            voice_id: Some("Binh".into()),
            ref_audio: None,
            ref_text: None,
            sentence_pause_ms: 250,
            paragraph_pause_ms: 550,
            output_wav: "data/outputs/raw.wav".into(),
        };
        let json = serde_json::to_string(&cmd).unwrap();
        assert!(json.contains("\"type\":\"synthesize\""));
        let decoded: SidecarCommand = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, decoded);
    }

    #[test]
    fn event_roundtrip() {
        let raw = r#"{"type":"ready","device":"cuda","backend":"pytorch","gpu_name":"NVIDIA GeForce RTX 2050","vram_mb":4096,"preset_voices":[{"id":"Binh","name":"Binh","description":"Bắc"}],"sample_rate":48000}"#;
        let ev: SidecarEvent = serde_json::from_str(raw).unwrap();
        match ev {
            SidecarEvent::Ready {
                device,
                vram_mb,
                preset_voices,
                ..
            } => {
                assert_eq!(device, "cuda");
                assert_eq!(vram_mb, Some(4096));
                assert_eq!(preset_voices.len(), 1);
            }
            other => panic!("Unexpected event: {:?}", other),
        }
    }

    #[test]
    fn preview_protocol_roundtrip() {
        let cmd = SidecarCommand::PreviewVoice {
            voice_id: "Trúc Ly".into(),
            text: "Xin chào".into(),
            output_wav: "data/previews/preview.wav".into(),
        };
        let encoded = serde_json::to_string(&cmd).unwrap();
        assert!(encoded.contains("\"type\":\"preview_voice\""));
        let decoded: SidecarCommand = serde_json::from_str(&encoded).unwrap();
        assert_eq!(cmd, decoded);

        let ev = SidecarEvent::PreviewReady {
            voice_id: "Trúc Ly".into(),
            wav_path: "data/previews/preview.wav".into(),
        };
        let ev_json = serde_json::to_string(&ev).unwrap();
        assert!(ev_json.contains("\"type\":\"preview_ready\""));
        let ev_dec: SidecarEvent = serde_json::from_str(&ev_json).unwrap();
        assert_eq!(ev, ev_dec);
    }

    #[test]
    fn srt_protocol_roundtrip() {
        let cmd = SidecarCommand::SynthesizeSrt {
            job_id: "srt-1".into(),
            cues: vec![SrtCueInput {
                index: 1,
                start_ms: 500,
                end_ms: 2500,
                text: "Xin chào".into(),
            }],
            voice_mode: "preset".into(),
            voice_id: Some("Trúc Ly".into()),
            ref_audio: None,
            ref_text: None,
            base_speed: 1.0,
            pitch_semitones: 0.0,
            max_auto_speed: 1.5,
            output_wav: "data/outputs/srt.wav".into(),
        };
        let encoded = serde_json::to_string(&cmd).unwrap();
        assert!(encoded.contains("\"type\":\"synthesize_srt\""));
        let decoded: SidecarCommand = serde_json::from_str(&encoded).unwrap();
        assert_eq!(cmd, decoded);

        let ev = SidecarEvent::SrtDone {
            job_id: "srt-1".into(),
            wav_path: "data/outputs/srt.wav".into(),
            duration_sec: 2.5,
            sample_rate: 48000,
            cue_reports: vec![SrtCueReport {
                index: 1,
                start_ms: 500,
                end_ms: 2500,
                placed_start_ms: 500,
                actual_duration_ms: 1800,
                applied_speed: 1.0,
                status: "exact".into(),
            }],
        };
        let ev_json = serde_json::to_string(&ev).unwrap();
        assert!(ev_json.contains("\"type\":\"srt_done\""));
        let ev_dec: SidecarEvent = serde_json::from_str(&ev_json).unwrap();
        assert_eq!(ev, ev_dec);
    }

    #[test]
    fn voice_hub_protocol_roundtrip() {
        let cmd = SidecarCommand::PullEdgeVoice {
            template_id: "review_nam_tram".into(),
            output_wav: "data/voices/review_nam_tram.wav".into(),
        };
        let s = serde_json::to_string(&cmd).unwrap();
        assert!(s.contains("\"type\":\"pull_edge_voice\""));
        assert_eq!(serde_json::from_str::<SidecarCommand>(&s).unwrap(), cmd);

        let ev = SidecarEvent::VoiceEnrolled {
            voice: EnrolledVoiceInfo {
                id: "review_nam_tram".into(),
                name: "Nam Trầm Review Phim".into(),
                description: None,
                wav_path: "data/voices/review_nam_tram.wav".into(),
                duration_sec: 6.2,
                style_tag: "Review phim".into(),
                source: "edge_offline".into(),
                is_preset: false,
            },
        };
        let es = serde_json::to_string(&ev).unwrap();
        assert!(es.contains("\"type\":\"voice_enrolled\""));
        assert_eq!(serde_json::from_str::<SidecarEvent>(&es).unwrap(), ev);
    }
}
