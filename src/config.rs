use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cube3d::Cube3DState;
use crate::dsp::{BlendMode, ClipMode, Colormap};
use crate::segy::SliceAxis;

const CONFIG_VERSION: &str = "VISCOPUPPY_CONFIG_V2";

#[derive(Clone, Debug)]
pub struct SavedWindowObject {
    pub file_name: String,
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
    pub rows: usize,
    pub cols: usize,
    pub col_weights: Vec<f32>,
    pub row_weights: Vec<f32>,
    pub windows: Vec<SavedWindow>,
}

#[derive(Clone, Debug)]
pub struct FolderConfig {
    pub active_workspace: usize,
    pub workspaces: Vec<SavedWorkspace>,
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub show_sidebar: bool,
    pub sidebar_width: f32,
    pub last_folder: Option<String>,
    pub folders: HashMap<String, FolderConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            show_sidebar: true,
            sidebar_width: 220.0,
            last_folder: None,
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
                .join("config_v2.txt")
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|h| PathBuf::from(h).join("ViscopuppyViewer").join("config_v2.txt"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            Some(PathBuf::from(xdg).join("ViscopuppyViewer").join("config_v2.txt"))
        } else {
            std::env::var_os("HOME").map(|h| {
                PathBuf::from(h)
                    .join(".config")
                    .join("ViscopuppyViewer")
                    .join("config_v2.txt")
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

fn join_floats(vals: &[f32]) -> String {
    vals.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(",")
}

fn parse_floats(s: &str, count: usize) -> Vec<f32> {
    let mut out: Vec<f32> = s
        .split(',')
        .filter_map(|p| p.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .map(|v| v.max(0.05))
        .collect();
    out.resize(count, 1.0);
    out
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
        out.push_str(&format!("SIDEBAR|{}|{:.1}\n", if self.show_sidebar { 1 } else { 0 }, self.sidebar_width));
        if let Some(lf) = &self.last_folder {
            out.push_str(&format!("LAST_FOLDER|{}\n", escape_field(lf)));
        }
        for (fkey, fcfg) in &self.folders {
            out.push_str(&format!("FOLDER|{}|{}\n", escape_field(fkey), fcfg.active_workspace));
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
                            "OBJ|{}|{}|{:.4}|{}|{:.4}|{:.4}|{}|{:.2}|{}|{}|{}|{}|{}|{:.2}\n",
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
                Some("THEME") => {}
                Some("SIDEBAR") if parts.len() >= 3 => {
                    cfg.show_sidebar = parts[1] == "1";
                    let sw = parts[2].parse::<f32>().ok()?;
                    if !sw.is_finite() {
                        return None;
                    }
                    cfg.sidebar_width = sw.max(100.0);
                }
                Some("LAST_FOLDER") if parts.len() >= 2 => {
                    let f = unescape_field(parts[1]);
                    if !f.is_empty() {
                        cfg.last_folder = Some(f);
                    }
                }
                Some("FOLDER") if parts.len() >= 3 => {
                    let fkey = unescape_field(parts[1]);
                    let active_ws = parts[2].parse::<usize>().ok()?.min(14);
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
                Some("WS") if parts.len() >= 6 => {
                    let fk = cur_folder.as_ref()?;
                    let fcfg = cfg.folders.get_mut(fk)?;
                    let rows = parts[2].parse::<usize>().ok()?.clamp(1, 20);
                    let cols = parts[3].parse::<usize>().ok()?.clamp(1, 20);
                    let col_weights = parse_floats(parts[4], cols);
                    let row_weights = parse_floats(parts[5], rows);
                    fcfg.workspaces.push(SavedWorkspace {
                        rows,
                        cols,
                        col_weights,
                        row_weights,
                        windows: Vec::new(),
                    });
                    cur_ws = Some(fcfg.workspaces.len() - 1);
                    cur_win = None;
                }
                Some("WIN") if parts.len() >= 31 => {
                    let fk = cur_folder.as_ref()?;
                    let ws_idx = cur_ws?;
                    let ws = cfg.folders.get_mut(fk)?.workspaces.get_mut(ws_idx)?;
                    let mut st3 = Cube3DState::default();
                    st3.yaw_deg = parts[19].parse::<f32>().ok()?;
                    st3.pitch_deg = parts[20].parse::<f32>().ok()?;
                    st3.zoom = parts[21].parse::<f32>().ok()?;
                    st3.show_box = parts[22] == "1";
                    st3.show_cut = parts[23] == "1";
                    st3.show_inline = parts[24] == "1";
                    st3.show_xline = parts[25] == "1";
                    st3.show_time = parts[26] == "1";
                    st3.cutaway_mode = parts[27] == "1";
                    st3.cut_az_deg = parts[28].parse::<f32>().ok()?;
                    st3.cut_dip_deg = parts[29].parse::<f32>().ok()?;
                    st3.cut_offset = parts[30].parse::<f32>().ok()?;
                    ws.windows.push(SavedWindow {
                        render_3d: parts[2] == "1",
                        show_subpanel: parts[3] == "1",
                        subpanel_w: parts[4].parse::<f32>().ok().filter(|v| v.is_finite())?.max(80.0),
                        linked: parts[5] == "1",
                        slice_axis: u8_to_axis(parts[6].parse::<u8>().ok()?),
                        inline_idx: parts[7].parse::<usize>().ok()?,
                        xline_idx: parts[8].parse::<usize>().ok()?,
                        time_idx: parts[9].parse::<usize>().ok()?,
                        slice_step: parts[10].parse::<usize>().ok()?.clamp(1, 50),
                        zoom_x: parts[11].parse::<f32>().ok().filter(|v| v.is_finite())?.max(0.05),
                        zoom_y: parts[12].parse::<f32>().ok().filter(|v| v.is_finite())?.max(0.05),
                        true_aspect_ratio: parts.get(31).map(|&p| p == "1").unwrap_or(false),
                        show_colorbar: parts.get(32).map(|&p| p == "1").unwrap_or(true),
                        cmap: u8_to_cmap(parts[13].parse::<u8>().ok()?),
                        show_wiggle: parts[14] == "1",
                        show_color: parts[15] == "1",
                        show_timelines: parts[16] == "1",
                        show_header_plot: parts[17] == "1",
                        reversed_polarity: parts[18] == "1",
                        blend_mode: parts
                            .get(33)
                            .and_then(|p| p.parse::<u8>().ok())
                            .map(u8_to_blend_mode)
                            .unwrap_or(BlendMode::Alpha),
                        blend_alpha: parts
                            .get(34)
                            .and_then(|p| p.parse::<f32>().ok())
                            .filter(|v| v.is_finite())
                            .map(|v| v.clamp(0.0, 1.0))
                            .unwrap_or(0.5),
                        blend_swipe_pos: parts
                            .get(35)
                            .and_then(|p| p.parse::<f32>().ok())
                            .filter(|v| v.is_finite())
                            .map(|v| v.clamp(0.02, 0.98))
                            .unwrap_or(0.5),
                        blend_swipe_vertical: parts.get(36).map(|&p| p == "1").unwrap_or(true),
                        blend_checker_cells: parts
                            .get(37)
                            .and_then(|p| p.parse::<usize>().ok())
                            .map(|v| v.clamp(2, 64))
                            .unwrap_or(8),
                        blend_interleave_traces: parts
                            .get(38)
                            .and_then(|p| p.parse::<usize>().ok())
                            .map(|v| v.clamp(1, 500))
                            .unwrap_or(10),
                        blend_invert: parts.get(39).map(|&p| p == "1").unwrap_or(false),
                        state_3d: st3,
                        items: Vec::new(),
                    });
                    cur_win = Some(ws.windows.len() - 1);
                }
                Some("OBJ") if parts.len() >= 9 => {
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
                    let (cmap, show_color, show_wiggle, reversed_polarity) = if parts.len() >= 13 {
                        (
                            u8_to_cmap(parts[9].parse::<u8>().ok()?),
                            parts[10] == "1",
                            parts[11] == "1",
                            parts[12] == "1",
                        )
                    } else {
                        (
                            win.cmap,
                            win.show_color,
                            win.show_wiggle,
                            win.reversed_polarity,
                        )
                    };
                    let custom_clip_legacy = parts[4] == "1";
                    let (clip_mode, clip_percentile) = if parts.len() >= 15 {
                        (
                            u8_to_clip_mode(parts[13].parse::<u8>().ok()?),
                            parts[14]
                                .parse::<f32>()
                                .ok()
                                .filter(|v| v.is_finite())
                                .unwrap_or(99.0)
                                .clamp(50.0, 100.0),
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
                    win.items.push(SavedWindowObject {
                        file_name: unescape_field(parts[1]),
                        visible: parts[2] == "1",
                        gain: parts[3].parse::<f32>().ok()?,
                        custom_clip: custom_clip_legacy,
                        clip_mode,
                        clip_percentile,
                        clip_min: parts[5].parse::<f32>().ok()?,
                        clip_max: parts[6].parse::<f32>().ok()?,
                        agc_enabled: parts[7] == "1",
                        agc_win_ms: parts[8].parse::<f32>().ok()?.clamp(20.0, 1000.0),
                        cmap,
                        show_color,
                        show_wiggle,
                        reversed_polarity,
                    });
                }
                _ => {}
            }
        }
        Some(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_window(items: Vec<SavedWindowObject>) -> SavedWindow {
        SavedWindow {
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
                active_workspace: 0,
                workspaces: vec![SavedWorkspace {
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
                active_workspace: 0,
                workspaces: vec![SavedWorkspace {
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
}
