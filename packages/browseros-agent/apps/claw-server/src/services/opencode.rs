use crate::{
    config::Config,
    error::{AppError, AppResult},
};
use base64::Engine;
use reqwest::header::AUTHORIZATION;
use serde::{Deserialize, Serialize};
use std::{process::Stdio, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, Command},
    sync::Mutex,
    time::{sleep, timeout},
};
use tracing::info;

const DEFAULT_OPENCODE_PORT: u16 = 43111;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const HEALTH_POLL: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenCodeStatus {
    pub managed: bool,
    pub running: bool,
    pub healthy: bool,
    pub version: Option<String>,
    pub pid: Option<u32>,
    pub port: Option<u16>,
    pub base_url: Option<String>,
    pub binary_path: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenCodeModel {
    pub id: String,
    pub model_id: String,
    pub provider_id: String,
    pub name: String,
    pub enabled: bool,
    pub status: Option<String>,
}

#[derive(Debug)]
struct ManagedProcess {
    child: Child,
    port: u16,
    base_url: String,
    binary_path: String,
    password: String,
}

#[derive(Debug)]
struct Inner {
    process: Option<ManagedProcess>,
    last_error: Option<String>,
    last_version: Option<String>,
}

#[derive(Clone)]
pub struct OpenCodeService {
    inner: Arc<Mutex<Inner>>,
    http: reqwest::Client,
}

impl OpenCodeService {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("reqwest client");
        Self {
            inner: Arc::new(Mutex::new(Inner {
                process: None,
                last_error: None,
                last_version: None,
            })),
            http,
        }
    }

    pub async fn status(&self) -> OpenCodeStatus {
        let mut inner = self.inner.lock().await;
        let (managed, pid, port, base_url, binary_path, password) =
            if let Some(p) = inner.process.as_mut() {
                let pid = p.child.id();
                (
                    true,
                    pid,
                    Some(p.port),
                    Some(p.base_url.clone()),
                    Some(p.binary_path.clone()),
                    Some(p.password.clone()),
                )
            } else {
                (false, None, None, None, None, None)
            };

        let mut healthy = false;
        let mut version = inner.last_version.clone();
        let mut last_error = inner.last_error.clone();
        if let (Some(base_url), Some(password)) = (base_url.clone(), password) {
            match self.fetch_info(&base_url, &password).await {
                Ok(info) => {
                    healthy = true;
                    version = info.version.clone().or(version);
                    inner.last_version = version.clone();
                    inner.last_error = None;
                    last_error = None;
                }
                Err(err) => {
                    last_error = Some(err.to_string());
                    inner.last_error = last_error.clone();
                }
            }
        }

        OpenCodeStatus {
            managed,
            running: pid.is_some(),
            healthy,
            version,
            pid,
            port,
            base_url,
            binary_path,
            last_error,
        }
    }

    pub async fn ensure_running(&self, config: &Config) -> AppResult<OpenCodeStatus> {
        if !config.opencode_enabled {
            return Err(AppError::Internal(
                "managed opencode runtime is disabled (set CLAW_OPENCODE_ENABLED=1)".to_string(),
            ));
        }
        {
            let mut inner = self.inner.lock().await;
            let needs_restart = match inner.process.as_mut() {
                Some(proc) => proc
                    .child
                    .try_wait()
                    .map_err(|e| AppError::Internal(format!("opencode process status: {e}")))?
                    .is_some(),
                None => true,
            };
            if !needs_restart {
                drop(inner);
                let status = self.status().await;
                if status.healthy {
                    return Ok(status);
                }
            } else if inner.process.is_some() {
                inner.process = None;
            }
        }
        self.start(config).await
    }

    /// Returns the managed OpenCode base URL and basic-auth password for internal proxy use.
    /// Does not expose credentials outside the backend.
    pub async fn connection_info(&self, config: &Config) -> AppResult<(String, String)> {
        self.ensure_running(config).await?;
        self.connection().await
    }

    pub async fn start(&self, config: &Config) -> AppResult<OpenCodeStatus> {
        if !config.opencode_enabled {
            return Err(AppError::Internal(
                "managed opencode runtime is disabled (set CLAW_OPENCODE_ENABLED=1)".to_string(),
            ));
        }
        // If an existing managed process is present, stop it before starting a new one.
        self.stop().await?;

        let binary = resolve_opencode_binary(config).await?;
        let port = select_port(DEFAULT_OPENCODE_PORT);
        let base_url = format!("http://127.0.0.1:{port}");
        let password = generate_password();
        let data_dir = config.browserclaw_dir.join("opencode");
        tokio::fs::create_dir_all(&data_dir)
            .await
            .map_err(|e| AppError::Internal(format!("create opencode data dir: {e}")))?;

        let mut cmd = Command::new(&binary);
        cmd.arg("serve")
            .arg("--hostname").arg("127.0.0.1")
            .arg("--port").arg(port.to_string())
            // OpenCode v2.4.5 honors OPENCODE_PASSWORD for serve Basic auth in local runs;
            // keep OPENCODE_SERVER_PASSWORD for compatibility with other builds.
            .env("OPENCODE_PASSWORD", &password)
            .env("OPENCODE_SERVER_PASSWORD", &password)
            .env("OPENCODE_SERVER_USERNAME", "opencode")
            .current_dir(&config.browserclaw_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        // NOTE: do not override XDG dirs by default. OpenCode model/provider discovery
        // depends on the user's existing OpenCode config/state. Isolating here can hide
        // configured providers/models (observed: /api/model returned empty in an
        // XDG-isolated serve, while providers remained visible). V1 needs reliable
        // local model discovery; isolation can be revisited with explicit config sync.

        info!(port, binary = %binary, "starting managed opencode serve");
        let mut child = cmd.spawn().map_err(|e| AppError::Internal(format!("failed to start opencode serve: {e}")))?;
        let pid = child.id();

        if let Some(stdout) = child.stdout.take() {
            tokio::spawn(log_stream("opencode-stdout", stdout));
        }
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(log_stream("opencode-stderr", stderr));
        }

        let deadline = tokio::time::Instant::now() + STARTUP_TIMEOUT;
        let mut last_err = String::from("unknown error");
        loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|e| AppError::Internal(format!("opencode process status: {e}")))?
            {
                let msg = format!("opencode serve exited before healthy: {status}");
                let mut inner = self.inner.lock().await;
                inner.last_error = Some(msg.clone());
                return Err(AppError::Internal(msg));
            }
            match self.fetch_info(&base_url, &password).await {
                Ok(info) => {
                    let version = info.version.clone();
                    let mut inner = self.inner.lock().await;
                    inner.last_version = version.clone();
                    inner.last_error = None;
                    inner.process = Some(ManagedProcess {
                        child,
                        port,
                        base_url: base_url.clone(),
                        binary_path: binary.clone(),
                        password: password.clone(),
                    });
                    info!(pid = ?pid, port, version = ?version, "managed opencode serve is healthy");
                    return Ok(OpenCodeStatus {
                        managed: true,
                        running: true,
                        healthy: true,
                        version,
                        pid,
                        port: Some(port),
                        base_url: Some(base_url),
                        binary_path: Some(binary),
                        last_error: None,
                    });
                }
                Err(err) => {
                    last_err = err.to_string();
                    if tokio::time::Instant::now() >= deadline {
                        let _ = child.kill().await;
                        let msg = format!("opencode serve did not become healthy: {last_err}");
                        let mut inner = self.inner.lock().await;
                        inner.last_error = Some(msg.clone());
                        return Err(AppError::Internal(msg));
                    }
                    sleep(HEALTH_POLL).await;
                }
            }
        }
    }

    pub async fn stop(&self) -> AppResult<OpenCodeStatus> {
        let mut inner = self.inner.lock().await;
        if let Some(mut proc) = inner.process.take() {
            let _ = proc.child.kill().await;
            let _ = timeout(Duration::from_secs(3), proc.child.wait()).await;
        }
        inner.last_error = None;
        drop(inner);
        Ok(self.status().await)
    }

    pub async fn list_models(&self) -> AppResult<Vec<OpenCodeModel>> {
        let (base_url, password) = self.connection().await?;
        let value = self.get_json(&base_url, &password, "/api/model").await?;
        let items = value.get("data").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut out = Vec::new();
        for item in items {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let model_id = item.get("modelID").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let provider_id = item.get("providerID").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or(&id).to_string();
            let enabled = item.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
            let status = item.get("status").and_then(|v| v.as_str()).map(|s| s.to_string());
            if id.is_empty() { continue; }
            out.push(OpenCodeModel { id, model_id, provider_id, name, enabled, status });
        }
        Ok(out)
    }

    pub async fn list_providers(&self) -> AppResult<serde_json::Value> {
        let (base_url, password) = self.connection().await?;
        self.get_json(&base_url, &password, "/api/provider").await
    }

    async fn connection(&self) -> AppResult<(String, String)> {
        let inner = self.inner.lock().await;
        let proc = inner.process.as_ref().ok_or_else(|| AppError::Internal("managed opencode runtime is not running".to_string()))?;
        Ok((proc.base_url.clone(), proc.password.clone()))
    }

    async fn fetch_info(&self, base_url: &str, password: &str) -> AppResult<OpenCodeInfo> {
        let value = self.get_json(base_url, password, "/api/info").await?;
        Ok(serde_json::from_value(value).map_err(|e| AppError::Internal(format!("parse opencode info: {e}")))?)
    }

    async fn get_json(&self, base_url: &str, password: &str, path: &str) -> AppResult<serde_json::Value> {
        let url = format!("{base_url}{path}");
        let auth = basic_auth(password);
        let resp = self.http.get(&url)
            .header(AUTHORIZATION, auth)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("opencode request failed: {e}")))?;
        let status = resp.status();
        let body = resp.bytes().await.map_err(|e| AppError::Internal(format!("read opencode response: {e}")))?;
        if !status.is_success() {
            let text = String::from_utf8_lossy(&body);
            return Err(AppError::Internal(format!("opencode {path} returned {status}: {text}")));
        }
        serde_json::from_slice(&body).map_err(|e| AppError::Internal(format!("parse opencode json: {e}")))
    }
}

#[derive(Debug, Deserialize)]
struct OpenCodeInfo {
    version: Option<String>,
    #[allow(dead_code)]
    pid: Option<u32>,
}

fn basic_auth(password: &str) -> String {
    let raw = format!("opencode:{password}");
    format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(raw.as_bytes()))
}

fn generate_password() -> String {
    // simple random hex without adding rand dep usage complexity
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("bos-{nanos:x}-{}", std::process::id())
}

fn select_port(preferred: u16) -> u16 {
    // if preferred busy, ask OS for a free port
    if std::net::TcpListener::bind(("127.0.0.1", preferred)).is_ok() {
        return preferred;
    }
    std::net::TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(preferred)
}

async fn resolve_opencode_binary(config: &Config) -> AppResult<String> {
    // Prefer explicit config/env override.
    if let Some(v) = &config.opencode_binary {
        if !v.trim().is_empty() {
            return Ok(v.clone());
        }
    }
    // Windows: try where.exe
    #[cfg(windows)]
    {
        let output = Command::new("where.exe")
            .arg("opencode")
            .output()
            .await
            .map_err(|e| AppError::Internal(format!("failed to locate opencode: {e}")))?;
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut candidates: Vec<String> = stdout
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            // Prefer .exe over .cmd shim for reliable process control.
            candidates.sort_by_key(|p| {
                let lower = p.to_lowercase();
                if lower.ends_with(".exe") {
                    0
                } else if lower.ends_with(".cmd") {
                    1
                } else {
                    2
                }
            });
            if let Some(best) = candidates.into_iter().next() {
                let lower = best.to_lowercase();
                if lower.ends_with(".cmd") || lower.ends_with(".ps1") {
                    if let Some(exe) = resolve_windows_npm_exe(&best).await {
                        return Ok(exe);
                    }
                }
                return Ok(best);
            }
        }
    }
    // Fallback to PATH name.
    Ok("opencode".to_string())
}

#[cfg(windows)]
async fn resolve_windows_npm_exe(shim: &str) -> Option<String> {
    let p = std::path::PathBuf::from(shim);
    let parent = p.parent()?;
    let candidate = parent.join("node_modules").join("@opencode").join("cli").join("bin").join("opencode.exe");
    if tokio::fs::metadata(&candidate).await.is_ok() {
        return Some(candidate.to_string_lossy().to_string());
    }
    None
}

async fn log_stream(name: &'static str, stream: impl tokio::io::AsyncRead + Unpin) {
    let mut lines = BufReader::new(stream).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        info!(target: "opencode", stream = name, "{line}");
    }
}
