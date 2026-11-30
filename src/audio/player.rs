use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};

pub struct AudioPlayer {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    pub current_path: Option<PathBuf>,
    pub waveform_peaks: Vec<f32>,
    pub duration_sec: f32,
    pub volume: f32,
    is_paused: bool,
}

impl AudioPlayer {
    pub fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            _stream: stream,
            stream_handle: handle,
            sink: None,
            current_path: None,
            waveform_peaks: Vec::new(),
            duration_sec: 0.0,
            volume: 0.9,
            is_paused: true,
        }
    }

    pub fn load(&mut self, wav_path: &Path, auto_play: bool) -> Result<(), String> {
        self.stop();

        let (peaks, duration) = compute_waveform_and_duration(wav_path, 160)?;
        self.waveform_peaks = peaks;
        self.duration_sec = duration;
        self.current_path = Some(wav_path.to_path_buf());

        self.rebuild_sink(auto_play)?;
        Ok(())
    }

    fn rebuild_sink(&mut self, auto_play: bool) -> Result<(), String> {
        let Some(ref handle) = self.stream_handle else {
            return Err("Không tìm thấy thiết bị phát âm thanh trên Windows.".into());
        };
        let Some(ref path) = self.current_path else {
            return Ok(());
        };

        let file = File::open(path).map_err(|e| format!("Không thể mở file âm thanh: {e}"))?;
        let source = Decoder::new(BufReader::new(file))
            .map_err(|e| format!("Không thể giải mã âm thanh: {e}"))?;

        let sink = Sink::try_new(handle)
            .map_err(|e| format!("Không thể tạo bộ phát âm thanh: {e}"))?;
        sink.set_volume(self.volume);
        sink.append(source);
        if auto_play {
            sink.play();
            self.is_paused = false;
        } else {
            sink.pause();
            self.is_paused = true;
        }
        self.sink = Some(sink);
        Ok(())
    }

    pub fn play(&mut self) {
        if let Some(ref sink) = self.sink {
            if sink.empty() {
                let _ = self.rebuild_sink(true);
                return;
            }
            sink.play();
            self.is_paused = false;
        } else if self.current_path.is_some() {
            let _ = self.rebuild_sink(true);
        }
    }

    pub fn pause(&mut self) {
        if let Some(ref sink) = self.sink {
            sink.pause();
            self.is_paused = true;
        }
    }

    pub fn toggle(&mut self) {
        if self.is_playing() {
            self.pause();
        } else {
            self.play();
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.is_paused = true;
    }

    pub fn stop_and_unload(&mut self) {
        self.stop();
        self.current_path = None;
        self.waveform_peaks.clear();
        self.duration_sec = 0.0;
    }

    pub fn seek(&mut self, target_sec: f32) {
        if self.current_path.is_none() || self.duration_sec <= 0.0 {
            return;
        }
        let clamped = target_sec.clamp(0.0, (self.duration_sec - 0.02).max(0.0));
        let was_playing = self.is_playing();

        let need_rebuild = match self.sink {
            Some(ref sink) => sink.empty() || sink.try_seek(Duration::from_secs_f32(clamped)).is_err(),
            None => true,
        };

        if need_rebuild && self.rebuild_sink(was_playing).is_ok() {
            if let Some(ref sink) = self.sink {
                let _ = sink.try_seek(Duration::from_secs_f32(clamped));
            }
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(ref sink) = self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn is_playing(&self) -> bool {
        match self.sink {
            Some(ref sink) => !self.is_paused && !sink.empty(),
            None => false,
        }
    }

    pub fn position_sec(&self) -> f32 {
        match self.sink {
            Some(ref sink) if !sink.empty() => {
                sink.get_pos().as_secs_f32().min(self.duration_sec)
            }
            _ => 0.0,
        }
    }
}

fn compute_waveform_and_duration(wav_path: &Path, num_bars: usize) -> Result<(Vec<f32>, f32), String> {
    let mut reader = hound::WavReader::open(wav_path)
        .map_err(|e| format!("Không thể đọc file WAV: {e}"))?;
    let spec = reader.spec();
    let channels = spec.channels.max(1) as usize;
    let sr = spec.sample_rate.max(1) as f32;

    let mono_samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            let max_val = (1_i64 << (spec.bits_per_sample.saturating_sub(1).min(30))) as f32;
            let raw: Vec<i32> = reader.samples::<i32>().filter_map(Result::ok).collect();
            raw.chunks(channels)
                .map(|frame| {
                    let sum: f32 = frame.iter().map(|&s| s as f32 / max_val).sum();
                    sum / channels as f32
                })
                .collect()
        }
        hound::SampleFormat::Float => {
            let raw: Vec<f32> = reader.samples::<f32>().filter_map(Result::ok).collect();
            raw.chunks(channels)
                .map(|frame| {
                    let sum: f32 = frame.iter().copied().sum();
                    sum / channels as f32
                })
                .collect()
        }
    };

    let duration = mono_samples.len() as f32 / sr;
    if mono_samples.is_empty() || num_bars == 0 {
        return Ok((vec![0.05; num_bars], duration));
    }

    let step = (mono_samples.len() as f32 / num_bars as f32).max(1.0);
    let mut peaks = Vec::with_capacity(num_bars);
    for i in 0..num_bars {
        let start = (i as f32 * step) as usize;
        let end = (((i + 1) as f32 * step) as usize).min(mono_samples.len());
        let mut peak = 0.0_f32;
        for &s in &mono_samples[start..end.max(start + 1).min(mono_samples.len())] {
            let abs_s = s.abs();
            if abs_s > peak {
                peak = abs_s;
            }
        }
        peaks.push(peak.clamp(0.04, 1.0));
    }

    Ok((peaks, duration))
}
