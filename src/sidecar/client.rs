use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::sidecar::protocol::{SidecarCommand, SidecarEvent};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct SidecarClient {
    child: Arc<Mutex<Option<Child>>>,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    pub events_rx: Receiver<SidecarEvent>,
}

pub fn find_project_root() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = cur {
            candidates.push(dir.clone());
            cur = dir.parent().map(Path::to_path_buf);
        }
    }

    for dir in &candidates {
        if dir.join("worker").join("server.py").is_file() {
            return dir.clone();
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn find_python_executable(root: &Path) -> PathBuf {
    let venv_py = root.join(".venv").join("Scripts").join("python.exe");
    if venv_py.is_file() {
        return venv_py;
    }
    let venv_py_unix = root.join(".venv").join("bin").join("python");
    if venv_py_unix.is_file() {
        return venv_py_unix;
    }
    PathBuf::from("python")
}

pub fn ensure_portable_runtime_ready(root: &Path) {
    let venv_py = root.join(".venv").join("Scripts").join("python.exe");
    if venv_py.is_file() {
        return;
    }
    let setup_bat = root.join("runtime").join("setup_env.bat");
    if !setup_bat.is_file() {
        return;
    }
    let _ = Command::new("cmd.exe")
        .arg("/C")
        .arg("runtime\\setup_env.bat")
        .current_dir(root)
        .status();
}

impl SidecarClient {
    pub fn spawn(ctx: Option<egui::Context>, log_dir: &Path) -> Result<Self, String> {
        let root = find_project_root();
        ensure_portable_runtime_ready(&root);
        let python_exe = find_python_executable(&root);
        let server_py = root.join("worker").join("server.py");
        if !server_py.is_file() {
            return Err(format!(
                "Không tìm thấy worker/server.py trong {}",
                root.display()
            ));
        }

        let _ = fs::create_dir_all(log_dir);
        let log_path = log_dir.join("worker.log");

        let mut cmd = Command::new(&python_exe);
        cmd.arg("-u")
            .arg("-m")
            .arg("worker.server")
            .current_dir(&root)
            .env("PYTHONUTF8", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let ffmpeg_dir = root.join("runtime").join("ffmpeg");
        let espeak_dir = root.join("runtime").join("espeak-ng");
        let mut path_entries: Vec<PathBuf> = Vec::new();
        if ffmpeg_dir.is_dir() {
            path_entries.push(ffmpeg_dir);
        }
        if espeak_dir.is_dir() {
            path_entries.push(espeak_dir.clone());
        }
        if !path_entries.is_empty() {
            if let Some(existing_path) = std::env::var_os("PATH") {
                path_entries.extend(std::env::split_paths(&existing_path));
            }
            if let Ok(joined) = std::env::join_paths(path_entries) {
                cmd.env("PATH", joined);
            }
        }

        let bundled_espeak_dll = espeak_dir.join("libespeak-ng.dll");
        if bundled_espeak_dll.is_file() {
            cmd.env("PHONEMIZER_ESPEAK_LIBRARY", bundled_espeak_dll);
        }
        let bundled_espeak_data = espeak_dir.join("espeak-ng-data");
        if bundled_espeak_data.is_dir() {
            cmd.env("ESPEAK_DATA_PATH", bundled_espeak_data);
        }

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd.spawn().map_err(|e| {
            format!(
                "Không thể khởi chạy Python AI worker ({}): {}",
                python_exe.display(),
                e
            )
        })?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Không mở được stdin cho Python worker".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Không mở được stdout cho Python worker".to_string())?;
        let stderr = child.stderr.take();

        let (tx, rx): (Sender<SidecarEvent>, Receiver<SidecarEvent>) = mpsc::channel();

        // Drain stdout (NDJSON events)
        let tx_out = tx.clone();
        let ctx_out = ctx.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line_res in reader.lines() {
                match line_res {
                    Ok(line) => {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        match serde_json::from_str::<SidecarEvent>(trimmed) {
                            Ok(ev) => {
                                let _ = tx_out.send(ev);
                                if let Some(ref c) = ctx_out {
                                    c.request_repaint();
                                }
                            }
                            Err(err) => {
                                let _ = tx_out.send(SidecarEvent::Error {
                                    job_id: None,
                                    message: format!("Lỗi giải mã JSON từ AI worker: {err}"),
                                });
                                if let Some(ref c) = ctx_out {
                                    c.request_repaint();
                                }
                            }
                        }
                    }
                    Err(err) => {
                        let _ = tx_out.send(SidecarEvent::Error {
                            job_id: None,
                            message: format!("Mất kết nối với AI worker: {err}"),
                        });
                        if let Some(ref c) = ctx_out {
                            c.request_repaint();
                        }
                        break;
                    }
                }
            }
        });

        // Drain stderr to worker.log so pipe never blocks
        if let Some(err_stream) = stderr {
            thread::spawn(move || {
                let mut log_file = OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(&log_path)
                    .ok();
                let reader = BufReader::new(err_stream);
                for line in reader.lines().map_while(Result::ok) {
                    if let Some(ref mut f) = log_file {
                        let _ = writeln!(f, "{line}");
                    }
                }
            });
        }

        Ok(Self {
            child: Arc::new(Mutex::new(Some(child))),
            stdin: Arc::new(Mutex::new(Some(stdin))),
            events_rx: rx,
        })
    }

    pub fn send(&self, command: &SidecarCommand) -> Result<(), String> {
        let payload =
            serde_json::to_string(command).map_err(|e| format!("Serialize error: {e}"))?;
        let mut guard = self
            .stdin
            .lock()
            .map_err(|_| "Sidecar stdin lock poisoned".to_string())?;
        if let Some(ref mut stdin) = *guard {
            writeln!(stdin, "{payload}").map_err(|e| format!("Gửi lệnh tới AI lỗi: {e}"))?;
            stdin
                .flush()
                .map_err(|e| format!("Flush lệnh tới AI lỗi: {e}"))?;
            Ok(())
        } else {
            Err("AI worker đã dừng.".into())
        }
    }

    pub fn shutdown(&self) {
        let _ = self.send(&SidecarCommand::Shutdown);
        if let Ok(mut guard) = self.stdin.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.child.lock() {
            if let Some(ref mut child) = *guard {
                std::thread::sleep(std::time::Duration::from_millis(150));
                let _ = child.kill();
                let _ = child.wait();
            }
            *guard = None;
        }
    }
}

impl Drop for SidecarClient {
    fn drop(&mut self) {
        self.shutdown();
    }
}
