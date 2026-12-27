use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cube3d::Cube3DState;
use crate::derived::DiffMetric;
use crate::dsp::{BlendMode, ClipMode, Colormap};
use crate::i18n::Language;
use crate::segy::{ByteLoc, EndianChoice, HeaderInt, SegyHeaderMapping, SegyReadSettings, SliceAxis};

const CONFIG_VERSION: &str = "VISCOPUPPY_CONFIG_V2";

#[derive(Clone, Debug)]
pub struct SavedWindowObject {
    pub file_name: String,
    pub series_name: Option<String>,
    pub visible: bool,
    pub gain: f32,
    pub custom_clip: bool,
    pub clip_mode: ClipMode,
    pub clip_percentile: f32,
    pub clip_min: f32,
    pub clip_max: f32,
    pub agc_enabled: bool,
    pub agc_win_ms: f32,
    pub cmap: Colormap,
    pub show_color: bool,
    pub show_wiggle: bool,
    pub reversed_polarity: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedSeries4D {
    pub name: String,
    pub frame_names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedDerivedVolume {
    pub name: String,
    pub metric: DiffMetric,
    pub file_a: String,
    pub file_b: String,
}

#[derive(Clone, Debug)]
pub struct SavedWindow {
    pub title: Option<String>,
    pub comment: Option<String>,
    pub clip_group: Option<u32>,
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
    pub true_aspect_ratio: bool,
    pub show_colorbar: bool,
    pub cmap: Colormap,
    pub show_wiggle: bool,
    pub show_color: bool,
    pub show_timelines: bool,
    pub show_header_plot: bool,
    pub reversed_polarity: bool,
    pub blend_mode: BlendMode,
    pub blend_alpha: f32,
    pub blend_swipe_pos: f32,
    pub blend_swipe_vertical: bool,
    pub blend_checker_cells: usize,
    pub blend_interleave_traces: usize,
    pub blend_invert: bool,
    pub state_3d: Cube3DState,
    pub items: Vec<SavedWindowObject>,
}

#[derive(Clone, Debug)]
pub struct SavedWorkspace {
    pub name: Option<String>,
    pub rows: usize,
    pub cols: usize,
    pub col_weights: Vec<f32>,
    pub row_weights: Vec<f32>,
    pub windows: Vec<SavedWindow>,
}

#[derive(Clone, Debug)]
pub struct FolderConfig {
    pub active_workspace: usize,
    pub series_4d: Vec<SavedSeries4D>,
    pub derived_volumes: Vec<SavedDerivedVolume>,
    pub workspaces: Vec<SavedWorkspace>,
    pub segy_settings_by_file: HashMap<String, SegyReadSettings>,
    pub segy_settings_folder_default: Option<SegyReadSettings>,
}

impl FolderConfig {
    /// Resolve effective SEG-Y read settings with priority: file -> folder -> auto default.
    pub fn effective_segy_settings(&self, file_name: &str) -> SegyReadSettings {
        if let Some(&s) = self.segy_settings_by_file.get(file_name) {
            return s;
        }
        if let Some(s) = self.segy_settings_folder_default {
            return s;
        }
        SegyReadSettings::default()
    }
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub language: Language,
    pub show_sidebar: bool,
    pub sidebar_width: f32,
    pub last_folder: Option<String>,
    pub folders: HashMap<String, FolderConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: Language::En,
            show_sidebar: true,
            sidebar_width: 220.0,
            last_folder: None,
            folders: HashMap::new(),
        }
    }
}

fn config_path_for_app(app_dir: &str) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join(app_dir)
                .join("config_v2.txt")
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|h| PathBuf::from(h).join(app_dir).join("config_v2.txt"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            Some(PathBuf::from(xdg).join(app_dir).join("config_v2.txt"))
        } else {
            std::env::var_os("HOME").map(|h| {
                PathBuf::from(h)
                    .join(".config")
                    .join(app_dir)
                    .join("config_v2.txt")
            })
        }
    }
}

pub fn native_config_path() -> Option<PathBuf> {
    config_path_for_app("SimpleSeismicViewer")
}

pub fn legacy_native_config_path() -> Option<PathBuf> {
    config_path_for_app("ViscopuppyViewer")
}

/// One-time non-destructive migration of a config/profile file from legacy location.
pub(crate) fn migrate_file_if_needed(legacy: &Path, target: &Path) {
    if target.exists() || !legacy.exists() {
        return;
    }
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::copy(legacy, target);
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

fn cmap_to_u8(c: Colormap) -> u8 {
    match c {
        Colormap::RedWhiteBlue => 0,
        Colormap::BlueWhiteRed => 1,
        Colormap::Grayscale => 2,
        Colormap::SeismicClassic => 3,
        Colormap::Turbo => 4,
        Colormap::Jet => 5,
        Colormap::Viridis => 6,
        Colormap::Inferno => 7,
        Colormap::Plasma => 8,
    }
}

fn u8_to_cmap(v: u8) -> Colormap {
    match v {
        1 => Colormap::BlueWhiteRed,
        2 => Colormap::Grayscale,
        3 => Colormap::SeismicClassic,
        4 => Colormap::Turbo,
        5 => Colormap::Jet,
        6 => Colormap::Viridis,
        7 => Colormap::Inferno,
        8 => Colormap::Plasma,
        _ => Colormap::RedWhiteBlue,
    }
}

fn clip_mode_to_u8(m: ClipMode) -> u8 {
    match m {
        ClipMode::SymmetricPercentile => 0,
        ClipMode::AsymmetricPercentile => 1,
        ClipMode::Manual => 2,
    }
}

fn u8_to_clip_mode(v: u8) -> ClipMode {
    match v {
        1 => ClipMode::AsymmetricPercentile,
        2 => ClipMode::Manual,
        _ => ClipMode::SymmetricPercentile,
    }
}

fn blend_mode_to_u8(m: BlendMode) -> u8 {
    match m {
        BlendMode::Alpha => 0,
        BlendMode::WiggleOverColor => 1,
        BlendMode::SwipeCurtain => 2,
        BlendMode::Checkerboard => 3,
        BlendMode::Interleaved => 4,
    }
}

fn u8_to_blend_mode(v: u8) -> BlendMode {
    match v {
        1 => BlendMode::WiggleOverColor,
        2 => BlendMode::SwipeCurtain,
        3 => BlendMode::Checkerboard,
        4 => BlendMode::Interleaved,
        _ => BlendMode::Alpha,
    }
}

fn endian_choice_to_u8(e: EndianChoice) -> u8 {
    match e {
        EndianChoice::Auto => 0,
        EndianChoice::Big => 1,
        EndianChoice::Little => 2,
    }
}

fn u8_to_endian_choice(v: u8, line_no: usize) -> Result<EndianChoice, String> {
    match v {
        0 => Ok(EndianChoice::Auto),
        1 => Ok(EndianChoice::Big),
        2 => Ok(EndianChoice::Little),
        _ => Err(format!("Line {line_no}: invalid endian choice {v}")),
    }
}

fn header_int_to_u8(k: HeaderInt) -> u8 {
    match k {
        HeaderInt::I32 => 0,
        HeaderInt::I16 => 1,
    }
}

fn u8_to_header_int(v: u8, line_no: usize) -> Result<HeaderInt, String> {
    match v {
        0 => Ok(HeaderInt::I32),
        1 => Ok(HeaderInt::I16),
        _ => Err(format!("Line {line_no}: invalid header int kind {v}")),
    }
}

fn format_segy_settings_fields(s: &SegyReadSettings) -> String {
    let m = &s.mapping;
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        endian_choice_to_u8(s.endian),
        m.inline.byte_1based,
        header_int_to_u8(m.inline.kind),
        m.crossline.byte_1based,
        header_int_to_u8(m.crossline.kind),
        m.cdp_x.byte_1based,
        header_int_to_u8(m.cdp_x.kind),
        m.cdp_y.byte_1based,
        header_int_to_u8(m.cdp_y.kind),
        m.coord_scalar.byte_1based,
        header_int_to_u8(m.coord_scalar.kind),
    )
}

fn parse_segy_settings_fields(parts: &[&str], line_no: usize) -> Result<SegyReadSettings, String> {
    if parts.len() != 11 {
        return Err(format!("Line {line_no}: expected 11 SEG-Y setting fields"));
    }
    let parse_u8 = |idx: usize| -> Result<u8, String> {
        parts[idx]
            .parse::<u8>()
            .map_err(|_| format!("Line {line_no}: invalid u8 '{}'", parts[idx]))
    };
    let parse_u16 = |idx: usize| -> Result<u16, String> {
        parts[idx]
            .parse::<u16>()
            .map_err(|_| format!("Line {line_no}: invalid u16 '{}'", parts[idx]))
    };
    let endian = u8_to_endian_choice(parse_u8(0)?, line_no)?;
    let mapping = SegyHeaderMapping {
        inline: ByteLoc {
            byte_1based: parse_u16(1)?,
            kind: u8_to_header_int(parse_u8(2)?, line_no)?,
        },
        crossline: ByteLoc {
            byte_1based: parse_u16(3)?,
            kind: u8_to_header_int(parse_u8(4)?, line_no)?,
        },
        cdp_x: ByteLoc {
            byte_1based: parse_u16(5)?,
            kind: u8_to_header_int(parse_u8(6)?, line_no)?,
        },
        cdp_y: ByteLoc {
            byte_1based: parse_u16(7)?,
            kind: u8_to_header_int(parse_u8(8)?, line_no)?,
        },
        coord_scalar: ByteLoc {
            byte_1based: parse_u16(9)?,
            kind: u8_to_header_int(parse_u8(10)?, line_no)?,
        },
    };
    let settings = SegyReadSettings { mapping, endian };
    settings
        .validate()
        .map_err(|e| format!("Line {line_no}: {e}"))?;
    Ok(settings)
}

fn join_floats(vals: &[f32]) -> String {
    vals.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(",")
}

fn parse_bool_strict(s: &str, line_no: usize, field: &str) -> Result<bool, String> {
    match s {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(format!("Line {line_no}: invalid boolean '{s}' for {field}")),
    }
}

fn parse_f32_finite(s: &str, line_no: usize, field: &str) -> Result<f32, String> {
    let v = s
        .parse::<f32>()
        .map_err(|_| format!("Line {line_no}: invalid float '{s}' for {field}"))?;
    if !v.is_finite() {
        return Err(format!("Line {line_no}: non-finite float '{s}' for {field}"));
    }
    Ok(v)
}

fn parse_floats_strict(s: &str, count: usize, line_no: usize, field: &str) -> Result<Vec<f32>, String> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != count {
        return Err(format!(
            "Line {line_no}: expected {count} values for {field}, found {}",
            parts.len()
        ));
    }
    let mut out = Vec::with_capacity(count);
    for p in parts {
        let v = parse_f32_finite(p, line_no, field)?;
        if v <= 0.0 {
            return Err(format!("Line {line_no}: {field} weight must be positive (got {v})"));
        }
        out.push(v.max(0.05));
    }
    Ok(out)
}

impl AppConfig {
    pub fn load_checked_from_path(path: &Path) -> Result<Self, String> {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse_strict(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("Cannot read config {}: {e}", path.display())),
        }
    }

    pub fn load_checked() -> Result<Self, String> {
        let Some(path) = native_config_path() else {
            return Ok(Self::default());
        };
        if let Some(legacy) = legacy_native_config_path() {
            migrate_file_if_needed(&legacy, &path);
        }
        Self::load_checked_from_path(&path)
    }

    #[allow(dead_code)]
    pub fn load() -> Self {
        Self::load_checked().unwrap_or_default()
    }

    pub fn serialize_to_string(&self) -> String {
        self.serialize()
    }

    pub fn save_to_path(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.serialize());
    }

    pub fn save(&self) {
        let Some(path) = native_config_path() else {
            return;
        };
        self.save_to_path(&path);
    }

    pub fn folder_key(folder: &Path) -> String {
        fs::canonicalize(folder)
            .unwrap_or_else(|_| folder.to_path_buf())
            .to_string_lossy()
            .into_owned()
    }

    pub fn is_remote_folder_key(key: &str) -> bool {
        let lower = key.trim().to_ascii_lowercase();
        lower.starts_with("s3://")
            || lower.starts_with("s3a://")
            || lower.starts_with("gs://")
            || lower.starts_with("gcs://")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("sftp://")
    }

    pub fn folder_key_from_uri(uri: &str) -> String {
        let trimmed = uri.trim();
        if trimmed.is_empty() {
            return String::new();
        }
        if Self::is_remote_folder_key(trimmed) {
            if trimmed.ends_with('/') {
                trimmed.to_string()
            } else {
                format!("{trimmed}/")
            }
        } else {
            trimmed.to_string()
        }
    }

    pub fn validate_folder_config(fcfg: &FolderConfig) -> Result<(), String> {
        if fcfg.workspaces.is_empty() || fcfg.workspaces.len() > 15 {
            return Err(format!(
                "Invalid workspace count {} (expected 1..=15)",
                fcfg.workspaces.len()
            ));
        }
        if fcfg.active_workspace >= fcfg.workspaces.len() {
            return Err(format!(
                "Active workspace index {} out of range ({} workspaces)",
                fcfg.active_workspace,
                fcfg.workspaces.len()
            ));
        }
        for (wi, ws) in fcfg.workspaces.iter().enumerate() {
            if !(1..=20).contains(&ws.rows) || !(1..=20).contains(&ws.cols) {
                return Err(format!(
                    "Workspace {} has invalid grid {}x{}",
                    wi + 1,
                    ws.rows,
                    ws.cols
                ));
            }
            if ws.col_weights.len() != ws.cols || ws.col_weights.iter().any(|v| !v.is_finite() || *v <= 0.0) {
                return Err(format!("Workspace {} has corrupted column weights", wi + 1));
            }
            if ws.row_weights.len() != ws.rows || ws.row_weights.iter().any(|v| !v.is_finite() || *v <= 0.0) {
                return Err(format!("Workspace {} has corrupted row weights", wi + 1));
            }
            if ws.windows.is_empty() || ws.windows.len() > ws.rows * ws.cols {
                return Err(format!(
                    "Workspace {} has invalid window count {} for {}x{} grid",
                    wi + 1,
                    ws.windows.len(),
                    ws.rows,
                    ws.cols
                ));
            }
        }
        for s in &fcfg.series_4d {
            if s.name.trim().is_empty() {
                return Err("4D animation has an empty name".to_string());
            }
        }
        Ok(())
    }

    fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str(CONFIG_VERSION);
        out.push('\n');
        out.push_str(&format!("LANG|{}\n", self.language.code()));
        out.push_str(&format!("SIDEBAR|{}|{:.1}\n", if self.show_sidebar { 1 } else { 0 }, self.sidebar_width));
        if let Some(lf) = &self.last_folder {
            out.push_str(&format!("LAST_FOLDER|{}\n", escape_field(lf)));
        }
        let mut folder_keys: Vec<&String> = self.folders.keys().collect();
        folder_keys.sort();
        for fkey in folder_keys {
            let fcfg = &self.folders[fkey];
            out.push_str(&format!("FOLDER|{}|{}\n", escape_field(fkey), fcfg.active_workspace));
            if let Some(ref fdef) = fcfg.segy_settings_folder_default {
                if !fdef.is_default() {
                    out.push_str(&format!(
                        "SEGY_FOLDER_DEFAULT|{}\n",
                        format_segy_settings_fields(fdef)
                    ));
                }
            }
            let mut segy_files: Vec<&String> = fcfg.segy_settings_by_file.keys().collect();
            segy_files.sort();
            for fname in segy_files {
                let s = &fcfg.segy_settings_by_file[fname];
                out.push_str(&format!(
                    "SEGY_FILE|{}|{}\n",
                    escape_field(fname),
                    format_segy_settings_fields(s)
                ));
            }
            for s in &fcfg.series_4d {
                let mut row = format!("ANIM4D|{}|{}", escape_field(&s.name), s.frame_names.len());
                for fnm in &s.frame_names {
                    row.push('|');
                    row.push_str(&escape_field(fnm));
                }
                row.push('\n');
                out.push_str(&row);
            }
            for (wi, ws) in fcfg.workspaces.iter().enumerate() {
                out.push_str(&format!(
                    "WS|{}|{}|{}|{}|{}\n",
                    wi,
                    ws.rows,
                    ws.cols,
                    join_floats(&ws.col_weights),
                    join_floats(&ws.row_weights),
                ));
                for (wini, win) in ws.windows.iter().enumerate() {
                    out.push_str(&format!(
                        "WIN|{}|{}|{}|{:.2}|{}|{}|{}|{}|{}|{}|{:.3}|{:.3}|{}|{}|{}|{}|{}|{}|{:.4}|{:.4}|{:.4}|{}|{}|{}|{}|{}|{}|{:.3}|{:.3}|{:.3}|{}|{}|{}|{:.3}|{:.3}|{}|{}|{}|{}\n",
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
                        cmap_to_u8(win.cmap),
                        if win.show_wiggle { 1 } else { 0 },
                        if win.show_color { 1 } else { 0 },
                        if win.show_timelines { 1 } else { 0 },
                        if win.show_header_plot { 1 } else { 0 },
                        if win.reversed_polarity { 1 } else { 0 },
                        win.state_3d.yaw_deg,
                        win.state_3d.pitch_deg,
                        win.state_3d.zoom,
                        if win.state_3d.show_box { 1 } else { 0 },
                        if win.state_3d.show_cut { 1 } else { 0 },
                        if win.state_3d.show_inline { 1 } else { 0 },
                        if win.state_3d.show_xline { 1 } else { 0 },
                        if win.state_3d.show_time { 1 } else { 0 },
                        if win.state_3d.cutaway_mode { 1 } else { 0 },
                        win.state_3d.cut_az_deg,
                        win.state_3d.cut_dip_deg,
                        win.state_3d.cut_offset,
                        if win.true_aspect_ratio { 1 } else { 0 },
                        if win.show_colorbar { 1 } else { 0 },
                        blend_mode_to_u8(win.blend_mode),
                        win.blend_alpha,
                        win.blend_swipe_pos,
                        if win.blend_swipe_vertical { 1 } else { 0 },
                        win.blend_checker_cells,
                        win.blend_interleave_traces,
                        if win.blend_invert { 1 } else { 0 },
                    ));
                    for item in &win.items {
                        out.push_str(&format!(
                            "OBJ|{}|{}|{:.4}|{}|{:.4}|{:.4}|{}|{:.2}|{}|{}|{}|{}|{}|{:.2}|{}\n",
                            escape_field(&item.file_name),
                            if item.visible { 1 } else { 0 },
                            item.gain,
                            if item.clip_mode == ClipMode::Manual { 1 } else { 0 },
                            item.clip_min,
                            item.clip_max,
                            if item.agc_enabled { 1 } else { 0 },
                            item.agc_win_ms,
                            cmap_to_u8(item.cmap),
                            if item.show_color { 1 } else { 0 },
                            if item.show_wiggle { 1 } else { 0 },
                            if item.reversed_polarity { 1 } else { 0 },
                            clip_mode_to_u8(item.clip_mode),
                            item.clip_percentile,
                            escape_field(item.series_name.as_deref().unwrap_or("")),
                        ));
                    }
                }
            }
        }
        out
    }

    #[allow(dead_code)]
    fn parse(text: &str) -> Option<Self> {
        Self::parse_strict(text).ok()
    }

    pub fn parse_strict(text: &str) -> Result<Self, String> {
        let mut lines = text.lines().enumerate();
        let first = loop {
            match lines.next() {
                Some((_, l)) if l.trim().is_empty() => continue,
                Some((idx, l)) => break (idx + 1, l.trim()),
                None => return Err("Config file is empty".to_string()),
            }
        };
        if first.1 != CONFIG_VERSION {
            return Err(format!(
                "Line {}: unsupported config header '{}' (expected '{}')",
                first.0, first.1, CONFIG_VERSION
            ));
        }

        let mut cfg = Self::default();
        let mut cur_folder: Option<String> = None;
        let mut cur_ws: Option<usize> = None;
        let mut cur_win: Option<usize> = None;

        for (raw_idx, line) in lines {
            let line_no = raw_idx + 1;
            if line.trim().is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split('|').collect();
            let tag = parts.first().copied().unwrap_or("");
            match tag {
                "LANG" => {
                    if parts.len() != 2 {
                        return Err(format!("Line {line_no}: invalid LANG record"));
                    }
                    if let Some(lang) = Language::from_code(parts[1]) {
                        cfg.language = lang;
                    }
                }
                "THEME" => {
                    if parts.len() != 2 {
                        return Err(format!("Line {line_no}: invalid THEME record"));
                    }
                }
                "SIDEBAR" => {
                    if parts.len() != 3 {
                        return Err(format!("Line {line_no}: invalid SIDEBAR record"));
                    }
                    cfg.show_sidebar = parse_bool_strict(parts[1], line_no, "SIDEBAR.visible")?;
                    let sw = parse_f32_finite(parts[2], line_no, "SIDEBAR.width")?;
                    if sw <= 0.0 {
                        return Err(format!("Line {line_no}: SIDEBAR width must be positive"));
                    }
                    cfg.sidebar_width = sw.max(100.0);
                }
                "LAST_FOLDER" => {
                    if parts.len() != 2 {
                        return Err(format!("Line {line_no}: invalid LAST_FOLDER record"));
                    }
                    let f = unescape_field(parts[1]);
                    if !f.is_empty() {
                        cfg.last_folder = Some(f);
                    }
                }
                "FOLDER" => {
                    if parts.len() != 3 {
                        return Err(format!("Line {line_no}: invalid FOLDER record"));
                    }
                    let fkey = unescape_field(parts[1]);
                    if fkey.is_empty() {
                        return Err(format!("Line {line_no}: empty FOLDER path"));
                    }
                    let active_ws = parts[2]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid active_workspace '{}'", parts[2]))?;
                    if active_ws >= 15 {
                        return Err(format!("Line {line_no}: active_workspace {active_ws} out of range 0..14"));
                    }
                    cfg.folders.insert(
                        fkey.clone(),
                        FolderConfig {
                            active_workspace: active_ws,
                            series_4d: Vec::new(),
                            derived_volumes: Vec::new(),
                            workspaces: Vec::new(),
                            segy_settings_by_file: HashMap::new(),
                            segy_settings_folder_default: None,
                        },
                    );
                    cur_folder = Some(fkey);
                    cur_ws = None;
                    cur_win = None;
                }
                "SEGY_FOLDER_DEFAULT" => {
                    if parts.len() != 12 {
                        return Err(format!("Line {line_no}: invalid SEGY_FOLDER_DEFAULT record"));
                    }
                    let fk = cur_folder
                        .as_ref()
                        .ok_or_else(|| format!("Line {line_no}: SEGY_FOLDER_DEFAULT appears outside FOLDER"))?;
                    let fcfg = cfg
                        .folders
                        .get_mut(fk)
                        .ok_or_else(|| format!("Line {line_no}: missing parent FOLDER"))?;
                    let settings = parse_segy_settings_fields(&parts[1..], line_no)?;
                    fcfg.segy_settings_folder_default = Some(settings);
                }
                "SEGY_FILE" => {
                    if parts.len() != 13 {
                        return Err(format!("Line {line_no}: invalid SEGY_FILE record"));
                    }
                    let fk = cur_folder
                        .as_ref()
                        .ok_or_else(|| format!("Line {line_no}: SEGY_FILE appears outside FOLDER"))?;
                    let fcfg = cfg
                        .folders
                        .get_mut(fk)
                        .ok_or_else(|| format!("Line {line_no}: missing parent FOLDER"))?;
                    let fname = unescape_field(parts[1]);
                    if fname.is_empty() {
                        return Err(format!("Line {line_no}: SEGY_FILE has empty file name"));
                    }
                    let settings = parse_segy_settings_fields(&parts[2..], line_no)?;
                    fcfg.segy_settings_by_file.insert(fname, settings);
                }
                "ANIM4D" => {
                    if parts.len() < 3 {
                        return Err(format!("Line {line_no}: invalid ANIM4D record"));
                    }
                    let fk = cur_folder
                        .as_ref()
                        .ok_or_else(|| format!("Line {line_no}: ANIM4D appears outside FOLDER"))?;
                    let fcfg = cfg
                        .folders
                        .get_mut(fk)
                        .ok_or_else(|| format!("Line {line_no}: missing parent FOLDER"))?;
                    let name = unescape_field(parts[1]);
                    if name.trim().is_empty() {
                        return Err(format!("Line {line_no}: ANIM4D has empty name"));
                    }
                    let count = parts[2]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid ANIM4D count '{}'", parts[2]))?;
                    if parts.len() != 3 + count {
                        return Err(format!(
                            "Line {line_no}: ANIM4D count mismatch (expected {count} frames, got {})",
                            parts.len().saturating_sub(3)
                        ));
                    }
                    let frame_names = parts[3..].iter().map(|p| unescape_field(p)).collect();
                    fcfg.series_4d.push(SavedSeries4D { name, frame_names });
                }
                "WS" => {
                    if parts.len() != 6 {
                        return Err(format!("Line {line_no}: invalid WS record"));
                    }
                    let fk = cur_folder
                        .as_ref()
                        .ok_or_else(|| format!("Line {line_no}: WS appears outside FOLDER"))?;
                    let fcfg = cfg
                        .folders
                        .get_mut(fk)
                        .ok_or_else(|| format!("Line {line_no}: missing parent FOLDER"))?;
                    let _wi = parts[1]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid WS index"))?;
                    let rows = parts[2]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid WS rows '{}'", parts[2]))?;
                    let cols = parts[3]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid WS cols '{}'", parts[3]))?;
                    if !(1..=20).contains(&rows) || !(1..=20).contains(&cols) {
                        return Err(format!("Line {line_no}: WS grid {rows}x{cols} out of range 1..=20"));
                    }
                    let col_weights = parse_floats_strict(parts[4], cols, line_no, "WS.col_weights")?;
                    let row_weights = parse_floats_strict(parts[5], rows, line_no, "WS.row_weights")?;
                    if fcfg.workspaces.len() >= 15 {
                        return Err(format!("Line {line_no}: too many workspaces in folder"));
                    }
                    fcfg.workspaces.push(SavedWorkspace {
                        name: None,
                        rows,
                        cols,
                        col_weights,
                        row_weights,
                        windows: Vec::new(),
                    });
                    cur_ws = Some(fcfg.workspaces.len() - 1);
                    cur_win = None;
                }
                "WIN" => {
                    if parts.len() < 31 || parts.len() > 40 {
                        return Err(format!("Line {line_no}: invalid WIN field count {}", parts.len()));
                    }
                    let fk = cur_folder
                        .as_ref()
                        .ok_or_else(|| format!("Line {line_no}: WIN appears outside FOLDER"))?;
                    let ws_idx = cur_ws.ok_or_else(|| format!("Line {line_no}: WIN appears outside WS"))?;
                    let ws = cfg
                        .folders
                        .get_mut(fk)
                        .and_then(|f| f.workspaces.get_mut(ws_idx))
                        .ok_or_else(|| format!("Line {line_no}: missing parent WS"))?;
                    let _wini = parts[1]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid WIN index"))?;
                    let mut st3 = Cube3DState::default();
                    st3.yaw_deg = parse_f32_finite(parts[19], line_no, "WIN.yaw_deg")?;
                    st3.pitch_deg = parse_f32_finite(parts[20], line_no, "WIN.pitch_deg")?;
                    st3.zoom = parse_f32_finite(parts[21], line_no, "WIN.3d_zoom")?;
                    st3.show_box = parse_bool_strict(parts[22], line_no, "WIN.show_box")?;
                    st3.show_cut = parse_bool_strict(parts[23], line_no, "WIN.show_cut")?;
                    st3.show_inline = parse_bool_strict(parts[24], line_no, "WIN.show_inline")?;
                    st3.show_xline = parse_bool_strict(parts[25], line_no, "WIN.show_xline")?;
                    st3.show_time = parse_bool_strict(parts[26], line_no, "WIN.show_time")?;
                    st3.cutaway_mode = parse_bool_strict(parts[27], line_no, "WIN.cutaway_mode")?;
                    st3.cut_az_deg = parse_f32_finite(parts[28], line_no, "WIN.cut_az_deg")?;
                    st3.cut_dip_deg = parse_f32_finite(parts[29], line_no, "WIN.cut_dip_deg")?;
                    st3.cut_offset = parse_f32_finite(parts[30], line_no, "WIN.cut_offset")?;
                    let subpanel_w = parse_f32_finite(parts[4], line_no, "WIN.subpanel_w")?.max(80.0);
                    let slice_step = parts[10]
                        .parse::<usize>()
                        .map_err(|_| format!("Line {line_no}: invalid WIN slice_step"))?
                        .clamp(1, 50);
                    let zoom_x = parse_f32_finite(parts[11], line_no, "WIN.zoom_x")?.max(0.05);
                    let zoom_y = parse_f32_finite(parts[12], line_no, "WIN.zoom_y")?.max(0.05);
                    let blend_alpha = if let Some(p) = parts.get(34) {
                        parse_f32_finite(p, line_no, "WIN.blend_alpha")?.clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    let blend_swipe_pos = if let Some(p) = parts.get(35) {
                        parse_f32_finite(p, line_no, "WIN.blend_swipe_pos")?.clamp(0.02, 0.98)
                    } else {
                        0.5
                    };
                    ws.windows.push(SavedWindow {
                        title: None,
                        comment: None,
                        clip_group: None,
                        render_3d: parse_bool_strict(parts[2], line_no, "WIN.render_3d")?,
                        show_subpanel: parse_bool_strict(parts[3], line_no, "WIN.show_subpanel")?,
                        subpanel_w,
                        linked: parse_bool_strict(parts[5], line_no, "WIN.linked")?,
                        slice_axis: u8_to_axis(
                            parts[6]
                                .parse::<u8>()
                                .map_err(|_| format!("Line {line_no}: invalid WIN slice_axis"))?,
                        ),
                        inline_idx: parts[7]
                            .parse::<usize>()
                            .map_err(|_| format!("Line {line_no}: invalid WIN inline_idx"))?,
                        xline_idx: parts[8]
                            .parse::<usize>()
                            .map_err(|_| format!("Line {line_no}: invalid WIN xline_idx"))?,
                        time_idx: parts[9]
                            .parse::<usize>()
                            .map_err(|_| format!("Line {line_no}: invalid WIN time_idx"))?,
                        slice_step,
                        zoom_x,
                        zoom_y,
                        true_aspect_ratio: parts
                            .get(31)
                            .map(|&p| parse_bool_strict(p, line_no, "WIN.true_aspect_ratio"))
                            .transpose()?
                            .unwrap_or(false),
                        show_colorbar: parts
                            .get(32)
                            .map(|&p| parse_bool_strict(p, line_no, "WIN.show_colorbar"))
                            .transpose()?
                            .unwrap_or(true),
                        cmap: u8_to_cmap(
                            parts[13]
                                .parse::<u8>()
                                .map_err(|_| format!("Line {line_no}: invalid WIN cmap"))?,
                        ),
                        show_wiggle: parse_bool_strict(parts[14], line_no, "WIN.show_wiggle")?,
                        show_color: parse_bool_strict(parts[15], line_no, "WIN.show_color")?,
                        show_timelines: parse_bool_strict(parts[16], line_no, "WIN.show_timelines")?,
                        show_header_plot: parse_bool_strict(parts[17], line_no, "WIN.show_header_plot")?,
                        reversed_polarity: parse_bool_strict(parts[18], line_no, "WIN.reversed_polarity")?,
                        blend_mode: parts
                            .get(33)
                            .map(|p| {
                                p.parse::<u8>()
                                    .map(u8_to_blend_mode)
                                    .map_err(|_| format!("Line {line_no}: invalid WIN.blend_mode"))
                            })
                            .transpose()?
                            .unwrap_or(BlendMode::Alpha),
                        blend_alpha,
                        blend_swipe_pos,
                        blend_swipe_vertical: parts
                            .get(36)
                            .map(|&p| parse_bool_strict(p, line_no, "WIN.blend_swipe_vertical"))
                            .transpose()?
                            .unwrap_or(true),
                        blend_checker_cells: parts
                            .get(37)
                            .map(|p| {
                                p.parse::<usize>()
                                    .map(|v| v.clamp(2, 64))
                                    .map_err(|_| format!("Line {line_no}: invalid WIN.blend_checker_cells"))
                            })
                            .transpose()?
                            .unwrap_or(8),
                        blend_interleave_traces: parts
                            .get(38)
                            .map(|p| {
                                p.parse::<usize>()
                                    .map(|v| v.clamp(1, 500))
                                    .map_err(|_| format!("Line {line_no}: invalid WIN.blend_interleave_traces"))
                            })
                            .transpose()?
                            .unwrap_or(10),
                        blend_invert: parts
                            .get(39)
                            .map(|&p| parse_bool_strict(p, line_no, "WIN.blend_invert"))
                            .transpose()?
                            .unwrap_or(false),
                        state_3d: st3,
                        items: Vec::new(),
                    });
                    cur_win = Some(ws.windows.len() - 1);
                }
                "OBJ" => {
                    if !matches!(parts.len(), 9 | 13 | 15 | 16) {
                        return Err(format!("Line {line_no}: invalid OBJ field count {}", parts.len()));
                    }
                    let fk = cur_folder
                        .as_ref()
                        .ok_or_else(|| format!("Line {line_no}: OBJ appears outside FOLDER"))?;
                    let ws_idx = cur_ws.ok_or_else(|| format!("Line {line_no}: OBJ appears outside WS"))?;
                    let win_idx = cur_win.ok_or_else(|| format!("Line {line_no}: OBJ appears outside WIN"))?;
                    let win = cfg
                        .folders
                        .get_mut(fk)
                        .and_then(|f| f.workspaces.get_mut(ws_idx))
                        .and_then(|w| w.windows.get_mut(win_idx))
                        .ok_or_else(|| format!("Line {line_no}: missing parent WIN"))?;
                    let (cmap, show_color, show_wiggle, reversed_polarity) = if parts.len() >= 13 {
                        (
                            u8_to_cmap(
                                parts[9]
                                    .parse::<u8>()
                                    .map_err(|_| format!("Line {line_no}: invalid OBJ.cmap"))?,
                            ),
                            parse_bool_strict(parts[10], line_no, "OBJ.show_color")?,
                            parse_bool_strict(parts[11], line_no, "OBJ.show_wiggle")?,
                            parse_bool_strict(parts[12], line_no, "OBJ.reversed_polarity")?,
                        )
                    } else {
                        (
                            win.cmap,
                            win.show_color,
                            win.show_wiggle,
                            win.reversed_polarity,
                        )
                    };
                    let custom_clip_legacy = parse_bool_strict(parts[4], line_no, "OBJ.custom_clip")?;
                    let (clip_mode, clip_percentile) = if parts.len() >= 15 {
                        (
                            u8_to_clip_mode(
                                parts[13]
                                    .parse::<u8>()
                                    .map_err(|_| format!("Line {line_no}: invalid OBJ.clip_mode"))?,
                            ),
                            parse_f32_finite(parts[14], line_no, "OBJ.clip_percentile")?.clamp(50.0, 100.0),
                        )
                    } else {
                        (
                            if custom_clip_legacy {
                                ClipMode::Manual
                            } else {
                                ClipMode::SymmetricPercentile
                            },
                            99.0,
                        )
                    };
                    let series_name = parts
                        .get(15)
                        .map(|p| unescape_field(p))
                        .filter(|s| !s.is_empty());
                    win.items.push(SavedWindowObject {
                        file_name: unescape_field(parts[1]),
                        series_name,
                        visible: parse_bool_strict(parts[2], line_no, "OBJ.visible")?,
                        gain: parse_f32_finite(parts[3], line_no, "OBJ.gain")?,
                        custom_clip: custom_clip_legacy,
                        clip_mode,
                        clip_percentile,
                        clip_min: parse_f32_finite(parts[5], line_no, "OBJ.clip_min")?,
                        clip_max: parse_f32_finite(parts[6], line_no, "OBJ.clip_max")?,
                        agc_enabled: parse_bool_strict(parts[7], line_no, "OBJ.agc_enabled")?,
                        agc_win_ms: parse_f32_finite(parts[8], line_no, "OBJ.agc_win_ms")?.clamp(20.0, 1000.0),
                        cmap,
                        show_color,
                        show_wiggle,
                        reversed_polarity,
                    });
                }
                other => {
                    return Err(format!("Line {line_no}: unknown config record tag '{other}'"));
                }
            }
        }

        for (fkey, fcfg) in &cfg.folders {
            if let Err(e) = Self::validate_folder_config(fcfg) {
                return Err(format!("Folder '{fkey}': {e}"));
            }
        }
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_window(items: Vec<SavedWindowObject>) -> SavedWindow {
        SavedWindow {
            title: None,
            comment: None,
            clip_group: None,
            render_3d: false,
            show_subpanel: true,
            subpanel_w: 175.0,
            linked: false,
            slice_axis: SliceAxis::Inline,
            inline_idx: 2,
            xline_idx: 3,
            time_idx: 4,
            slice_step: 5,
            zoom_x: 1.5,
            zoom_y: 2.0,
            true_aspect_ratio: true,
            show_colorbar: true,
            cmap: Colormap::RedWhiteBlue,
            show_wiggle: false,
            show_color: true,
            show_timelines: false,
            show_header_plot: false,
            reversed_polarity: false,
            blend_mode: BlendMode::SwipeCurtain,
            blend_alpha: 0.35,
            blend_swipe_pos: 0.62,
            blend_swipe_vertical: false,
            blend_checker_cells: 12,
            blend_interleave_traces: 16,
            blend_invert: true,
            state_3d: Cube3DState::default(),
            items,
        }
    }

    #[test]
    fn round_trip_per_object_display_settings() {
        let obj1 = SavedWindowObject {
            file_name: "vp_model.sgy".to_string(),
            series_name: None,
            visible: true,
            gain: 1.0,
            custom_clip: false,
            clip_mode: ClipMode::AsymmetricPercentile,
            clip_percentile: 99.5,
            clip_min: 1500.0,
            clip_max: 4500.0,
            agc_enabled: false,
            agc_win_ms: 200.0,
            cmap: Colormap::Turbo,
            show_color: true,
            show_wiggle: false,
            reversed_polarity: true,
        };
        let obj2 = SavedWindowObject {
            file_name: "rtm_image.sgy".to_string(),
            series_name: None,
            visible: false,
            gain: 2.5,
            custom_clip: true,
            clip_mode: ClipMode::Manual,
            clip_percentile: 98.0,
            clip_min: -0.5,
            clip_max: 0.75,
            agc_enabled: true,
            agc_win_ms: 150.0,
            cmap: Colormap::Viridis,
            show_color: false,
            show_wiggle: true,
            reversed_polarity: false,
        };

        let mut cfg = AppConfig::default();
        cfg.folders.insert(
            "/tmp/test_proj".to_string(),
            FolderConfig {
                derived_volumes: Vec::new(),
                active_workspace: 0,
                series_4d: Vec::new(),
                segy_settings_by_file: HashMap::new(),
                segy_settings_folder_default: None,
                workspaces: vec![SavedWorkspace {
                    name: None,
                    rows: 1,
                    cols: 2,
                    col_weights: vec![1.0, 2.0],
                    row_weights: vec![1.0],
                    windows: vec![sample_window(vec![obj1, obj2])],
                }],
            },
        );

        let text = cfg.serialize();
        let parsed = AppConfig::parse(&text).expect("config should parse");
        let fcfg = parsed.folders.get("/tmp/test_proj").expect("folder missing");
        let items = &fcfg.workspaces[0].windows[0].items;
        assert_eq!(items.len(), 2);

        assert_eq!(items[0].file_name, "vp_model.sgy");
        assert_eq!(items[0].cmap, Colormap::Turbo);
        assert_eq!(items[0].clip_mode, ClipMode::AsymmetricPercentile);
        assert!((items[0].clip_percentile - 99.5).abs() < 0.05);
        assert!(items[0].show_color);
        assert!(!items[0].show_wiggle);
        assert!(items[0].reversed_polarity);

        assert_eq!(items[1].file_name, "rtm_image.sgy");
        assert_eq!(items[1].cmap, Colormap::Viridis);
        assert_eq!(items[1].clip_mode, ClipMode::Manual);
        assert!(!items[1].show_color);
        assert!(items[1].show_wiggle);
        assert!(!items[1].reversed_polarity);
        assert!(fcfg.workspaces[0].windows[0].show_colorbar);
        let pwin = &fcfg.workspaces[0].windows[0];
        assert_eq!(pwin.blend_mode, BlendMode::SwipeCurtain);
        assert!((pwin.blend_alpha - 0.35).abs() < 0.01);
        assert!((pwin.blend_swipe_pos - 0.62).abs() < 0.01);
        assert!(!pwin.blend_swipe_vertical);
        assert_eq!(pwin.blend_checker_cells, 12);
        assert_eq!(pwin.blend_interleave_traces, 16);
        assert!(pwin.blend_invert);
    }

    #[test]
    fn legacy_9_field_obj_inherits_parent_window_settings() {
        let legacy = "\
VISCOPUPPY_CONFIG_V2
THEME|0
SIDEBAR|1|220.0
FOLDER|/tmp/legacy|0
WS|0|1|1|1.0000|1.0000
WIN|0|0|1|145.00|0|0|0|0|0|5|1.000|1.000|1|1|0|0|0|1|-38.0000|26.0000|1.1500|1|0|1|1|1|0|35.000|0.000|0.000
OBJ|legacy_data.sgy|1|1.0000|0|-1.0000|1.0000|0|200.00
";
        let parsed = AppConfig::parse(legacy).expect("legacy config should parse");
        let fcfg = parsed.folders.get("/tmp/legacy").expect("folder missing");
        let pwin = &fcfg.workspaces[0].windows[0];
        assert_eq!(pwin.blend_mode, BlendMode::Alpha);
        assert!((pwin.blend_alpha - 0.5).abs() < 0.01);
        assert!((pwin.blend_swipe_pos - 0.5).abs() < 0.01);
        assert!(pwin.blend_swipe_vertical);
        assert_eq!(pwin.blend_checker_cells, 8);
        assert_eq!(pwin.blend_interleave_traces, 10);
        assert!(!pwin.blend_invert);
        let item = &pwin.items[0];
        assert_eq!(item.file_name, "legacy_data.sgy");
        assert_eq!(item.cmap, Colormap::BlueWhiteRed);
        assert!(item.show_wiggle);
        assert!(!item.show_color);
        assert!(item.reversed_polarity);
    }

    #[test]
    fn unbounded_weights_and_dimensions_survive_round_trip() {
        let mut cfg = AppConfig::default();
        cfg.sidebar_width = 1400.0;
        let mut win = sample_window(vec![]);
        win.subpanel_w = 950.0;
        win.zoom_x = 85.0;
        win.zoom_y = 140.0;
        cfg.folders.insert(
            "/tmp/huge".to_string(),
            FolderConfig {
                derived_volumes: Vec::new(),
                active_workspace: 0,
                series_4d: Vec::new(),
                segy_settings_by_file: HashMap::new(),
                segy_settings_folder_default: None,
                workspaces: vec![SavedWorkspace {
                    name: None,
                    rows: 1,
                    cols: 2,
                    col_weights: vec![25.5, 120.0],
                    row_weights: vec![42.75],
                    windows: vec![win],
                }],
            },
        );

        let text = cfg.serialize();
        let parsed = AppConfig::parse(&text).expect("unbounded config should parse");
        assert!((parsed.sidebar_width - 1400.0).abs() < 0.2);
        let ws = &parsed.folders.get("/tmp/huge").unwrap().workspaces[0];
        assert!((ws.col_weights[0] - 25.5).abs() < 0.01);
        assert!((ws.col_weights[1] - 120.0).abs() < 0.01);
        assert!((ws.row_weights[0] - 42.75).abs() < 0.01);
        let pwin = &ws.windows[0];
        assert!((pwin.subpanel_w - 950.0).abs() < 0.1);
        assert!((pwin.zoom_x - 85.0).abs() < 0.01);
        assert!((pwin.zoom_y - 140.0).abs() < 0.01);
        assert!(pwin.true_aspect_ratio);
    }

    #[test]
    fn round_trip_custom_4d_animations_and_window_series() {
        let mut cfg = AppConfig::default();
        let obj = SavedWindowObject {
            file_name: "final_salt.sgy".to_string(),
            series_name: Some("MyFwiRun".to_string()),
            visible: true,
            gain: 1.0,
            custom_clip: false,
            clip_mode: ClipMode::AsymmetricPercentile,
            clip_percentile: 99.0,
            clip_min: 1500.0,
            clip_max: 4500.0,
            agc_enabled: false,
            agc_win_ms: 200.0,
            cmap: Colormap::Turbo,
            show_color: true,
            show_wiggle: false,
            reversed_polarity: false,
        };
        cfg.folders.insert(
            "/tmp/anim_proj".to_string(),
            FolderConfig {
                derived_volumes: Vec::new(),
                active_workspace: 0,
                segy_settings_by_file: HashMap::new(),
                segy_settings_folder_default: None,
                series_4d: vec![SavedSeries4D {
                    name: "MyFwiRun".to_string(),
                    frame_names: vec![
                        "final_salt.sgy".to_string(),
                        "alpha.sgy".to_string(),
                        "model|pipe.sgy".to_string(),
                    ],
                }],
                workspaces: vec![SavedWorkspace {
                    name: None,
                    rows: 1,
                    cols: 1,
                    col_weights: vec![1.0],
                    row_weights: vec![1.0],
                    windows: vec![sample_window(vec![obj])],
                }],
            },
        );
        let text = cfg.serialize();
        let parsed = AppConfig::parse_strict(&text).expect("valid config with 4D animation should parse");
        let fcfg = parsed.folders.get("/tmp/anim_proj").unwrap();
        assert_eq!(fcfg.series_4d.len(), 1);
        assert_eq!(fcfg.series_4d[0].name, "MyFwiRun");
        assert_eq!(
            fcfg.series_4d[0].frame_names,
            vec!["final_salt.sgy", "alpha.sgy", "model|pipe.sgy"]
        );
        assert_eq!(
            fcfg.workspaces[0].windows[0].items[0].series_name.as_deref(),
            Some("MyFwiRun")
        );
    }

    #[test]
    fn parse_strict_rejects_corrupted_configs() {
        let base_valid = "\
VISCOPUPPY_CONFIG_V2
SIDEBAR|1|220.0
FOLDER|/tmp/p|0
WS|0|1|1|1.0000|1.0000
WIN|0|0|1|145.00|0|0|0|0|0|5|1.000|1.000|1|1|0|0|0|1|-38.0000|26.0000|1.1500|1|0|1|1|1|0|35.000|0.000|0.000
OBJ|a.sgy|1|1.0000|0|-1.0000|1.0000|0|200.00
";
        assert!(AppConfig::parse_strict(base_valid).is_ok());

        let cases = [
            "WRONG_HEADER\nSIDEBAR|1|220.0\n",
            "VISCOPUPPY_CONFIG_V2\nGARBAGE_TAG|1|2\n",
            "VISCOPUPPY_CONFIG_V2\nWS|0|1|1|1.0|1.0\n",
            "VISCOPUPPY_CONFIG_V2\nFOLDER|/tmp/p|99\nWS|0|1|1|1.0|1.0\n",
            "VISCOPUPPY_CONFIG_V2\nFOLDER|/tmp/p|0\nWS|0|0|1|1.0|1.0\n",
            "VISCOPUPPY_CONFIG_V2\nFOLDER|/tmp/p|0\nWS|0|1|2|1.0|1.0\nWIN|0|0|1|145.0|0|0|0|0|0|5|1.0|1.0|1|1|0|0|0|1|-38|26|1.15|1|0|1|1|1|0|35|0|0\n",
            "VISCOPUPPY_CONFIG_V2\nSIDEBAR|1|NaN\n",
            "VISCOPUPPY_CONFIG_V2\nFOLDER|/tmp/p|0\nWS|0|1|1|1.0|1.0\nWIN|0|0|1|broken\n",
            "VISCOPUPPY_CONFIG_V2\nFOLDER|/tmp/p|0\nANIM4D|Bad|3|only_one.sgy\nWS|0|1|1|1.0|1.0\nWIN|0|0|1|145.0|0|0|0|0|0|5|1.0|1.0|1|1|0|0|0|1|-38|26|1.15|1|0|1|1|1|0|35|0|0\n",
        ];
        for bad in cases {
            assert!(
                AppConfig::parse_strict(bad).is_err(),
                "expected corruption error for:\n{bad}"
            );
        }
    }

    #[test]
    fn remote_folder_uri_persists_across_15_workspaces() {
        let s3_key = AppConfig::folder_key_from_uri("s3://seismic-test");
        let sftp_key = AppConfig::folder_key_from_uri("sftp://viscopuppy-hpc/lustre/seismic/s3/");
        assert!(AppConfig::is_remote_folder_key(&s3_key));
        assert!(AppConfig::is_remote_folder_key(&sftp_key));
        assert_eq!(s3_key, "s3://seismic-test/");
        assert!(!AppConfig::is_remote_folder_key("/tmp/local_dir"));

        let mut cfg = AppConfig::default();
        cfg.last_folder = Some(sftp_key.clone());

        let base_win = SavedWindow {
            title: None,
            comment: None,
            clip_group: None,
            render_3d: false,
            show_subpanel: true,
            subpanel_w: 160.0,
            linked: false,
            slice_axis: SliceAxis::Inline,
            inline_idx: 12,
            xline_idx: 34,
            time_idx: 56,
            slice_step: 5,
            zoom_x: 1.0,
            zoom_y: 1.0,
            true_aspect_ratio: false,
            show_colorbar: true,
            cmap: Colormap::RedWhiteBlue,
            show_wiggle: false,
            show_color: true,
            show_timelines: true,
            show_header_plot: false,
            reversed_polarity: false,
            blend_mode: BlendMode::Alpha,
            blend_alpha: 0.5,
            blend_swipe_pos: 0.5,
            blend_swipe_vertical: true,
            blend_checker_cells: 8,
            blend_interleave_traces: 8,
            blend_invert: false,
            state_3d: Cube3DState::default(),
            items: vec![SavedWindowObject {
                file_name: "synth_50mb.sgy".to_string(),
                series_name: None,
                visible: true,
                gain: 1.0,
                custom_clip: false,
                clip_mode: ClipMode::SymmetricPercentile,
                clip_percentile: 1.0,
                clip_min: -1.0,
                clip_max: 1.0,
                agc_enabled: false,
                agc_win_ms: 200.0,
                cmap: Colormap::RedWhiteBlue,
                show_color: true,
                show_wiggle: false,
                reversed_polarity: false,
            }],
        };

        let mut workspaces = Vec::new();
        for wi in 0..15 {
            let mut w = base_win.clone();
            w.inline_idx = wi + 1;
            workspaces.push(SavedWorkspace {
                name: None,
                rows: 1,
                cols: 1,
                col_weights: vec![1.0],
                row_weights: vec![1.0],
                windows: vec![w],
            });
        }
        cfg.folders.insert(
            sftp_key.clone(),
            FolderConfig {
                derived_volumes: Vec::new(),
                active_workspace: 7,
                series_4d: Vec::new(),
                segy_settings_by_file: HashMap::new(),
                segy_settings_folder_default: None,
                workspaces,
            },
        );

        let serialized = cfg.serialize_to_string();
        let parsed = AppConfig::parse_strict(&serialized).unwrap();
        assert_eq!(parsed.last_folder.as_deref(), Some("sftp://viscopuppy-hpc/lustre/seismic/s3/"));
        let fc = parsed.folders.get(&sftp_key).unwrap();
        assert_eq!(fc.active_workspace, 7);
        assert_eq!(fc.workspaces.len(), 15);
        assert_eq!(fc.workspaces[14].windows[0].inline_idx, 15);
        assert_eq!(fc.workspaces[14].windows[0].items[0].file_name, "synth_50mb.sgy");
    }

    #[test]
    fn migrate_file_if_needed_copies_once_without_overwrite() {
        let base = std::env::temp_dir().join(format!(
            "ssv_migrate_test_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let legacy = base.join("ViscopuppyViewer").join("config_v2.txt");
        let target = base.join("SimpleSeismicViewer").join("config_v2.txt");
        let _ = fs::create_dir_all(legacy.parent().unwrap());
        fs::write(&legacy, "legacy-content").unwrap();

        migrate_file_if_needed(&legacy, &target);
        assert_eq!(fs::read_to_string(&target).unwrap(), "legacy-content");

        // Subsequent migration must not overwrite an existing target file.
        fs::write(&target, "new-content").unwrap();
        migrate_file_if_needed(&legacy, &target);
        assert_eq!(fs::read_to_string(&target).unwrap(), "new-content");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn roundtrip_segy_read_settings_and_priority() {
        let mut cfg = AppConfig::default();
        let folder_default = SegyReadSettings {
            mapping: SegyHeaderMapping {
                inline: ByteLoc::i32_at(9),
                crossline: ByteLoc::i32_at(21),
                ..SegyHeaderMapping::STANDARD
            },
            endian: EndianChoice::Little,
        };
        let file_override = SegyReadSettings {
            mapping: SegyHeaderMapping {
                inline: ByteLoc::i16_at(17),
                crossline: ByteLoc::i16_at(13),
                ..SegyHeaderMapping::STANDARD
            },
            endian: EndianChoice::Big,
        };
        let mut by_file = HashMap::new();
        by_file.insert("special.sgy".to_string(), file_override);

        let fkey = "/data/survey".to_string();
        cfg.folders.insert(
            fkey.clone(),
            FolderConfig {
                derived_volumes: Vec::new(),
                active_workspace: 0,
                series_4d: Vec::new(),
                segy_settings_by_file: by_file,
                segy_settings_folder_default: Some(folder_default),
                workspaces: vec![SavedWorkspace {
                    name: None,
                    rows: 1,
                    cols: 1,
                    col_weights: vec![1.0],
                    row_weights: vec![1.0],
                    windows: vec![sample_window(Vec::new())],
                }],
            },
        );

        let text = cfg.serialize_to_string();
        let parsed = AppConfig::parse_strict(&text).unwrap();
        let fc = parsed.folders.get(&fkey).unwrap();
        assert_eq!(fc.segy_settings_folder_default, Some(folder_default));
        assert_eq!(fc.effective_segy_settings("special.sgy"), file_override);
        assert_eq!(fc.effective_segy_settings("other.sgy"), folder_default);
    }
}
