use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::sidecar::client::find_project_root;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Wav,
    Mp3,
}

fn resolve_ffmpeg_bin() -> PathBuf {
    let bundled = find_project_root()
        .join("runtime")
        .join("ffmpeg")
        .join("ffmpeg.exe");
    if bundled.is_file() {
        bundled
    } else {
        PathBuf::from("ffmpeg")
    }
}

fn ffmpeg_command() -> Command {
    let mut cmd = Command::new(resolve_ffmpeg_bin());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn check_ffmpeg_capabilities() -> (bool, bool) {
    let Ok(out) = ffmpeg_command().args(["-hide_banner", "-filters"]).output() else {
        return (false, false);
    };
    if !out.status.success() {
        return (false, false);
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let has_rubberband = stdout.contains("rubberband");
    (true, has_rubberband)
}

pub fn apply_speed_pitch(
    input_wav: &Path,
    output_wav: &Path,
    speed: f32,
    pitch_semitones: f32,
    prefer_rubberband: bool,
) -> Result<(), String> {
    if !input_wav.is_file() {
        return Err(format!(
            "Không tìm thấy file WAV nguồn: {}",
            input_wav.display()
        ));
    }
    if let Some(parent) = output_wav.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let speed = speed.clamp(0.5, 2.0);
    let pitch_semitones = pitch_semitones.clamp(-6.0, 6.0);

    if (speed - 1.0).abs() < 0.01 && pitch_semitones.abs() < 0.05 {
        if input_wav != output_wav {
            fs::copy(input_wav, output_wav)
                .map_err(|e| format!("Không thể sao chép file âm thanh: {e}"))?;
        }
        return Ok(());
    }

    let pitch_ratio = 2.0_f32.powf(pitch_semitones / 12.0);

    let filter = if prefer_rubberband {
        format!("rubberband=tempo={speed:.4}:pitch={pitch_ratio:.6}")
    } else {
        build_fallback_filter(speed, pitch_ratio)
    };

    let status = ffmpeg_command()
        .args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
        ])
        .arg(input_wav)
        .args(["-af", &filter, "-c:a", "pcm_s16le"])
        .arg(output_wav)
        .output()
        .map_err(|e| format!("Không thể chạy FFmpeg: {e}"))?;

    if !status.status.success() {
        let err_msg = String::from_utf8_lossy(&status.stderr);
        if prefer_rubberband {
            return apply_speed_pitch(input_wav, output_wav, speed, pitch_semitones, false);
        }
        return Err(format!("FFmpeg xử lý tốc độ/cao độ thất bại: {err_msg}"));
    }

    Ok(())
}

fn build_fallback_filter(speed: f32, pitch_ratio: f32) -> String {
    let base_rate = 48000.0_f32;
    let new_rate = (base_rate * pitch_ratio).round();
    let tempo_comp = (speed / pitch_ratio).clamp(0.5, 2.0);
    format!("asetrate={new_rate:.0},aresample=48000,atempo={tempo_comp:.4}")
}

pub fn prepare_reference_audio(src_path: &Path, dst_wav: &Path) -> Result<f32, String> {
    prepare_reference_audio_trimmed(src_path, dst_wav, None, None)
}

pub fn prepare_reference_audio_trimmed(
    src_path: &Path,
    dst_wav: &Path,
    start_sec: Option<f32>,
    end_sec: Option<f32>,
) -> Result<f32, String> {
    if !src_path.is_file() {
        return Err(format!("Không tìm thấy file mẫu: {}", src_path.display()));
    }
    if let Some(parent) = dst_wav.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Không thể tạo thư mục lưu giọng: {e}"))?;
    }

    let mut cmd = ffmpeg_command();
    cmd.args(["-y", "-hide_banner", "-loglevel", "error"]);
    if let Some(s) = start_sec {
        if s > 0.0 {
            cmd.args(["-ss", &format!("{s:.3}")]);
        }
    }
    if let Some(e) = end_sec {
        let s_val = start_sec.unwrap_or(0.0);
        if e > s_val {
            cmd.args(["-to", &format!("{e:.3}")]);
        }
    }
    cmd.arg("-i")
        .arg(src_path)
        .args(["-vn", "-ac", "1", "-ar", "24000", "-c:a", "pcm_s16le"])
        .arg(dst_wav);

    let output = cmd
        .output()
        .map_err(|e| format!("Lỗi chạy FFmpeg chuẩn hóa mẫu giọng: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Không thể tách/chuyển đổi file âm thanh mẫu: {err}"));
    }

    wav_duration_sec(dst_wav)
}

pub fn wav_duration_sec(wav_path: &Path) -> Result<f32, String> {
    let reader = hound::WavReader::open(wav_path)
        .map_err(|e| format!("Không thể đọc thông tin WAV: {e}"))?;
    let spec = reader.spec();
    let total_samples = reader.duration();
    if spec.sample_rate == 0 {
        return Ok(0.0);
    }
    Ok(total_samples as f32 / spec.sample_rate as f32)
}

pub fn export_audio(src_wav: &Path, dst_path: &Path, format: ExportFormat) -> Result<(), String> {
    if !src_wav.is_file() {
        return Err("Chưa có âm thanh nào được tạo để xuất.".into());
    }
    if let Some(parent) = dst_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    match format {
        ExportFormat::Wav => {
            fs::copy(src_wav, dst_path).map_err(|e| format!("Không thể lưu file WAV: {e}"))?;
            Ok(())
        }
        ExportFormat::Mp3 => {
            let output = ffmpeg_command()
                .args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
                .arg(src_wav)
                .args(["-codec:a", "libmp3lame", "-b:a", "192k"])
                .arg(dst_path)
                .output()
                .map_err(|e| format!("Không thể chạy FFmpeg xuất MP3: {e}"))?;
            if !output.status.success() {
                let err = String::from_utf8_lossy(&output.stderr);
                return Err(format!("Xuất MP3 thất bại: {err}"));
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn write_test_sine(path: &Path, sr: u32, secs: f32) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: sr,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).unwrap();
        let n = (sr as f32 * secs) as usize;
        for i in 0..n {
            let sample = (0.4 * (2.0 * PI * 440.0 * i as f32 / sr as f32).sin() * 32767.0) as i16;
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
    }

    #[test]
    fn test_ffmpeg_speed_pitch_and_mp3_export() {
        let (has_ff, has_rb) = check_ffmpeg_capabilities();
        assert!(has_ff, "FFmpeg must be installed");

        let tmp = std::env::temp_dir().join("speakvie_ffmpeg_test");
        let _ = fs::create_dir_all(&tmp);
        let src = tmp.join("src.wav");
        let fast = tmp.join("fast.wav");
        let mp3 = tmp.join("out.mp3");

        write_test_sine(&src, 24000, 2.0);
        apply_speed_pitch(&src, &fast, 1.5, 2.0, has_rb).unwrap();

        let dur = wav_duration_sec(&fast).unwrap();
        assert!(dur > 1.1 && dur < 1.55, "Expected ~1.33s, got {dur}s");

        export_audio(&fast, &mp3, ExportFormat::Mp3).unwrap();
        assert!(mp3.is_file());
        assert!(fs::metadata(&mp3).unwrap().len() > 1000);

        let trimmed = tmp.join("trimmed.wav");
        let dur_trim = prepare_reference_audio_trimmed(&src, &trimmed, Some(0.5), Some(1.5)).unwrap();
        assert!(dur_trim > 0.85 && dur_trim < 1.15, "Expected ~1.0s, got {dur_trim}s");

        let _ = fs::remove_dir_all(&tmp);
    }
}
