use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};

pub struct MicRecorder {
    stream: Option<Stream>,
    writer: Option<Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>>,
    pub is_recording: bool,
    pub level: Arc<AtomicU32>,
    started_at: Option<Instant>,
    stop_flag: Arc<AtomicBool>,
}

impl MicRecorder {
    pub fn new() -> Self {
        Self {
            stream: None,
            writer: None,
            is_recording: false,
            level: Arc::new(AtomicU32::new(0)),
            started_at: None,
            stop_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&mut self, output_wav: &Path) -> Result<(), String> {
        if self.is_recording {
            return Ok(());
        }
        if let Some(parent) = output_wav.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| "Không tìm thấy micro đầu vào trên máy.".to_string())?;
        let config = device
            .default_input_config()
            .map_err(|e| format!("Không thể đọc cấu hình micro: {e}"))?;

        let sample_rate = config.sample_rate().0;
        let channels = config.channels().max(1) as usize;
        let wav_spec = hound::WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let writer = hound::WavWriter::create(output_wav, wav_spec)
            .map_err(|e| format!("Không thể tạo file ghi âm: {e}"))?;
        let writer_arc = Arc::new(Mutex::new(Some(writer)));
        let writer_cb = Arc::clone(&writer_arc);

        let level_cb = Arc::clone(&self.level);
        let stop_cb = Arc::clone(&self.stop_flag);
        stop_cb.store(false, Ordering::SeqCst);

        let err_fn = |err| {
            eprintln!("Mic recording error: {err}");
        };

        let stream_config: cpal::StreamConfig = config.clone().into();
        let stream = match config.sample_format() {
            SampleFormat::F32 => device.build_input_stream(
                &stream_config,
                move |data: &[f32], _| {
                    if stop_cb.load(Ordering::Relaxed) {
                        return;
                    }
                    write_mono_samples(data, channels, &writer_cb, &level_cb);
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => device.build_input_stream(
                &stream_config,
                move |data: &[i16], _| {
                    if stop_cb.load(Ordering::Relaxed) {
                        return;
                    }
                    let floats: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                    write_mono_samples(&floats, channels, &writer_cb, &level_cb);
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => device.build_input_stream(
                &stream_config,
                move |data: &[u16], _| {
                    if stop_cb.load(Ordering::Relaxed) {
                        return;
                    }
                    let floats: Vec<f32> = data
                        .iter()
                        .map(|&s| (s as f32 - 32768.0) / 32768.0)
                        .collect();
                    write_mono_samples(&floats, channels, &writer_cb, &level_cb);
                },
                err_fn,
                None,
            ),
            other => {
                return Err(format!("Định dạng micro chưa được hỗ trợ: {other:?}"));
            }
        }
        .map_err(|e| format!("Không thể mở luồng ghi âm micro: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("Không thể bắt đầu ghi âm: {e}"))?;

        self.stream = Some(stream);
        self.writer = Some(writer_arc);
        self.is_recording = true;
        self.started_at = Some(Instant::now());
        Ok(())
    }

    pub fn stop(&mut self) -> Result<f32, String> {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.stream = None;
        self.is_recording = false;
        self.level.store(0, Ordering::Relaxed);
        let elapsed = self
            .started_at
            .take()
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.0);

        if let Some(writer_arc) = self.writer.take() {
            if let Ok(mut guard) = writer_arc.lock() {
                if let Some(writer) = guard.take() {
                    writer
                        .finalize()
                        .map_err(|e| format!("Lỗi hoàn tất file ghi âm: {e}"))?;
                }
            }
        }
        Ok(elapsed)
    }

    pub fn current_level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    pub fn elapsed_sec(&self) -> f32 {
        if !self.is_recording {
            return 0.0;
        }
        self.started_at
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.0)
    }
}

fn write_mono_samples(
    interleaved: &[f32],
    channels: usize,
    writer_arc: &Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>,
    level_atomic: &Arc<AtomicU32>,
) {
    let mut sum_sq = 0.0_f32;
    let mut count = 0_usize;

    if let Ok(mut guard) = writer_arc.try_lock() {
        if let Some(ref mut writer) = *guard {
            for frame in interleaved.chunks(channels) {
                let mono: f32 = frame.iter().copied().sum::<f32>() / channels as f32;
                sum_sq += mono * mono;
                count += 1;
                let sample_i16 = (mono.clamp(-1.0, 1.0) * 32767.0) as i16;
                let _ = writer.write_sample(sample_i16);
            }
        }
    }

    if count > 0 {
        let rms = (sum_sq / count as f32).sqrt().min(1.0);
        level_atomic.store(rms.to_bits(), Ordering::Relaxed);
    }
}

impl Drop for MicRecorder {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
