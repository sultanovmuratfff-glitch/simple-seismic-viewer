use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AutomationScript {
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    pub steps: Vec<AutomationStep>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutomationStep {
    OpenLocalFolder {
        path: String,
    },
    WaitIdle {
        #[serde(default)]
        timeout_ms: Option<u64>,
    },
    WaitFrames {
        count: usize,
    },
    AssertVolumeCount {
        min: usize,
        #[serde(default)]
        max: Option<usize>,
    },
    AssertVolumeExists {
        name: String,
    },
    SwitchWorkspace {
        index: usize,
    },
    SetMode {
        mode: String,
    },
    AddWindow {
        view: String,
    },
    SetSliceAxis {
        axis: String,
    },
    SetSliceIndex {
        index: usize,
    },
    SetColormap {
        name: String,
    },
    OpenRemotePalette,
    CloseRemotePalette,
    ConnectSftp {
        host: String,
        remote_path: String,
        #[serde(default)]
        ssh_config_path: Option<String>,
    },
    ConnectCloud {
        uri: String,
        #[serde(default)]
        endpoint: Option<String>,
        #[serde(default)]
        region: Option<String>,
        #[serde(default)]
        access_key: Option<String>,
        #[serde(default)]
        secret_key: Option<String>,
        #[serde(default)]
        anonymous: Option<bool>,
        #[serde(default)]
        allow_http: Option<bool>,
        #[serde(default)]
        virtual_hosted: Option<bool>,
    },
    AssertRemoteConnected {
        expected: bool,
    },
    CloseRemote,
    #[serde(rename = "create_4d_series")]
    Create4dSeries {
        name: String,
    },
    #[serde(rename = "set_4d_frame")]
    Set4dFrame {
        index: usize,
    },
    #[serde(rename = "set_3d_cutaway")]
    Set3dCutaway {
        enabled: bool,
    },
    #[serde(rename = "set_3d_camera")]
    Set3dCamera {
        yaw_deg: f32,
        pitch_deg: f32,
        zoom: f32,
    },
    #[serde(rename = "set_3d_slices")]
    Set3dSlices {
        inline: usize,
        xline: usize,
        time: usize,
    },
    SetShowSubpanel {
        visible: bool,
    },
    SetShowSidebar {
        visible: bool,
    },
    SetLayoutGrid {
        rows: usize,
        cols: usize,
    },
    SelectWindow {
        index: usize,
    },
    SetLinked {
        linked: bool,
    },
    SetBlendMode {
        mode: String,
    },
    SetClipManual {
        min: f32,
        max: f32,
    },
    SetShowWiggle {
        enabled: bool,
    },
    SetAgc {
        enabled: bool,
        #[serde(default)]
        window_ms: Option<f32>,
    },
    SetWindowTitle {
        title: String,
        #[serde(default)]
        comment: Option<String>,
    },
    SaveScreenshot {
        path: String,
    },
}

#[derive(Clone, Debug)]
pub struct AutomationStateView {
    pub has_pending_jobs: bool,
    pub volume_names: Vec<String>,
    pub remote_connected: bool,
    pub waiting_screenshot: bool,
}

#[derive(Clone, Debug)]
pub enum AutomationAction {
    OpenLocalFolder(String),
    SwitchWorkspace(usize),
    SetMode(String),
    AddWindow(String),
    SetSliceAxis(String),
    SetSliceIndex(usize),
    SetColormap(String),
    OpenRemotePalette,
    CloseRemotePalette,
    ConnectSftp {
        host: String,
        remote_path: String,
        ssh_config_path: Option<String>,
    },
    ConnectCloud {
        uri: String,
        endpoint: Option<String>,
        region: Option<String>,
        access_key: Option<String>,
        secret_key: Option<String>,
        anonymous: Option<bool>,
        allow_http: Option<bool>,
        virtual_hosted: Option<bool>,
    },
    CloseRemote,
    Create4dSeries(String),
    Set4dFrame(usize),
    Set3dCutaway(bool),
    Set3dCamera {
        yaw_deg: f32,
        pitch_deg: f32,
        zoom: f32,
    },
    Set3dSlices {
        inline: usize,
        xline: usize,
        time: usize,
    },
    SetShowSubpanel(bool),
    SetShowSidebar(bool),
    SetLayoutGrid {
        rows: usize,
        cols: usize,
    },
    SelectWindow(usize),
    SetLinked(bool),
    SetBlendMode(String),
    SetClipManual {
        min: f32,
        max: f32,
    },
    SetShowWiggle(bool),
    SetAgc {
        enabled: bool,
        window_ms: Option<f32>,
    },
    SetWindowTitle {
        title: String,
        comment: Option<String>,
    },
    SaveScreenshot(String),
    RequestExit(i32),
}

pub struct AutomationRunner {
    script: AutomationScript,
    step_idx: usize,
    script_start: Instant,
    step_start: Instant,
    frames_in_step: usize,
    step_dispatched: bool,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

impl AutomationRunner {
    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let script: AutomationScript =
            serde_json::from_str(raw).map_err(|e| format!("Invalid automation JSON: {e}"))?;
        let now = Instant::now();
        Ok(Self {
            script,
            step_idx: 0,
            script_start: now,
            step_start: now,
            frames_in_step: 0,
            step_dispatched: false,
            exit_code: None,
            error: None,
        })
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read test script {}: {e}", path.display()))?;
        Self::from_json_str(&raw)
    }

    pub fn is_finished(&self) -> bool {
        self.exit_code.is_some()
    }

    fn advance(&mut self) {
        self.step_idx += 1;
        self.step_start = Instant::now();
        self.frames_in_step = 0;
        self.step_dispatched = false;
    }

    fn fail(&mut self, msg: String) -> Vec<AutomationAction> {
        eprintln!("[automation] FAILED at step {}: {msg}", self.step_idx);
        self.error = Some(msg);
        self.exit_code = Some(1);
        vec![AutomationAction::RequestExit(1)]
    }

    pub fn tick(&mut self, state: &AutomationStateView) -> Vec<AutomationAction> {
        if self.exit_code.is_some() {
            return Vec::new();
        }
        let max_total = Duration::from_secs(self.script.timeout_secs.unwrap_or(60));
        if self.script_start.elapsed() > max_total {
            return self.fail(format!(
                "Global script timeout exceeded ({}s)",
                max_total.as_secs()
            ));
        }

        let Some(step) = self.script.steps.get(self.step_idx).cloned() else {
            self.exit_code = Some(0);
            return vec![AutomationAction::RequestExit(0)];
        };

        self.frames_in_step += 1;
        let mut actions = Vec::new();

        match step {
            AutomationStep::OpenLocalFolder { path } => {
                actions.push(AutomationAction::OpenLocalFolder(path));
                self.advance();
            }
            AutomationStep::WaitIdle { timeout_ms } => {
                let limit = Duration::from_millis(timeout_ms.unwrap_or(15_000));
                if !state.has_pending_jobs && self.frames_in_step >= 2 {
                    self.advance();
                } else if self.step_start.elapsed() > limit {
                    return self.fail(format!("WaitIdle timed out after {} ms", limit.as_millis()));
                }
            }
            AutomationStep::WaitFrames { count } => {
                if self.frames_in_step >= count.max(1) {
                    self.advance();
                }
            }
            AutomationStep::AssertVolumeCount { min, max } => {
                let cnt = state.volume_names.len();
                if cnt < min {
                    return self.fail(format!(
                        "AssertVolumeCount expected >= {min}, got {cnt} ({:?})",
                        state.volume_names
                    ));
                }
                if let Some(m) = max {
                    if cnt > m {
                        return self.fail(format!(
                            "AssertVolumeCount expected <= {m}, got {cnt} ({:?})",
                            state.volume_names
                        ));
                    }
                }
                self.advance();
            }
            AutomationStep::AssertVolumeExists { name } => {
                if !state.volume_names.iter().any(|n| n == &name) {
                    return self.fail(format!(
                        "AssertVolumeExists missing '{name}' in {:?}",
                        state.volume_names
                    ));
                }
                self.advance();
            }
            AutomationStep::SwitchWorkspace { index } => {
                actions.push(AutomationAction::SwitchWorkspace(index));
                self.advance();
            }
            AutomationStep::SetMode { mode } => {
                actions.push(AutomationAction::SetMode(mode));
                self.advance();
            }
            AutomationStep::AddWindow { view } => {
                actions.push(AutomationAction::AddWindow(view));
                self.advance();
            }
            AutomationStep::SetSliceAxis { axis } => {
                actions.push(AutomationAction::SetSliceAxis(axis));
                self.advance();
            }
            AutomationStep::SetSliceIndex { index } => {
                actions.push(AutomationAction::SetSliceIndex(index));
                self.advance();
            }
            AutomationStep::SetColormap { name } => {
                actions.push(AutomationAction::SetColormap(name));
                self.advance();
            }
            AutomationStep::OpenRemotePalette => {
                actions.push(AutomationAction::OpenRemotePalette);
                self.advance();
            }
            AutomationStep::CloseRemotePalette => {
                actions.push(AutomationAction::CloseRemotePalette);
                self.advance();
            }
            AutomationStep::ConnectSftp {
                host,
                remote_path,
                ssh_config_path,
            } => {
                actions.push(AutomationAction::ConnectSftp {
                    host,
                    remote_path,
                    ssh_config_path,
                });
                self.advance();
            }
            AutomationStep::ConnectCloud {
                uri,
                endpoint,
                region,
                access_key,
                secret_key,
                anonymous,
                allow_http,
                virtual_hosted,
            } => {
                actions.push(AutomationAction::ConnectCloud {
                    uri,
                    endpoint,
                    region,
                    access_key,
                    secret_key,
                    anonymous,
                    allow_http,
                    virtual_hosted,
                });
                self.advance();
            }
            AutomationStep::AssertRemoteConnected { expected } => {
                if state.remote_connected != expected {
                    return self.fail(format!(
                        "AssertRemoteConnected expected {expected}, got {}",
                        state.remote_connected
                    ));
                }
                self.advance();
            }
            AutomationStep::CloseRemote => {
                actions.push(AutomationAction::CloseRemote);
                self.advance();
            }
            AutomationStep::Create4dSeries { name } => {
                actions.push(AutomationAction::Create4dSeries(name));
                self.advance();
            }
            AutomationStep::Set4dFrame { index } => {
                actions.push(AutomationAction::Set4dFrame(index));
                self.advance();
            }
            AutomationStep::Set3dCutaway { enabled } => {
                actions.push(AutomationAction::Set3dCutaway(enabled));
                self.advance();
            }
            AutomationStep::Set3dCamera {
                yaw_deg,
                pitch_deg,
                zoom,
            } => {
                actions.push(AutomationAction::Set3dCamera {
                    yaw_deg,
                    pitch_deg,
                    zoom,
                });
                self.advance();
            }
            AutomationStep::Set3dSlices {
                inline,
                xline,
                time,
            } => {
                actions.push(AutomationAction::Set3dSlices {
                    inline,
                    xline,
                    time,
                });
                self.advance();
            }
            AutomationStep::SetShowSubpanel { visible } => {
                actions.push(AutomationAction::SetShowSubpanel(visible));
                self.advance();
            }
            AutomationStep::SetShowSidebar { visible } => {
                actions.push(AutomationAction::SetShowSidebar(visible));
                self.advance();
            }
            AutomationStep::SetLayoutGrid { rows, cols } => {
                actions.push(AutomationAction::SetLayoutGrid { rows, cols });
                self.advance();
            }
            AutomationStep::SelectWindow { index } => {
                actions.push(AutomationAction::SelectWindow(index));
                self.advance();
            }
            AutomationStep::SetLinked { linked } => {
                actions.push(AutomationAction::SetLinked(linked));
                self.advance();
            }
            AutomationStep::SetBlendMode { mode } => {
                actions.push(AutomationAction::SetBlendMode(mode));
                self.advance();
            }
            AutomationStep::SetClipManual { min, max } => {
                actions.push(AutomationAction::SetClipManual { min, max });
                self.advance();
            }
            AutomationStep::SetShowWiggle { enabled } => {
                actions.push(AutomationAction::SetShowWiggle(enabled));
                self.advance();
            }
            AutomationStep::SetAgc { enabled, window_ms } => {
                actions.push(AutomationAction::SetAgc { enabled, window_ms });
                self.advance();
            }
            AutomationStep::SetWindowTitle { title, comment } => {
                actions.push(AutomationAction::SetWindowTitle { title, comment });
                self.advance();
            }
            AutomationStep::SaveScreenshot { path } => {
                if !self.step_dispatched {
                    self.step_dispatched = true;
                    actions.push(AutomationAction::SaveScreenshot(path));
                } else if !state.waiting_screenshot {
                    self.advance();
                } else if self.step_start.elapsed() > Duration::from_secs(10) {
                    return self.fail("SaveScreenshot timed out waiting for framebuffer".to_string());
                }
            }
        }

        if self.step_idx >= self.script.steps.len() && self.exit_code.is_none() {
            self.exit_code = Some(0);
            actions.push(AutomationAction::RequestExit(0));
        }

        actions
    }
}
