use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cube3d::Cube3DState;
use crate::segy::SliceAxis;

const CONFIG_VERSION: &str = "VISCOPUPPY_CONFIG_V1";

#[derive(Clone, Debug)]
pub struct SavedWindowObject {
    pub file_name: String,
    pub visible: bool,
    pub gain: f32,
    pub custom_clip: bool,
    pub clip_min: f32,
    pub clip_max: f32,
}

#[derive(Clone, Debug)]
pub struct SavedWindow {
    pub render_3d: bool,
    pub show_subpanel: bool,
    pub subpanel_w: f32,
    pub linked: bool,
    pub slice_axis: SliceAxis,
    pub inline_idx: usize,
    pub xline_idx: usize,
    pub time_idx: usize,
    pub slice_step: usize,
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub state_3d: Cube3DState,
    pub items: Vec<SavedWindowObject>,
}

#[derive(Clone, Debug)]
pub struct SavedWorkspace {
    pub rows: usize,
    pub cols: usize,
    pub windows: Vec<SavedWindow>,
}

#[derive(Clone, Debug)]
pub struct FolderConfig {
    pub active_workspace: usize,
    pub workspaces: Vec<SavedWorkspace>,
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub theme_dark: bool,
    pub show_sidebar: bool,
    pub folders: HashMap<String, FolderConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme_dark: false,
            show_sidebar: true,
            folders: HashMap::new(),
        }
    }
}

pub fn native_config_path() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("ViscopuppyViewer")
                .join("config_v1.txt")
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|h| PathBuf::from(h).join("ViscopuppyViewer").join("config_v1.txt"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            Some(PathBuf::from(xdg).join("ViscopuppyViewer").join("config_v1.txt"))
        } else {
            std::env::var_os("HOME").map(|h| {
                PathBuf::from(h)
                    .join(".config")
                    .join("ViscopuppyViewer")
                    .join("config_v1.txt")
            })
        }
    }
}

fn escape_field(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('|', "\\p")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('p') => out.push('|'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn axis_to_u8(a: SliceAxis) -> u8 {
    match a {
        SliceAxis::Inline => 0,
        SliceAxis::Crossline => 1,
        SliceAxis::TimeSlice => 2,
        SliceAxis::ArbitraryCut => 3,
    }
}

fn u8_to_axis(v: u8) -> SliceAxis {
    match v {
        1 => SliceAxis::Crossline,
        2 => SliceAxis::TimeSlice,
        3 => SliceAxis::ArbitraryCut,
        _ => SliceAxis::Inline,
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let Some(path) = native_config_path() else {
            return Self::default();
        };
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };
        Self::parse(&text).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = native_config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, self.serialize());
    }

    pub fn folder_key(folder: &Path) -> String {
        fs::canonicalize(folder)
            .unwrap_or_else(|_| folder.to_path_buf())
            .to_string_lossy()
            .into_owned()
    }

    fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str(CONFIG_VERSION);
        out.push('\n');
        out.push_str(&format!("THEME|{}\n", if self.theme_dark { 1 } else { 0 }));
        out.push_str(&format!("SIDEBAR|{}\n", if self.show_sidebar { 1 } else { 0 }));
        for (fkey, fcfg) in &self.folders {
            out.push_str(&format!("FOLDER|{}|{}\n", escape_field(fkey), fcfg.active_workspace));
            for (wi, ws) in fcfg.workspaces.iter().enumerate() {
                out.push_str(&format!("WS|{}|{}|{}\n", wi, ws.rows, ws.cols));
                for (wini, win) in ws.windows.iter().enumerate() {
                    out.push_str(&format!(
                        "WIN|{}|{}|{}|{:.2}|{}|{}|{}|{}|{}|{}|{:.3}|{:.3}|{:.4}|{:.4}|{:.4}|{}|{}|{:.3}|{:.3}|{:.3}\n",
                        wini,
                        if win.render_3d { 1 } else { 0 },
                        if win.show_subpanel { 1 } else { 0 },
                        win.subpanel_w,
                        if win.linked { 1 } else { 0 },
                        axis_to_u8(win.slice_axis),
                        win.inline_idx,
                        win.xline_idx,
                        win.time_idx,
                        win.slice_step,
                        win.zoom_x,
                        win.zoom_y,
                        win.state_3d.yaw,
                        win.state_3d.pitch,
                        win.state_3d.zoom,
                        if win.state_3d.show_cube { 1 } else { 0 },
                        if win.state_3d.show_cut { 1 } else { 0 },
                        win.state_3d.cut_azimuth_deg,
                        win.state_3d.cut_dip_deg,
                        win.state_3d.cut_offset,
                    ));
                    for item in &win.items {
                        out.push_str(&format!(
                            "OBJ|{}|{}|{:.4}|{}|{:.4}|{:.4}\n",
                            escape_field(&item.file_name),
                            if item.visible { 1 } else { 0 },
                            item.gain,
                            if item.custom_clip { 1 } else { 0 },
                            item.clip_min,
                            item.clip_max,
                        ));
                    }
                }
            }
        }
        out
    }

    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()?.trim() != CONFIG_VERSION {
            return None;
        }
        let mut cfg = Self::default();
        let mut cur_folder: Option<String> = None;
        let mut cur_ws: Option<usize> = None;
        let mut cur_win: Option<usize> = None;

        for line in lines {
            let parts: Vec<&str> = line.split('|').collect();
            match parts.first().copied() {
                Some("THEME") if parts.len() >= 2 => {
                    cfg.theme_dark = parts[1] == "1";
                }
                Some("SIDEBAR") if parts.len() >= 2 => {
                    cfg.show_sidebar = parts[1] == "1";
                }
                Some("FOLDER") if parts.len() >= 3 => {
                    let fkey = unescape_field(parts[1]);
                    let active_ws = parts[2].parse::<usize>().ok()?.min(9);
                    cfg.folders.insert(
                        fkey.clone(),
                        FolderConfig {
                            active_workspace: active_ws,
                            workspaces: Vec::new(),
                        },
                    );
                    cur_folder = Some(fkey);
                    cur_ws = None;
                    cur_win = None;
                }
                Some("WS") if parts.len() >= 4 => {
                    let fk = cur_folder.as_ref()?;
                    let fcfg = cfg.folders.get_mut(fk)?;
                    let rows = parts[2].parse::<usize>().ok()?.clamp(1, 20);
                    let cols = parts[3].parse::<usize>().ok()?.clamp(1, 20);
                    fcfg.workspaces.push(SavedWorkspace {
                        rows,
                        cols,
                        windows: Vec::new(),
                    });
                    cur_ws = Some(fcfg.workspaces.len() - 1);
                    cur_win = None;
                }
                Some("WIN") if parts.len() >= 21 => {
                    let fk = cur_folder.as_ref()?;
                    let ws_idx = cur_ws?;
                    let ws = cfg.folders.get_mut(fk)?.workspaces.get_mut(ws_idx)?;
                    let mut st3 = Cube3DState::default();
                    st3.yaw = parts[13].parse::<f32>().ok()?;
                    st3.pitch = parts[14].parse::<f32>().ok()?;
                    st3.zoom = parts[15].parse::<f32>().ok()?;
                    st3.show_cube = parts[16] == "1";
                    st3.show_cut = parts[17] == "1";
                    st3.cut_azimuth_deg = parts[18].parse::<f32>().ok()?;
                    st3.cut_dip_deg = parts[19].parse::<f32>().ok()?;
                    st3.cut_offset = parts[20].parse::<f32>().ok()?;
                    ws.windows.push(SavedWindow {
                        render_3d: parts[2] == "1",
                        show_subpanel: parts[3] == "1",
                        subpanel_w: parts[4].parse::<f32>().ok()?.clamp(90.0, 600.0),
                        linked: parts[5] == "1",
                        slice_axis: u8_to_axis(parts[6].parse::<u8>().ok()?),
                        inline_idx: parts[7].parse::<usize>().ok()?,
                        xline_idx: parts[8].parse::<usize>().ok()?,
                        time_idx: parts[9].parse::<usize>().ok()?,
                        slice_step: parts[10].parse::<usize>().ok()?.clamp(1, 50),
                        zoom_x: parts[11].parse::<f32>().ok()?.clamp(0.1, 20.0),
                        zoom_y: parts[12].parse::<f32>().ok()?.clamp(0.1, 20.0),
                        state_3d: st3,
                        items: Vec::new(),
                    });
                    cur_win = Some(ws.windows.len() - 1);
                }
                Some("OBJ") if parts.len() >= 7 => {
                    let fk = cur_folder.as_ref()?;
                    let ws_idx = cur_ws?;
                    let win_idx = cur_win?;
                    let win = cfg
                        .folders
                        .get_mut(fk)?
                        .workspaces
                        .get_mut(ws_idx)?
                        .windows
                        .get_mut(win_idx)?;
                    win.items.push(SavedWindowObject {
                        file_name: unescape_field(parts[1]),
                        visible: parts[2] == "1",
                        gain: parts[3].parse::<f32>().ok()?,
                        custom_clip: parts[4] == "1",
                        clip_min: parts[5].parse::<f32>().ok()?,
                        clip_max: parts[6].parse::<f32>().ok()?,
                    });
                }
                _ => {}
            }
        }
        Some(cfg)
    }
}
