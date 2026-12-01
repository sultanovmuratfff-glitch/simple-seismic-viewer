#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cube3d;
mod dsp;
mod segy;
mod seismic2d;
mod views;

use cube3d::{render_cube_3d, Cube3DState};
use dsp::{apply_bandpass, apply_gaussian_agc, apply_rms_agc, compute_trace_fft, Colormap};
use eframe::egui::{self, Color32, FontId, Key, Pos2, Rect, RichText, Stroke, Vec2};
use segy::{SeismicVolume, Slice2D, SliceAxis};
use seismic2d::{render_seismic_2d, Seismic2DState, Trace1DState};
use std::path::PathBuf;

#[cfg(target_os = "macos")]
struct MacMenuBar {
    menu: muda::Menu,
    initialized: bool,
    open_id: muda::MenuId,
    open_folder_id: muda::MenuId,
    save_id: muda::MenuId,
    export_id: muda::MenuId,
    add_2d_id: muda::MenuId,
    add_3d_id: muda::MenuId,
    cmap_rwb_id: muda::MenuId,
    cmap_bwr_id: muda::MenuId,
    cmap_gray_id: muda::MenuId,
    cmap_classic_id: muda::MenuId,
    op_hdr_id: muda::MenuId,
    op_wiggle_id: muda::MenuId,
    op_color_id: muda::MenuId,
    op_timelines_id: muda::MenuId,
    op_polarity_id: muda::MenuId,
    op_cube_box_id: muda::MenuId,
    op_cutaway_id: muda::MenuId,
    op_cut_plane_id: muda::MenuId,
    op_agc_id: muda::MenuId,
    op_gagc_id: muda::MenuId,
    diff_id: muda::MenuId,
    help_id: muda::MenuId,
}

#[cfg(target_os = "macos")]
impl MacMenuBar {
    fn new() -> Self {
        use muda::accelerator::{Accelerator, Code, Modifiers};
        let menu = muda::Menu::new();

        let app_menu = muda::Submenu::new("ViscopuppyViewer", true);
        let _ = app_menu.append(&muda::PredefinedMenuItem::about(Some("About ViscopuppyViewer"), None));
        let _ = app_menu.append(&muda::PredefinedMenuItem::separator());
        let _ = app_menu.append(&muda::PredefinedMenuItem::quit(Some("Quit ViscopuppyViewer")));

        let file_menu = muda::Submenu::new("File", true);
        let open_item = muda::MenuItem::new(
            "Open SEG-Y...",
            true,
            Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)),
        );
        let open_folder_item = muda::MenuItem::new("Open Folder...", true, None);
        let save_item = muda::MenuItem::new(
            "Save Active SEG-Y...",
            true,
            Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyS)),
        );
        let export_item = muda::MenuItem::new(
            "Export PNG...",
            true,
            Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyE)),
        );
        let _ = file_menu.append_items(&[&open_item, &open_folder_item, &save_item, &export_item]);

        let view_menu = muda::Submenu::new("View", true);
        let add_win_sub = muda::Submenu::new("Add Window", true);
        let add_2d_item = muda::MenuItem::new("Add 2D Window", true, None);
        let add_3d_item = muda::MenuItem::new("Add 3D Window", true, None);
        let _ = add_win_sub.append_items(&[&add_2d_item, &add_3d_item]);

        let ops_sub = muda::Submenu::new("Operations", true);
        let cmap_rwb = muda::MenuItem::new("Colormap: Red-White-Blue", true, None);
        let cmap_bwr = muda::MenuItem::new("Colormap: Blue-White-Red", true, None);
        let cmap_gray = muda::MenuItem::new("Colormap: Grayscale", true, None);
        let cmap_classic = muda::MenuItem::new("Colormap: Seismic Classic", true, None);
        let op_hdr = muda::MenuItem::new("Toggle Header Plot", true, None);
        let op_wiggle = muda::MenuItem::new("Toggle Wiggle (W)", true, None);
        let op_color = muda::MenuItem::new("Toggle Color", true, None);
        let op_timelines = muda::MenuItem::new("Toggle Timelines", true, None);
        let op_polarity = muda::MenuItem::new("Toggle Reversed Polarity", true, None);
        let op_cube_box = muda::MenuItem::new("Toggle 3D Cube Box", true, None);
        let op_cutaway = muda::MenuItem::new("Toggle 3D Cutaway", true, None);
        let op_cut_plane = muda::MenuItem::new("Toggle 3D Cut Plane", true, None);
        let op_agc = muda::MenuItem::new("Toggle AGC (A)", true, None);
        let op_gagc = muda::MenuItem::new("Toggle Gaussian AGC", true, None);
        let _ = ops_sub.append_items(&[
            &cmap_rwb,
            &cmap_bwr,
            &cmap_gray,
            &cmap_classic,
            &muda::PredefinedMenuItem::separator(),
            &op_hdr,
            &op_wiggle,
            &op_color,
            &op_timelines,
            &op_polarity,
            &muda::PredefinedMenuItem::separator(),
            &op_agc,
            &op_gagc,
            &muda::PredefinedMenuItem::separator(),
            &op_cube_box,
            &op_cutaway,
            &op_cut_plane,
        ]);
        let _ = view_menu.append_items(&[&add_win_sub, &ops_sub]);

        let tools_menu = muda::Submenu::new("Tools", true);
        let diff_item = muda::MenuItem::new("Difference / Norm...", true, None);
        let _ = tools_menu.append_items(&[&diff_item]);

        let help_menu = muda::Submenu::new("Help", true);
        let help_item = muda::MenuItem::new("Shortcuts & Trackpad Gestures", true, None);
        let _ = help_menu.append_items(&[&help_item]);

        let _ = menu.append_items(&[&app_menu, &file_menu, &view_menu, &tools_menu, &help_menu]);

        Self {
            menu,
            initialized: false,
            open_id: open_item.id().clone(),
            open_folder_id: open_folder_item.id().clone(),
            save_id: save_item.id().clone(),
            export_id: export_item.id().clone(),
            add_2d_id: add_2d_item.id().clone(),
            add_3d_id: add_3d_item.id().clone(),
            cmap_rwb_id: cmap_rwb.id().clone(),
            cmap_bwr_id: cmap_bwr.id().clone(),
            cmap_gray_id: cmap_gray.id().clone(),
            cmap_classic_id: cmap_classic.id().clone(),
            op_hdr_id: op_hdr.id().clone(),
            op_wiggle_id: op_wiggle.id().clone(),
            op_color_id: op_color.id().clone(),
            op_timelines_id: op_timelines.id().clone(),
            op_polarity_id: op_polarity.id().clone(),
            op_cube_box_id: op_cube_box.id().clone(),
            op_cutaway_id: op_cutaway.id().clone(),
            op_cut_plane_id: op_cut_plane.id().clone(),
            op_agc_id: op_agc.id().clone(),
            op_gagc_id: op_gagc.id().clone(),
            diff_id: diff_item.id().clone(),
            help_id: help_item.id().clone(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WorkspaceMode {
    Mode2D,
    Mode3D,
    Mode2D3D,
    Headers,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DiffMetric {
    Raw,
    Abs,
    TraceL1,
    TraceL2,
    TraceRms,
}

impl DiffMetric {
    fn label(self) -> &'static str {
        match self {
            DiffMetric::Raw => "Raw (A - B)",
            DiffMetric::Abs => "Abs |A - B|",
            DiffMetric::TraceL1 => "Per-Trace L1",
            DiffMetric::TraceL2 => "Per-Trace L2",
            DiffMetric::TraceRms => "Per-Trace RMS",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WindowKind {
    View2D,
    View3D,
}

#[derive(Clone)]
struct WindowObject {
    vol_idx: usize,
    visible: bool,
    gain: f32,
    custom_clip: bool,
    clip_min: f32,
    clip_max: f32,
}

struct ViewportWindow {
    id: usize,
    kind: WindowKind,
    items: Vec<WindowObject>,
    show_subpanel: bool,
    subpanel_w: f32,
    linked: bool,
    slice_axis: SliceAxis,
    inline_idx: usize,
    xline_idx: usize,
    time_idx: usize,
    slice_step: usize,
    state_2d: Seismic2DState,
    state_3d: Cube3DState,
}

impl ViewportWindow {
    fn new(id: usize, kind: WindowKind) -> Self {
        Self {
            id,
            kind,
            items: Vec::new(),
            show_subpanel: true,
            subpanel_w: 145.0,
            linked: false,
            slice_axis: SliceAxis::Inline,
            inline_idx: 0,
            xline_idx: 0,
            time_idx: 0,
            slice_step: 5,
            state_2d: Seismic2DState::default(),
            state_3d: Cube3DState::default(),
        }
    }

    fn first_visible_item(&self) -> Option<&WindowObject> {
        self.items.iter().find(|it| it.visible)
    }

    fn first_visible_vol(&self) -> Option<usize> {
        self.items.iter().find(|it| it.visible).map(|it| it.vol_idx)
    }

    fn add_volume(&mut self, vol_idx: usize) {
        if !self.items.iter().any(|it| it.vol_idx == vol_idx) {
            self.items.push(WindowObject {
                vol_idx,
                visible: true,
                gain: 1.0,
                custom_clip: false,
                clip_min: -1.0,
                clip_max: 1.0,
            });
            self.state_2d.invalidate_texture();
        }
    }
}

struct GViewerApp {
    raw_volumes: Vec<SeismicVolume>,
    proc_volumes: Vec<SeismicVolume>,
    selected_proj_vol: Option<usize>,
    mode: WorkspaceMode,
    show_sidebar: bool,
    search_query: String,

    cmap: Colormap,
    clip_pct: f32,

    agc_enabled: bool,
    gagc_mode: bool,
    agc_win_ms: f32,
    bp_enabled: bool,
    bp_freqs: [f32; 4],
    resample_dt: f32,

    windows: Vec<ViewportWindow>,
    active_win_id: usize,
    next_win_id: usize,
    split_ratio: f32,
    split_same_ratio: f32,
    watched_folder: Option<PathBuf>,
    last_folder_scan: std::time::Instant,

    show_diff_window: bool,
    diff_metric: DiffMetric,
    diff_a: usize,
    diff_b: usize,
    diff_name: String,

    headers_selected_trace: Option<usize>,
    confirm_remove_win_obj: Option<(usize, usize, String)>,
    show_shortcuts: bool,
    status_msg: String,

    screenshot_path: Option<PathBuf>,
    pending_export_png: bool,
    frame_count: u32,
    screenshot_requested: bool,

    #[cfg(target_os = "macos")]
    mac_menu: MacMenuBar,
}

impl GViewerApp {
    fn new(cc: &eframe::CreationContext<'_>, screenshot_path: Option<PathBuf>) -> Self {
        let mut visuals = egui::Visuals::light();
        visuals.window_fill = Color32::from_rgb(247, 248, 250);
        visuals.panel_fill = Color32::from_rgb(247, 248, 250);
        visuals.extreme_bg_color = Color32::WHITE;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(218, 222, 230));
        cc.egui_ctx.set_visuals(visuals);

        Self {
            raw_volumes: Vec::new(),
            proc_volumes: Vec::new(),
            selected_proj_vol: None,
            mode: WorkspaceMode::Mode2D3D,
            show_sidebar: true,
            search_query: String::new(),

            cmap: Colormap::RedWhiteBlue,
            clip_pct: 1.0,

            agc_enabled: false,
            gagc_mode: true,
            agc_win_ms: 200.0,
            bp_enabled: false,
            bp_freqs: [8.0, 15.0, 60.0, 80.0],
            resample_dt: 2.0,

            windows: vec![
                ViewportWindow::new(1, WindowKind::View2D),
                ViewportWindow::new(2, WindowKind::View3D),
            ],
            active_win_id: 1,
            next_win_id: 3,
            split_ratio: 0.5,
            split_same_ratio: 0.5,
            watched_folder: None,
            last_folder_scan: std::time::Instant::now(),

            show_diff_window: false,
            diff_metric: DiffMetric::Raw,
            diff_a: 0,
            diff_b: 1,
            diff_name: "Diff_1".to_string(),

            headers_selected_trace: None,
            confirm_remove_win_obj: None,
            show_shortcuts: false,
            status_msg: "Drop SEG-Y files onto any window or use File -> Open SEG-Y".to_string(),

            screenshot_path,
            pending_export_png: false,
            frame_count: 0,
            screenshot_requested: false,

            #[cfg(target_os = "macos")]
            mac_menu: MacMenuBar::new(),
        }
    }

    fn load_segy_path(&mut self, path: &std::path::Path, target_win_id: Option<usize>) {
        match SeismicVolume::load_from_file(path) {
            Ok(vol) => {
                self.status_msg = format!(
                    "Loaded {} ({} traces, {} samples @ {:.2} ms)",
                    vol.name, vol.n_traces, vol.nz, vol.dt_ms
                );
                self.resample_dt = vol.dt_ms;
                self.raw_volumes.push(vol.clone());
                self.proc_volumes.push(vol);
                let new_idx = self.proc_volumes.len() - 1;
                let mid_il = self.proc_volumes[new_idx].nx / 2;
                let mid_xl = self.proc_volumes[new_idx].ny / 2;
                let mid_t = self.proc_volumes[new_idx].nz / 2;
                if self.selected_proj_vol.is_none() {
                    self.selected_proj_vol = Some(new_idx);
                }
                if let Some(wid) = target_win_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == wid) {
                        w.add_volume(new_idx);
                        w.inline_idx = mid_il;
                        w.xline_idx = mid_xl;
                        w.time_idx = mid_t;
                    }
                }
                self.reprocess_all();
            }
            Err(e) => {
                self.status_msg = format!("Error opening SEG-Y: {e}");
            }
        }
    }

    fn open_segy_dialog(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("SEG-Y Seismic", &["sgy", "segy", "SGY", "SEGY"])
            .pick_files()
        {
            for p in paths {
                self.load_segy_path(&p, None);
            }
        }
    }

    fn open_folder_dialog(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            self.watched_folder = Some(dir);
            self.refresh_watched_folder();
        }
    }

    fn refresh_watched_folder(&mut self) {
        let Some(dir) = self.watched_folder.clone() else { return };
        self.last_folder_scan = std::time::Instant::now();
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|de| de.path()))
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "sgy" | "segy"))
                        .unwrap_or(false)
            })
            .collect();
        paths.sort();
        for p in paths {
            let already_loaded = self
                .raw_volumes
                .iter()
                .any(|v| v.file_path.as_ref() == Some(&p));
            if !already_loaded {
                self.load_segy_path(&p, None);
            }
        }
    }

    fn remove_volume(&mut self, idx: usize) {
        if idx >= self.raw_volumes.len() {
            return;
        }
        self.raw_volumes.remove(idx);
        self.proc_volumes.remove(idx);
        if let Some(sel) = self.selected_proj_vol {
            if sel == idx {
                self.selected_proj_vol = None;
            } else if sel > idx {
                self.selected_proj_vol = Some(sel - 1);
            }
        }
        let max_i = self.proc_volumes.len().saturating_sub(1);
        self.diff_a = self.diff_a.min(max_i);
        self.diff_b = self.diff_b.min(max_i);
        for w in &mut self.windows {
            w.items.retain(|it| it.vol_idx != idx);
            for it in &mut w.items {
                if it.vol_idx > idx {
                    it.vol_idx -= 1;
                }
            }
            if w.items.is_empty() {
                w.state_2d.selected_col = None;
            }
            w.state_2d.invalidate_texture();
        }
    }

    fn create_diff_object(&mut self) {
        if self.proc_volumes.len() < 2 {
            return;
        }
        let a = &self.proc_volumes[self.diff_a.min(self.proc_volumes.len() - 1)];
        let b = &self.proc_volumes[self.diff_b.min(self.proc_volumes.len() - 1)];
        let mut out = a.clone();
        let custom = self.diff_name.trim();
        out.name = if custom.is_empty() {
            format!("Diff_{}", self.proc_volumes.len() + 1)
        } else {
            custom.to_string()
        };
        out.file_path = None;
        out.accent_color = [155, 65, 195];

        let nt = a.n_traces.min(b.n_traces);
        let ns = a.nz.min(b.nz);
        for ti in 0..nt {
            let sa = ti * a.nz;
            let sb = ti * b.nz;
            match self.diff_metric {
                DiffMetric::Raw => {
                    for iz in 0..ns {
                        out.samples[sa + iz] = a.samples[sa + iz] - b.samples[sb + iz];
                    }
                }
                DiffMetric::Abs => {
                    for iz in 0..ns {
                        out.samples[sa + iz] = (a.samples[sa + iz] - b.samples[sb + iz]).abs();
                    }
                }
                DiffMetric::TraceL1 => {
                    let l1: f32 = (0..ns).map(|iz| (a.samples[sa + iz] - b.samples[sb + iz]).abs()).sum();
                    for iz in 0..ns {
                        out.samples[sa + iz] = l1;
                    }
                }
                DiffMetric::TraceL2 => {
                    let l2: f32 = (0..ns)
                        .map(|iz| {
                            let d = a.samples[sa + iz] - b.samples[sb + iz];
                            d * d
                        })
                        .sum::<f32>()
                        .sqrt();
                    for iz in 0..ns {
                        out.samples[sa + iz] = l2;
                    }
                }
                DiffMetric::TraceRms => {
                    let rms: f32 = ((0..ns)
                        .map(|iz| {
                            let d = a.samples[sa + iz] - b.samples[sb + iz];
                            d * d
                        })
                        .sum::<f32>()
                        / (ns.max(1) as f32))
                        .sqrt();
                    for iz in 0..ns {
                        out.samples[sa + iz] = rms;
                    }
                }
            }
        }
        out.recompute_stats();
        self.raw_volumes.push(out.clone());
        self.proc_volumes.push(out);
        let new_idx = self.proc_volumes.len() - 1;
        if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
            w.add_volume(new_idx);
        }
        self.status_msg = format!("Created temporary diff object: {}", self.proc_volumes[new_idx].name);
    }

    fn reprocess_all(&mut self) {
        for idx in 0..self.raw_volumes.len() {
            let raw = &self.raw_volumes[idx];
            let mut proc = raw.clone();
            if self.bp_enabled || self.agc_enabled {
                let hw = ((self.agc_win_ms / 2.0) / proc.dt_ms.max(0.1)).round().max(2.0) as usize;
                let dt = proc.dt_ms;
                for tr in proc.samples.chunks_exact_mut(proc.nz) {
                    if self.bp_enabled {
                        apply_bandpass(tr, dt, self.bp_freqs[0], self.bp_freqs[1], self.bp_freqs[2], self.bp_freqs[3]);
                    }
                    if self.agc_enabled {
                        if self.gagc_mode {
                            apply_gaussian_agc(tr, hw);
                        } else {
                            apply_rms_agc(tr, hw);
                        }
                    }
                }
                proc.recompute_stats();
            }
            self.proc_volumes[idx] = proc;
        }
        for w in &mut self.windows {
            w.state_2d.invalidate_texture();
        }
    }

    fn active_vol_ref(&self) -> Option<&SeismicVolume> {
        if let Some(w) = self.windows.iter().find(|w| w.id == self.active_win_id) {
            if let Some(vi) = w.first_visible_vol() {
                return self.proc_volumes.get(vi);
            }
        }
        self.proc_volumes.first()
    }

    fn step_slice(&mut self, dir: isize) {
        let Some(aw_pos) = self.windows.iter().position(|w| w.id == self.active_win_id) else {
            return;
        };
        let vol_idx = self.windows[aw_pos].first_visible_vol().unwrap_or(0);
        let Some(vol) = self.proc_volumes.get(vol_idx) else { return };
        let nx = vol.nx;
        let ny = vol.ny;
        let nz = vol.nz;
        let w = &mut self.windows[aw_pos];
        let step = (w.slice_step.max(1) as isize) * dir;
        match w.slice_axis {
            SliceAxis::Inline => {
                let max_i = nx.saturating_sub(1) as isize;
                w.inline_idx = (w.inline_idx as isize + step).clamp(0, max_i) as usize;
            }
            SliceAxis::Crossline => {
                let max_i = ny.saturating_sub(1) as isize;
                w.xline_idx = (w.xline_idx as isize + step).clamp(0, max_i) as usize;
            }
            SliceAxis::TimeSlice => {
                let max_i = nz.saturating_sub(1) as isize;
                w.time_idx = (w.time_idx as isize + step).clamp(0, max_i) as usize;
            }
            SliceAxis::ArbitraryCut => {
                w.state_3d.cut_offset = (w.state_3d.cut_offset + (dir as f32) * 0.04).clamp(-0.45, 0.45);
            }
        }
        w.state_2d.invalidate_texture();
        if w.linked {
            let ax = w.slice_axis;
            let il = w.inline_idx;
            let xl = w.xline_idx;
            let tm = w.time_idx;
            let co = w.state_3d.cut_offset;
            for ow in &mut self.windows {
                if ow.linked && ow.id != self.active_win_id {
                    ow.slice_axis = ax;
                    ow.inline_idx = il;
                    ow.xline_idx = xl;
                    ow.time_idx = tm;
                    ow.state_3d.cut_offset = co;
                    ow.state_2d.invalidate_texture();
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let mut need_reproc = false;
        ctx.input(|i| {
            let cmd = i.modifiers.command;
            let shift = i.modifiers.shift;

            if (cmd && i.key_pressed(Key::Backslash)) || (shift && i.key_pressed(Key::F11)) {
                self.show_sidebar = !self.show_sidebar;
            }
            if cmd && i.key_pressed(Key::Num1) { self.mode = WorkspaceMode::Mode2D; }
            if cmd && i.key_pressed(Key::Num2) { self.mode = WorkspaceMode::Mode3D; }
            if cmd && i.key_pressed(Key::Num3) { self.mode = WorkspaceMode::Mode2D3D; }
            if cmd && i.key_pressed(Key::Num4) { self.mode = WorkspaceMode::Headers; }

            if !cmd {
                if i.key_pressed(Key::Num1) {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.slice_axis = SliceAxis::Inline;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::Num2) {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.slice_axis = SliceAxis::Crossline;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::Num3) {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.slice_axis = SliceAxis::TimeSlice;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::Num4) {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.slice_axis = SliceAxis::ArbitraryCut;
                        w.state_3d.show_cut = true;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::W) {
                    for w in &mut self.windows {
                        w.state_2d.show_wiggle = !w.state_2d.show_wiggle;
                    }
                }
                if i.key_pressed(Key::R) {
                    for w in &mut self.windows {
                        w.state_2d.ruler_active = !w.state_2d.ruler_active;
                    }
                }
                if i.key_pressed(Key::A) {
                    self.agc_enabled = !self.agc_enabled;
                    need_reproc = true;
                }
                if i.key_pressed(Key::B) {
                    self.bp_enabled = !self.bp_enabled;
                    need_reproc = true;
                }
                if i.key_pressed(Key::Escape) {
                    for w in &mut self.windows {
                        w.state_2d.selected_col = None;
                    }
                }
                if i.key_pressed(Key::Space) {
                    for w in &mut self.windows {
                        w.state_3d.reset_camera();
                        w.state_2d.reset_view();
                    }
                }
            }
        });

        let open_pressed = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O));
        let export_png_pressed = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::E));
        let prev_pressed = ctx.input(|i| !i.modifiers.command && (i.key_pressed(Key::OpenBracket) || i.key_pressed(Key::ArrowLeft)));
        let next_pressed = ctx.input(|i| !i.modifiers.command && (i.key_pressed(Key::CloseBracket) || i.key_pressed(Key::ArrowRight)));

        if open_pressed {
            self.open_segy_dialog();
        }
        if export_png_pressed {
            self.pending_export_png = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        }
        if prev_pressed {
            self.step_slice(-1);
        }
        if next_pressed {
            self.step_slice(1);
        }
        if need_reproc {
            self.reprocess_all();
        }
    }

    fn draw_1d_trace_window(
        ctx: &egui::Context,
        win_id: usize,
        vol_name: &str,
        slice: &Slice2D,
        selected_col: &mut Option<usize>,
        t1d: &mut Trace1DState,
    ) {
        let Some(col) = *selected_col else { return };
        if col >= slice.cols || slice.rows < 2 {
            *selected_col = None;
            return;
        }
        let trc_lbl = slice.col_labels.get(col).copied().unwrap_or(col as i32 + 1);
        let mut is_open = true;
        egui::Window::new(format!("1D Trace — Win #{win_id}: {vol_name} (Trc {trc_lbl})"))
            .id(egui::Id::new(("trace_1d_win", win_id)))
            .open(&mut is_open)
            .default_size([560.0, 420.0])
            .resizable(true)
            .show(ctx, |ui| {
                let start = col * slice.rows;
                let mut trace = slice.data[start..start + slice.rows].to_vec();
                let dt_ms = slice.row_step_ms.max(0.1);

                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut t1d.show_fft, "FFT (Amp & Phase)");
                    ui.separator();
                    ui.checkbox(&mut t1d.agc, "AGC");
                    if t1d.agc {
                        ui.checkbox(&mut t1d.gagc, "Gauss");
                        ui.add(egui::DragValue::new(&mut t1d.agc_win_ms).speed(5.0).range(20.0..=800.0).suffix(" ms"));
                    }
                    ui.separator();
                    ui.checkbox(&mut t1d.bandpass, "Bandpass");
                    if t1d.bandpass {
                        for f in &mut t1d.bp_freqs {
                            ui.add(egui::DragValue::new(f).speed(1.0).range(0.0..=250.0));
                        }
                        ui.label("Hz");
                    }
                });

                if t1d.bandpass {
                    apply_bandpass(&mut trace, dt_ms, t1d.bp_freqs[0], t1d.bp_freqs[1], t1d.bp_freqs[2], t1d.bp_freqs[3]);
                }
                if t1d.agc {
                    let hw = ((t1d.agc_win_ms / 2.0) / dt_ms).round().max(2.0) as usize;
                    if t1d.gagc {
                        apply_gaussian_agc(&mut trace, hw);
                    } else {
                        apply_rms_agc(&mut trace, hw);
                    }
                }

                let max_abs = trace.iter().fold(0.0f32, |m, &v| m.max(v.abs())).max(1e-6);
                let rms = (trace.iter().map(|&v| v * v).sum::<f32>() / trace.len() as f32).sqrt();
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Trc {trc_lbl} | Peak: {max_abs:.4} | RMS: {rms:.4} | dt: {dt_ms:.2} ms"
                        ))
                        .size(11.0),
                    );
                    ui.separator();
                    ui.label("Zoom X:");
                    ui.add(egui::DragValue::new(&mut t1d.zoom_x).speed(0.05).range(0.5..=20.0).suffix("x"));
                    ui.label("Zoom Y:");
                    ui.add(egui::DragValue::new(&mut t1d.zoom_y).speed(0.05).range(0.25..=20.0).suffix("x"));
                    if ui.small_button("Reset").clicked() {
                        t1d.zoom_x = 1.0;
                        t1d.zoom_y = 1.0;
                        t1d.pan_x = 0.0;
                        t1d.pan_y = 0.0;
                    }
                });

                // Horizontal 1D waveform (Time X, Amplitude Y) with Vertical Amplitude Scale
                let avail = ui.available_rect_before_wrap();
                let wave_h = if t1d.show_fft { (avail.height() * 0.44).max(130.0) } else { avail.height().max(170.0) };
                let (wave_rect, wave_resp) = ui.allocate_exact_size(
                    Vec2::new(avail.width().max(340.0), wave_h),
                    egui::Sense::click_and_drag(),
                );
                if wave_resp.dragged() {
                    t1d.pan_x += wave_resp.drag_delta().x;
                    t1d.pan_y += wave_resp.drag_delta().y;
                }
                if wave_resp.hovered() {
                    let (scroll, zoom_d, mods) = ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.modifiers));
                    if (zoom_d - 1.0).abs() > 0.001 {
                        t1d.zoom_x = (t1d.zoom_x * zoom_d).clamp(0.5, 20.0);
                        t1d.zoom_y = (t1d.zoom_y * zoom_d).clamp(0.25, 20.0);
                    }
                    if scroll != Vec2::ZERO {
                        if mods.shift {
                            t1d.zoom_x = (t1d.zoom_x * (1.0 + (scroll.y + scroll.x) * 0.004)).clamp(0.5, 20.0);
                        } else if mods.alt || mods.command {
                            t1d.zoom_y = (t1d.zoom_y * (1.0 + (scroll.y + scroll.x) * 0.004)).clamp(0.25, 20.0);
                        } else {
                            t1d.pan_x += scroll.x;
                            t1d.pan_y += scroll.y;
                        }
                    }
                }

                let wp_all = ui.painter_at(wave_rect);
                wp_all.rect(wave_rect, 3.0, Color32::WHITE, Stroke::new(1.0_f32, Color32::from_rgb(214, 220, 230)));

                let left_axis_w = 56.0;
                let bottom_axis_h = 18.0;
                let top_pad = 8.0;
                let right_pad = 10.0;
                let plot_r = Rect::from_min_max(
                    Pos2::new(wave_rect.left() + left_axis_w, wave_rect.top() + top_pad),
                    Pos2::new(wave_rect.right() - right_pad, wave_rect.bottom() - bottom_axis_h),
                );
                wp_all.line_segment(
                    [Pos2::new(plot_r.left(), plot_r.top()), Pos2::new(plot_r.left(), plot_r.bottom())],
                    Stroke::new(1.0_f32, Color32::from_rgb(190, 198, 210)),
                );
                wp_all.line_segment(
                    [Pos2::new(plot_r.left(), plot_r.bottom()), Pos2::new(plot_r.right(), plot_r.bottom())],
                    Stroke::new(1.0_f32, Color32::from_rgb(190, 198, 210)),
                );

                // Vertical amplitude scale ticks & grid lines
                let cy = plot_r.center().y + t1d.pan_y;
                let half_h = plot_r.height() * 0.44 * t1d.zoom_y;
                let wp = ui.painter_at(plot_r);
                for &frac in &[1.0f32, 0.5, 0.0, -0.5, -1.0] {
                    let y = cy - frac * half_h;
                    if y >= plot_r.top() - 2.0 && y <= plot_r.bottom() + 2.0 {
                        let grid_col = if frac == 0.0 {
                            Color32::from_rgb(190, 198, 210)
                        } else {
                            Color32::from_rgb(235, 238, 245)
                        };
                        wp.line_segment([Pos2::new(plot_r.left(), y), Pos2::new(plot_r.right(), y)], Stroke::new(1.0_f32, grid_col));
                        let amp_lbl = frac * max_abs;
                        wp_all.line_segment(
                            [Pos2::new(plot_r.left() - 4.0, y), Pos2::new(plot_r.left(), y)],
                            Stroke::new(1.0_f32, Color32::from_rgb(120, 128, 142)),
                        );
                        wp_all.text(
                            Pos2::new(plot_r.left() - 6.0, y),
                            egui::Align2::RIGHT_CENTER,
                            format!("{amp_lbl:.3}"),
                            FontId::monospace(9.5),
                            Color32::from_rgb(80, 88, 102),
                        );
                    }
                }

                let plot_w = plot_r.width() * t1d.zoom_x;
                let x_start = plot_r.left() + t1d.pan_x;
                let mut pts = Vec::with_capacity(trace.len());
                for (r, &v) in trace.iter().enumerate() {
                    let x = x_start + (r as f32 / (trace.len() - 1) as f32) * plot_w;
                    let y = cy - (v / max_abs) * half_h;
                    pts.push(Pos2::new(x, y));
                    if x >= plot_r.left() && x <= plot_r.right() {
                        if v > 0.0 {
                            wp.line_segment(
                                [Pos2::new(x, cy), Pos2::new(x, y)],
                                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(220, 60, 60, 120)),
                            );
                        } else if v < 0.0 {
                            wp.line_segment(
                                [Pos2::new(x, cy), Pos2::new(x, y)],
                                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(45, 95, 220, 120)),
                            );
                        }
                    }
                }
                wp.add(egui::Shape::line(pts, Stroke::new(1.4_f32, Color32::from_rgb(30, 36, 46))));

                for i in 0..=4 {
                    let frac = i as f32 / 4.0;
                    let x = plot_r.left() + frac * plot_r.width();
                    let u_view = ((x - x_start) / plot_w.max(1.0)).clamp(0.0, 1.0);
                    let t_ms = slice.row_start_ms + u_view * (trace.len() - 1) as f32 * dt_ms;
                    wp_all.text(
                        Pos2::new(x, wave_rect.bottom() - 3.0),
                        egui::Align2::CENTER_BOTTOM,
                        format!("{t_ms:.0} ms"),
                        FontId::proportional(9.5),
                        Color32::from_rgb(90, 98, 112),
                    );
                }

                if t1d.show_fft {
                    let (amp_db, phase_rad) = compute_trace_fft(&trace, dt_ms);
                    let nyq = (500.0 / dt_ms).max(50.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Spectrum:").size(11.0).strong());
                        ui.label("Zoom X:");
                        ui.add(egui::DragValue::new(&mut t1d.spec_zoom_x).speed(0.05).range(0.5..=20.0).suffix("x"));
                        ui.label("Zoom Y:");
                        ui.add(egui::DragValue::new(&mut t1d.spec_zoom_y).speed(0.05).range(0.25..=20.0).suffix("x"));
                        if ui.small_button("Reset Spec").clicked() {
                            t1d.spec_zoom_x = 1.0;
                            t1d.spec_zoom_y = 1.0;
                            t1d.spec_pan_x = 0.0;
                            t1d.spec_pan_y = 0.0;
                        }
                    });
                    let rem_h = ui.available_height().max(170.0);
                    let spec_h = (rem_h - 6.0) * 0.5;
                    let spec_left_w = 56.0;
                    let spec_bot_h = 16.0;

                    // Amplitude Spectrum (dB vs Hz) with Vertical Scale & Zoom
                    let (amp_rect, amp_resp) = ui.allocate_exact_size(
                        Vec2::new(avail.width().max(340.0), spec_h),
                        egui::Sense::click_and_drag(),
                    );
                    if amp_resp.dragged() {
                        t1d.spec_pan_x += amp_resp.drag_delta().x;
                        t1d.spec_pan_y += amp_resp.drag_delta().y;
                    }
                    if amp_resp.hovered() {
                        let (scroll, zoom_d, mods) = ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.modifiers));
                        if (zoom_d - 1.0).abs() > 0.001 {
                            t1d.spec_zoom_x = (t1d.spec_zoom_x * zoom_d).clamp(0.5, 20.0);
                            t1d.spec_zoom_y = (t1d.spec_zoom_y * zoom_d).clamp(0.25, 20.0);
                        }
                        if scroll != Vec2::ZERO {
                            if mods.shift {
                                t1d.spec_zoom_x = (t1d.spec_zoom_x * (1.0 + (scroll.y + scroll.x) * 0.004)).clamp(0.5, 20.0);
                            } else if mods.alt || mods.command {
                                t1d.spec_zoom_y = (t1d.spec_zoom_y * (1.0 + (scroll.y + scroll.x) * 0.004)).clamp(0.25, 20.0);
                            } else {
                                t1d.spec_pan_x += scroll.x;
                                t1d.spec_pan_y += scroll.y;
                            }
                        }
                    }

                    let ap_all = ui.painter_at(amp_rect);
                    ap_all.rect(amp_rect, 3.0, Color32::WHITE, Stroke::new(1.0_f32, Color32::from_rgb(214, 220, 230)));
                    let a_in = Rect::from_min_max(
                        Pos2::new(amp_rect.left() + spec_left_w, amp_rect.top() + 16.0),
                        Pos2::new(amp_rect.right() - 10.0, amp_rect.bottom() - spec_bot_h),
                    );
                    ap_all.line_segment([Pos2::new(a_in.left(), a_in.top()), Pos2::new(a_in.left(), a_in.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(190, 198, 210)));
                    ap_all.line_segment([Pos2::new(a_in.left(), a_in.bottom()), Pos2::new(a_in.right(), a_in.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(190, 198, 210)));

                    let ap = ui.painter_at(a_in);
                    let a_h = a_in.height() * t1d.spec_zoom_y;
                    let a_top = a_in.top() + t1d.spec_pan_y;
                    for &db_val in &[0.0f32, -20.0, -40.0, -60.0] {
                        let v = (-db_val) / 70.0;
                        let y = a_top + v * a_h;
                        if y >= a_in.top() - 2.0 && y <= a_in.bottom() + 2.0 {
                            ap.line_segment([Pos2::new(a_in.left(), y), Pos2::new(a_in.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(235, 238, 245)));
                            ap_all.text(
                                Pos2::new(a_in.left() - 6.0, y),
                                egui::Align2::RIGHT_CENTER,
                                format!("{db_val:.0} dB"),
                                FontId::monospace(9.0),
                                Color32::from_rgb(80, 88, 102),
                            );
                        }
                    }
                    let a_w = a_in.width() * t1d.spec_zoom_x;
                    let a_x0 = a_in.left() + t1d.spec_pan_x;
                    let a_pts: Vec<Pos2> = amp_db
                        .iter()
                        .map(|&(f, db)| {
                            let u = (f / nyq).clamp(0.0, 1.0);
                            let v = ((-db) / 70.0).clamp(0.0, 1.0);
                            Pos2::new(a_x0 + u * a_w, a_top + v * a_h)
                        })
                        .collect();
                    if a_pts.len() >= 2 {
                        ap.add(egui::Shape::line(a_pts, Stroke::new(1.8_f32, Color32::from_rgb(0, 76, 151))));
                    }
                    for i in 0..=4 {
                        let frac = i as f32 / 4.0;
                        let x = a_in.left() + frac * a_in.width();
                        let u_view = ((x - a_x0) / a_w.max(1.0)).clamp(0.0, 1.0);
                        ap_all.text(
                            Pos2::new(x, amp_rect.bottom() - 2.0),
                            egui::Align2::CENTER_BOTTOM,
                            format!("{:.0} Hz", u_view * nyq),
                            FontId::proportional(9.0),
                            Color32::from_rgb(90, 98, 112),
                        );
                    }
                    ap_all.text(
                        Pos2::new(a_in.left() + 4.0, amp_rect.top() + 2.0),
                        egui::Align2::LEFT_TOP,
                        "Amplitude Spectrum (dB vs Hz)",
                        FontId::proportional(9.5),
                        Color32::from_rgb(70, 78, 92),
                    );

                    // Phase Spectrum (-180..+180 deg vs Hz) with Vertical Scale & Zoom
                    let (ph_rect, ph_resp) = ui.allocate_exact_size(
                        Vec2::new(avail.width().max(340.0), spec_h),
                        egui::Sense::click_and_drag(),
                    );
                    if ph_resp.dragged() {
                        t1d.spec_pan_x += ph_resp.drag_delta().x;
                        t1d.spec_pan_y += ph_resp.drag_delta().y;
                    }
                    if ph_resp.hovered() {
                        let (scroll, zoom_d, mods) = ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.modifiers));
                        if (zoom_d - 1.0).abs() > 0.001 {
                            t1d.spec_zoom_x = (t1d.spec_zoom_x * zoom_d).clamp(0.5, 20.0);
                            t1d.spec_zoom_y = (t1d.spec_zoom_y * zoom_d).clamp(0.25, 20.0);
                        }
                        if scroll != Vec2::ZERO {
                            if mods.shift {
                                t1d.spec_zoom_x = (t1d.spec_zoom_x * (1.0 + (scroll.y + scroll.x) * 0.004)).clamp(0.5, 20.0);
                            } else if mods.alt || mods.command {
                                t1d.spec_zoom_y = (t1d.spec_zoom_y * (1.0 + (scroll.y + scroll.x) * 0.004)).clamp(0.25, 20.0);
                            } else {
                                t1d.spec_pan_x += scroll.x;
                                t1d.spec_pan_y += scroll.y;
                            }
                        }
                    }

                    let pp_all = ui.painter_at(ph_rect);
                    pp_all.rect(ph_rect, 3.0, Color32::WHITE, Stroke::new(1.0_f32, Color32::from_rgb(214, 220, 230)));
                    let p_in = Rect::from_min_max(
                        Pos2::new(ph_rect.left() + spec_left_w, ph_rect.top() + 16.0),
                        Pos2::new(ph_rect.right() - 10.0, ph_rect.bottom() - spec_bot_h),
                    );
                    pp_all.line_segment([Pos2::new(p_in.left(), p_in.top()), Pos2::new(p_in.left(), p_in.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(190, 198, 210)));
                    pp_all.line_segment([Pos2::new(p_in.left(), p_in.bottom()), Pos2::new(p_in.right(), p_in.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(190, 198, 210)));

                    let pp = ui.painter_at(p_in);
                    let p_cy = p_in.center().y + t1d.spec_pan_y;
                    let p_half_h = p_in.height() * 0.46 * t1d.spec_zoom_y;
                    for &deg in &[180.0f32, 90.0, 0.0, -90.0, -180.0] {
                        let y = p_cy - (deg / 180.0) * p_half_h;
                        if y >= p_in.top() - 2.0 && y <= p_in.bottom() + 2.0 {
                            let gc = if deg == 0.0 {
                                Color32::from_rgb(195, 202, 214)
                            } else {
                                Color32::from_rgb(235, 238, 245)
                            };
                            pp.line_segment([Pos2::new(p_in.left(), y), Pos2::new(p_in.right(), y)], Stroke::new(1.0_f32, gc));
                            pp_all.text(
                                Pos2::new(p_in.left() - 6.0, y),
                                egui::Align2::RIGHT_CENTER,
                                format!("{deg:.0}°"),
                                FontId::monospace(9.0),
                                Color32::from_rgb(80, 88, 102),
                            );
                        }
                    }
                    let p_w = p_in.width() * t1d.spec_zoom_x;
                    let p_x0 = p_in.left() + t1d.spec_pan_x;
                    let p_pts: Vec<Pos2> = phase_rad
                        .iter()
                        .map(|&(f, ph)| {
                            let u = (f / nyq).clamp(0.0, 1.0);
                            let y = p_cy - (ph / std::f32::consts::PI) * p_half_h;
                            Pos2::new(p_x0 + u * p_w, y)
                        })
                        .collect();
                    if p_pts.len() >= 2 {
                        pp.add(egui::Shape::line(p_pts, Stroke::new(1.5_f32, Color32::from_rgb(235, 105, 30))));
                    }
                    for i in 0..=4 {
                        let frac = i as f32 / 4.0;
                        let x = p_in.left() + frac * p_in.width();
                        let u_view = ((x - p_x0) / p_w.max(1.0)).clamp(0.0, 1.0);
                        pp_all.text(
                            Pos2::new(x, ph_rect.bottom() - 2.0),
                            egui::Align2::CENTER_BOTTOM,
                            format!("{:.0} Hz", u_view * nyq),
                            FontId::proportional(9.0),
                            Color32::from_rgb(90, 98, 112),
                        );
                    }
                    pp_all.text(
                        Pos2::new(p_in.left() + 4.0, ph_rect.top() + 2.0),
                        egui::Align2::LEFT_TOP,
                        "Phase Spectrum (deg vs Hz)",
                        FontId::proportional(9.5),
                        Color32::from_rgb(70, 78, 92),
                    );
                }
            });
        if !is_open {
            *selected_col = None;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_viewport_window(
        ui: &mut egui::Ui,
        win: &mut ViewportWindow,
        proc_volumes: &[SeismicVolume],
        active_win_id: &mut usize,
        cmap: Colormap,
        clip_pct: f32,
        can_close: bool,
        close_requested: &mut bool,
        trace_windows: &mut Vec<(usize, String, Slice2D)>,
        sync_2d_src: &mut Option<(f32, f32, Vec2)>,
        sync_3d_src: &mut Option<(f32, f32, f32, Vec2)>,
        link_slice_src: &mut Option<(SliceAxis, usize, usize, usize, usize, Cube3DState)>,
        confirm_remove_win_obj: &mut Option<(usize, usize, String)>,
        dropped_os_files: &[PathBuf],
        os_drop_target_win: &mut Option<usize>,
    ) {
        let win_rect = ui.available_rect_before_wrap();

        // Check internal drag-and-drop from Project Tree
        if let Some(dragged_vol_idx) = ui.ctx().memory(|m| m.data.get_temp::<usize>(egui::Id::new("drag_vol_idx"))) {
            let ptr = ui.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()).or(i.pointer.latest_pos()));
            if let Some(pos) = ptr {
                if win_rect.contains(pos) {
                    ui.painter().rect_stroke(win_rect, 2.0, Stroke::new(2.5_f32, Color32::from_rgb(0, 120, 215)));
                    if ui.input(|i| i.pointer.any_released()) {
                        win.add_volume(dragged_vol_idx);
                        *active_win_id = win.id;
                    }
                }
            }
        }

        // Check OS file drag-and-drop onto this window
        if !dropped_os_files.is_empty() {
            if let Some(pos) = ui.ctx().pointer_hover_pos() {
                if win_rect.contains(pos) {
                    *os_drop_target_win = Some(win.id);
                }
            }
        }

        // Window header bar
        let hdr_h = 26.0;
        let hdr_r = Rect::from_min_size(win_rect.min, Vec2::new(win_rect.width(), hdr_h));
        let body_r = Rect::from_min_max(Pos2::new(win_rect.left(), win_rect.top() + hdr_h), win_rect.max);

        let is_active = *active_win_id == win.id;
        ui.painter().rect_filled(hdr_r, 0.0, Color32::from_rgb(245, 246, 249));
        if is_active {
            ui.painter().line_segment(
                [Pos2::new(hdr_r.left(), hdr_r.bottom()), Pos2::new(hdr_r.right(), hdr_r.bottom())],
                Stroke::new(2.0_f32, Color32::from_rgb(0, 76, 151)),
            );
        } else {
            ui.painter().line_segment(
                [Pos2::new(hdr_r.left(), hdr_r.bottom()), Pos2::new(hdr_r.right(), hdr_r.bottom())],
                Stroke::new(1.0_f32, Color32::from_rgb(218, 222, 230)),
            );
        }

        let kind_lbl = if win.kind == WindowKind::View2D { "2D" } else { "3D" };
        let active_name = win
            .first_visible_vol()
            .and_then(|vi| proc_volumes.get(vi))
            .map(|v| v.name.as_str())
            .unwrap_or("Empty");

        ui.painter().text(
            hdr_r.left_center() + Vec2::new(8.0, 0.0),
            egui::Align2::LEFT_CENTER,
            format!("№{} ({kind_lbl}) — {active_name}", win.id),
            FontId::proportional(11.5),
            Color32::from_rgb(55, 62, 74),
        );

        let obj_btn_x = hdr_r.right() - if can_close { 108.0 } else { 84.0 };
        let mut slice_changed = false;
        let mut stretch_changed = false;
        let ctrl_left = (hdr_r.left() + 180.0).min(obj_btn_x - 60.0);
        if obj_btn_x - ctrl_left > 80.0 {
            let ctrl_rect = Rect::from_min_max(
                Pos2::new(ctrl_left, hdr_r.top() + 2.0),
                Pos2::new(obj_btn_x - 6.0, hdr_r.bottom() - 2.0),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(ctrl_rect), |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // Link button
                    let link_btn = egui::Button::new(
                        RichText::new(if win.linked { "Link *" } else { "Link" })
                            .size(10.5)
                            .color(if win.linked { Color32::WHITE } else { Color32::from_rgb(65, 72, 85) }),
                    )
                    .fill(if win.linked { Color32::from_rgb(0, 100, 190) } else { Color32::from_rgb(232, 236, 242) })
                    .small();
                    if ui
                        .add(link_btn)
                        .on_hover_text("Link this window's slice & zoom with other linked windows")
                        .clicked()
                    {
                        win.linked = !win.linked;
                        if win.linked {
                            slice_changed = true;
                        }
                    }

                    if win.kind == WindowKind::View2D && ctrl_rect.width() > 360.0 {
                        if ui.small_button("1:1").on_hover_text("Reset 2D stretch & pan").clicked() {
                            win.state_2d.zoom_x = 1.0;
                            win.state_2d.zoom_y = 1.0;
                            win.state_2d.pan = Vec2::ZERO;
                            stretch_changed = true;
                        }
                        if ui
                            .add(egui::DragValue::new(&mut win.state_2d.zoom_y).speed(0.05).range(0.2..=20.0).suffix("x"))
                            .on_hover_text("Vertical stretch (length)")
                            .changed()
                        {
                            stretch_changed = true;
                        }
                        ui.label(RichText::new("H:").size(10.0).color(Color32::from_rgb(80, 90, 105)));
                        if ui
                            .add(egui::DragValue::new(&mut win.state_2d.zoom_x).speed(0.05).range(0.2..=20.0).suffix("x"))
                            .on_hover_text("Horizontal stretch (width)")
                            .changed()
                        {
                            stretch_changed = true;
                        }
                        ui.label(RichText::new("W:").size(10.0).color(Color32::from_rgb(80, 90, 105)));
                    }

                    // Per-window slice controls
                    if ui.add(egui::DragValue::new(&mut win.slice_step).range(1..=50).speed(0.2)).changed() {
                        slice_changed = true;
                    }
                    if let Some(vol) = win.first_visible_vol().and_then(|vi| proc_volumes.get(vi)) {
                        if ui.small_button(">").clicked() {
                            let step = win.slice_step.max(1);
                            match win.slice_axis {
                                SliceAxis::Inline => win.inline_idx = (win.inline_idx + step).min(vol.nx.saturating_sub(1)),
                                SliceAxis::Crossline => win.xline_idx = (win.xline_idx + step).min(vol.ny.saturating_sub(1)),
                                SliceAxis::TimeSlice => win.time_idx = (win.time_idx + step).min(vol.nz.saturating_sub(1)),
                                SliceAxis::ArbitraryCut => win.state_3d.cut_offset = (win.state_3d.cut_offset + 0.04).clamp(-0.45, 0.45),
                            }
                            win.state_2d.invalidate_texture();
                            slice_changed = true;
                        }
                        let cur_val = match win.slice_axis {
                            SliceAxis::Inline => vol.inline_values.get(win.inline_idx).copied().unwrap_or(1),
                            SliceAxis::Crossline => vol.xline_values.get(win.xline_idx).copied().unwrap_or(1),
                            SliceAxis::TimeSlice => (vol.t0_ms + win.time_idx as f32 * vol.dt_ms).round() as i32,
                            SliceAxis::ArbitraryCut => 0,
                        };
                        ui.label(RichText::new(format!("{cur_val}")).size(10.5).monospace());
                        if ui.small_button("<").clicked() {
                            let step = win.slice_step.max(1);
                            match win.slice_axis {
                                SliceAxis::Inline => win.inline_idx = win.inline_idx.saturating_sub(step),
                                SliceAxis::Crossline => win.xline_idx = win.xline_idx.saturating_sub(step),
                                SliceAxis::TimeSlice => win.time_idx = win.time_idx.saturating_sub(step),
                                SliceAxis::ArbitraryCut => win.state_3d.cut_offset = (win.state_3d.cut_offset - 0.04).clamp(-0.45, 0.45),
                            }
                            win.state_2d.invalidate_texture();
                            slice_changed = true;
                        }
                    }
                    egui::ComboBox::from_id_salt(("win_axis_combo", win.id))
                        .selected_text(win.slice_axis.label())
                        .width(78.0)
                        .show_ui(ui, |ui| {
                            for ax in [SliceAxis::Inline, SliceAxis::Crossline, SliceAxis::TimeSlice, SliceAxis::ArbitraryCut] {
                                if ui.selectable_value(&mut win.slice_axis, ax, ax.label()).changed() {
                                    if ax == SliceAxis::ArbitraryCut {
                                        win.state_3d.show_cut = true;
                                    }
                                    win.state_2d.invalidate_texture();
                                    slice_changed = true;
                                }
                            }
                        });
                });
            });
        }
        if stretch_changed && win.linked {
            *sync_2d_src = Some((win.state_2d.zoom_x, win.state_2d.zoom_y, win.state_2d.pan));
        }
        if slice_changed && win.linked {
            *link_slice_src = Some((win.slice_axis, win.inline_idx, win.xline_idx, win.time_idx, win.slice_step, win.state_3d.clone()));
        }

        let sub_btn_r = Rect::from_min_size(Pos2::new(obj_btn_x, hdr_r.top() + 3.0), Vec2::new(78.0, 20.0));
        if ui
            .put(sub_btn_r, egui::Button::new(if win.show_subpanel { "Objects v" } else { "Objects >" }).small())
            .clicked()
        {
            win.show_subpanel = !win.show_subpanel;
        }
        if can_close {
            let close_r = Rect::from_min_size(Pos2::new(hdr_r.right() - 24.0, hdr_r.top() + 3.0), Vec2::new(20.0, 20.0));
            if ui.put(close_r, egui::Button::new("×").small()).clicked() {
                *close_requested = true;
            }
        }

        // Per-window "Objects" sub-panel on the left of the window (resizable!)
        let max_sub_w = (body_r.width() - 120.0).max(90.0);
        let sub_w = if win.show_subpanel && body_r.width() > 210.0 {
            win.subpanel_w.clamp(90.0, max_sub_w)
        } else {
            0.0
        };
        let canvas_r = if sub_w > 0.0 {
            let sub_r = Rect::from_min_size(body_r.min, Vec2::new(sub_w, body_r.height()));
            let split_w = 5.0;
            let div_r = Rect::from_min_size(Pos2::new(sub_r.right(), body_r.top()), Vec2::new(split_w, body_r.height()));
            ui.painter().rect_filled(sub_r, 0.0, Color32::WHITE);

            let div_resp = ui.interact(div_r, ui.id().with(("win_sub_div", win.id)), egui::Sense::drag());
            if div_resp.hovered() || div_resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if div_resp.dragged() {
                win.subpanel_w = (win.subpanel_w + div_resp.drag_delta().x).clamp(90.0, max_sub_w);
            }
            ui.painter().rect_filled(
                div_r,
                0.0,
                if div_resp.hovered() || div_resp.dragged() {
                    Color32::from_rgb(180, 195, 215)
                } else {
                    Color32::from_rgb(225, 228, 235)
                },
            );

            ui.painter().rect_filled(sub_r, 0.0, Color32::from_rgb(244, 246, 249));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sub_r.shrink(6.0)), |ui| {
                ui.label(RichText::new("Window Objects").strong().size(11.0).color(Color32::from_rgb(65, 72, 85)));
                ui.separator();
                if win.items.is_empty() {
                    ui.label(RichText::new("Drag SEG-Y here").size(10.5).color(Color32::GRAY));
                } else {
                    egui::ScrollArea::both().id_salt(("win_objs_scroll", win.id)).show(ui, |ui| {
                        let has_3d_vol = win
                            .first_visible_vol()
                            .and_then(|vi| proc_volumes.get(vi))
                            .map(|v| v.is_3d)
                            .unwrap_or(false);
                        for (ii, item) in win.items.iter_mut().enumerate() {
                            let vi = item.vol_idx;
                            if let Some(v) = proc_volumes.get(vi) {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut item.visible, "").on_hover_text("Show / Hide in this window").changed() {
                                        win.state_2d.invalidate_texture();
                                    }
                                    if ui.small_button("×").on_hover_text("Remove from window").clicked() {
                                        *confirm_remove_win_obj = Some((win.id, ii, v.name.clone()));
                                    }
                                    ui.label(RichText::new(&v.name).size(11.0).strong());
                                });
                                let mut obj_changed = false;
                                ui.indent(("win_obj_props", win.id, vi), |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        ui.label(RichText::new("Gain").size(10.0).color(Color32::GRAY));
                                        if ui
                                            .add(egui::DragValue::new(&mut item.gain).speed(0.1).range(0.01..=100_000.0).prefix("x"))
                                            .changed()
                                        {
                                            obj_changed = true;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        ui.label(RichText::new("Min").size(10.0).color(Color32::GRAY));
                                        if ui.add(egui::DragValue::new(&mut item.clip_min).speed(0.05)).changed() {
                                            if !item.custom_clip {
                                                item.clip_max = v.max_amp;
                                            }
                                            item.custom_clip = true;
                                            obj_changed = true;
                                        }
                                        ui.label(RichText::new("Max").size(10.0).color(Color32::GRAY));
                                        if ui.add(egui::DragValue::new(&mut item.clip_max).speed(0.05)).changed() {
                                            if !item.custom_clip {
                                                item.clip_min = v.min_amp;
                                            }
                                            item.custom_clip = true;
                                            obj_changed = true;
                                        }
                                    });
                                    if item.custom_clip && ui.small_button("Auto range").clicked() {
                                        item.custom_clip = false;
                                        item.clip_min = v.min_amp;
                                        item.clip_max = v.max_amp;
                                        obj_changed = true;
                                    }
                                });
                                if obj_changed {
                                    win.state_2d.invalidate_texture();
                                }
                                ui.add_space(2.0);
                            }
                        }
                        if win.kind == WindowKind::View3D || has_3d_vol {
                            ui.add_space(6.0);
                            ui.label(RichText::new("3D Cube & Cut Plane").strong().size(11.0).color(Color32::from_rgb(65, 72, 85)));
                            ui.separator();
                            let (nx, ny, nz) = win
                                .first_visible_vol()
                                .and_then(|vi| proc_volumes.get(vi))
                                .map(|v| (v.nx, v.ny, v.nz))
                                .unwrap_or((1, 1, 1));
                            let mut cube_slice_changed = false;
                            if nx > 1 {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut win.state_3d.show_inline, "Inline").changed() {
                                        cube_slice_changed = true;
                                    }
                                    if ui.add(egui::Slider::new(&mut win.inline_idx, 0..=nx.saturating_sub(1)).show_value(false)).changed() {
                                        win.state_2d.invalidate_texture();
                                        cube_slice_changed = true;
                                    }
                                });
                            }
                            if ny > 1 {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut win.state_3d.show_xline, "Xline").changed() {
                                        cube_slice_changed = true;
                                    }
                                    if ui.add(egui::Slider::new(&mut win.xline_idx, 0..=ny.saturating_sub(1)).show_value(false)).changed() {
                                        win.state_2d.invalidate_texture();
                                        cube_slice_changed = true;
                                    }
                                });
                            }
                            if nz > 1 {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut win.state_3d.show_time, "Time").changed() {
                                        cube_slice_changed = true;
                                    }
                                    if ui.add(egui::Slider::new(&mut win.time_idx, 0..=nz.saturating_sub(1)).show_value(false)).changed() {
                                        win.state_2d.invalidate_texture();
                                        cube_slice_changed = true;
                                    }
                                });
                            }
                            if ui.checkbox(&mut win.state_3d.cutaway_mode, "Cutaway").changed() {
                                cube_slice_changed = true;
                            }
                            if ui.checkbox(&mut win.state_3d.show_box, "Cube Box").changed() {
                                cube_slice_changed = true;
                            }
                            if ui.checkbox(&mut win.state_3d.show_cut, "Cut Plane").changed() {
                                if win.state_3d.show_cut {
                                    win.slice_axis = SliceAxis::ArbitraryCut;
                                } else if win.slice_axis == SliceAxis::ArbitraryCut {
                                    win.slice_axis = SliceAxis::Inline;
                                }
                                win.state_2d.invalidate_texture();
                                cube_slice_changed = true;
                            }
                            if win.state_3d.show_cut {
                                if ui.add(egui::Slider::new(&mut win.state_3d.cut_az_deg, 0.0..=180.0).text("Az°")).changed() {
                                    win.state_2d.invalidate_texture();
                                    cube_slice_changed = true;
                                }
                                if ui.add(egui::Slider::new(&mut win.state_3d.cut_dip_deg, -45.0..=45.0).text("Dip°")).changed() {
                                    win.state_2d.invalidate_texture();
                                    cube_slice_changed = true;
                                }
                                if ui.add(egui::Slider::new(&mut win.state_3d.cut_offset, -0.45..=0.45).text("Off")).changed() {
                                    win.state_2d.invalidate_texture();
                                    cube_slice_changed = true;
                                }
                            }
                            if cube_slice_changed && win.linked {
                                *link_slice_src = Some((win.slice_axis, win.inline_idx, win.xline_idx, win.time_idx, win.slice_step, win.state_3d.clone()));
                            }
                        }
                    });
                }
            });

            Rect::from_min_max(Pos2::new(body_r.left() + sub_w + 5.0, body_r.top()), body_r.max)
        } else {
            body_r
        };

        if ui.rect_contains_pointer(body_r) && ui.input(|i| i.pointer.any_pressed()) {
            *active_win_id = win.id;
        }

        // Render active visible volume in this window
        if let Some(w_item) = win.first_visible_item().cloned() {
            let vol_idx = w_item.vol_idx;
            if let Some(vol) = proc_volumes.get(vol_idx) {
                let clip_val = vol.max_amp.abs().max(vol.min_amp.abs()).max(1e-6) * clip_pct;
                match win.kind {
                    WindowKind::View2D => {
                        let slice_idx = match win.slice_axis {
                            SliceAxis::Inline => win.inline_idx,
                            SliceAxis::Crossline => win.xline_idx,
                            SliceAxis::TimeSlice => win.time_idx,
                            SliceAxis::ArbitraryCut => 0,
                        };
                        let slice = vol.extract_slice(
                            win.slice_axis,
                            slice_idx,
                            win.state_3d.cut_az_deg,
                            win.state_3d.cut_dip_deg,
                            win.state_3d.cut_offset,
                        );
                        let tex_key = ((vol_idx as u64) << 48)
                            ^ ((win.slice_axis as u64) << 40)
                            ^ ((slice_idx as u64) << 24)
                            ^ ((cmap as u64) << 16)
                            ^ ((w_item.gain.to_bits() as u64) << 4)
                            ^ ((w_item.custom_clip as u64) << 3)
                            ^ (w_item.clip_min.to_bits() as u64).rotate_left(13)
                            ^ (w_item.clip_max.to_bits() as u64).rotate_left(29);
                        let changed = render_seismic_2d(
                            ui,
                            win.id,
                            canvas_r,
                            &slice,
                            &mut win.state_2d,
                            cmap,
                            w_item.gain,
                            w_item.custom_clip,
                            w_item.clip_min,
                            w_item.clip_max,
                            clip_val,
                            tex_key,
                        );
                        if changed && win.linked {
                            *sync_2d_src = Some((win.state_2d.zoom_x, win.state_2d.zoom_y, win.state_2d.pan));
                        }
                        if win.state_2d.selected_col.is_some() {
                            trace_windows.push((win.id, vol.name.clone(), slice));
                        }
                    }
                    WindowKind::View3D => {
                        let changed = render_cube_3d(
                            ui,
                            win.id,
                            canvas_r,
                            vol,
                            &mut win.state_3d,
                            win.inline_idx,
                            win.xline_idx,
                            win.time_idx,
                            win.slice_axis,
                            cmap,
                            w_item.gain,
                            w_item.custom_clip,
                            w_item.clip_min,
                            w_item.clip_max,
                            clip_val,
                        );
                        if changed && win.linked {
                            *sync_3d_src = Some((
                                win.state_3d.yaw_deg,
                                win.state_3d.pitch_deg,
                                win.state_3d.zoom,
                                win.state_3d.pan,
                            ));
                        }
                    }
                }
            }
        } else {
            let p = ui.painter_at(canvas_r);
            p.rect_filled(canvas_r, 0.0, Color32::WHITE);
            p.text(
                canvas_r.center(),
                egui::Align2::CENTER_CENTER,
                "Drop SEG-Y file here\n(from Finder or Project Tree)",
                FontId::proportional(13.0),
                Color32::from_rgb(135, 142, 155),
            );
        }
    }
}

impl eframe::App for GViewerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle --screenshot or interactive Export PNG
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            if let egui::Event::Screenshot { image, .. } = ev {
                let w = image.width() as u32;
                let h = image.height() as u32;
                let raw: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                if let Some(ref shot_path) = self.screenshot_path {
                    if let Some(parent) = shot_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = image::save_buffer(shot_path, &raw, w, h, image::ColorType::Rgba8);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                } else if self.pending_export_png {
                    self.pending_export_png = false;
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("PNG Image", &["png"])
                        .set_file_name("g_viewer_export.png")
                        .save_file()
                    {
                        match image::save_buffer(&path, &raw, w, h, image::ColorType::Rgba8) {
                            Ok(()) => self.status_msg = format!("Exported PNG to {}", path.display()),
                            Err(e) => self.status_msg = format!("Export failed: {e}"),
                        }
                    }
                }
            }
        }
        if self.screenshot_path.is_some() {
            self.frame_count += 1;
            if self.frame_count >= 120 && !self.screenshot_requested {
                self.screenshot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            ctx.request_repaint();
        }

        // Collect OS dropped files
        let dropped_os_files: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        let mut os_drop_target_win: Option<usize> = None;

        self.handle_shortcuts(ctx);

        if self.watched_folder.is_some() && self.last_folder_scan.elapsed().as_secs_f32() >= 2.0 {
            self.refresh_watched_folder();
        }

        #[cfg(target_os = "macos")]
        {
            if !self.mac_menu.initialized {
                self.mac_menu.menu.init_for_nsapp();
                self.mac_menu.initialized = true;
            }
            while let Ok(ev) = muda::MenuEvent::receiver().try_recv() {
                if ev.id == self.mac_menu.open_id {
                    self.open_segy_dialog();
                } else if ev.id == self.mac_menu.open_folder_id {
                    self.open_folder_dialog();
                } else if ev.id == self.mac_menu.save_id {
                    if let Some(vol) = self.active_vol_ref().cloned() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("SEG-Y", &["sgy", "segy"])
                            .set_file_name(format!("{}.sgy", vol.name.trim_end_matches(".sgy")))
                            .save_file()
                        {
                            let _ = vol.save_to_file(&path);
                        }
                    }
                } else if ev.id == self.mac_menu.export_id {
                    self.pending_export_png = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                } else if ev.id == self.mac_menu.diff_id {
                    self.show_diff_window = true;
                } else if ev.id == self.mac_menu.help_id {
                    self.show_shortcuts = !self.show_shortcuts;
                } else if ev.id == self.mac_menu.add_2d_id {
                    let id = self.next_win_id;
                    self.next_win_id += 1;
                    self.windows.push(ViewportWindow::new(id, WindowKind::View2D));
                    self.active_win_id = id;
                    if self.mode == WorkspaceMode::Mode3D {
                        self.mode = WorkspaceMode::Mode2D;
                    }
                } else if ev.id == self.mac_menu.add_3d_id {
                    let id = self.next_win_id;
                    self.next_win_id += 1;
                    self.windows.push(ViewportWindow::new(id, WindowKind::View3D));
                    self.active_win_id = id;
                    if self.mode == WorkspaceMode::Mode2D {
                        self.mode = WorkspaceMode::Mode3D;
                    }
                } else if ev.id == self.mac_menu.cmap_rwb_id {
                    self.cmap = Colormap::RedWhiteBlue;
                    for w in &mut self.windows { w.state_2d.invalidate_texture(); }
                } else if ev.id == self.mac_menu.cmap_bwr_id {
                    self.cmap = Colormap::BlueWhiteRed;
                    for w in &mut self.windows { w.state_2d.invalidate_texture(); }
                } else if ev.id == self.mac_menu.cmap_gray_id {
                    self.cmap = Colormap::Grayscale;
                    for w in &mut self.windows { w.state_2d.invalidate_texture(); }
                } else if ev.id == self.mac_menu.cmap_classic_id {
                    self.cmap = Colormap::SeismicClassic;
                    for w in &mut self.windows { w.state_2d.invalidate_texture(); }
                } else if ev.id == self.mac_menu.op_hdr_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_2d.show_header_plot = !w.state_2d.show_header_plot;
                    }
                } else if ev.id == self.mac_menu.op_wiggle_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_2d.show_wiggle = !w.state_2d.show_wiggle;
                    }
                } else if ev.id == self.mac_menu.op_color_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_2d.show_color = !w.state_2d.show_color;
                    }
                } else if ev.id == self.mac_menu.op_timelines_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_2d.show_timelines = !w.state_2d.show_timelines;
                    }
                } else if ev.id == self.mac_menu.op_polarity_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_2d.reversed_polarity = !w.state_2d.reversed_polarity;
                        w.state_2d.invalidate_texture();
                    }
                } else if ev.id == self.mac_menu.op_cube_box_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_3d.show_box = !w.state_3d.show_box;
                    }
                } else if ev.id == self.mac_menu.op_cutaway_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_3d.cutaway_mode = !w.state_3d.cutaway_mode;
                    }
                } else if ev.id == self.mac_menu.op_cut_plane_id {
                    if let Some(w) = self.windows.iter_mut().find(|w| w.id == self.active_win_id) {
                        w.state_3d.show_cut = !w.state_3d.show_cut;
                    }
                } else if ev.id == self.mac_menu.op_agc_id {
                    self.agc_enabled = !self.agc_enabled;
                    self.reprocess_all();
                } else if ev.id == self.mac_menu.op_gagc_id {
                    self.gagc_mode = !self.gagc_mode;
                    if self.agc_enabled {
                        self.reprocess_all();
                    }
                }
            }
        }

        // Left Icon Rail (2D, 3D, 2D/3D, Hdr, Gear — NO FFT!)
        egui::SidePanel::left("icon_rail")
            .exact_width(56.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(4.0, 8.0)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let nav_btn = |ui: &mut egui::Ui, active: bool, lbl: &str, tip: &str| -> bool {
                        let fill = if active { Color32::from_rgb(224, 234, 248) } else { Color32::TRANSPARENT };
                        let tc = if active { Color32::from_rgb(0, 76, 151) } else { Color32::from_rgb(75, 82, 95) };
                        let btn = egui::Button::new(RichText::new(lbl).strong().size(11.0).color(tc))
                            .fill(fill)
                            .min_size(Vec2::new(46.0, 32.0));
                        ui.add(btn).on_hover_text(tip).clicked()
                    };

                    if nav_btn(ui, self.mode == WorkspaceMode::Mode2D, "2D", "2D Windows (Cmd+1)") {
                        self.mode = WorkspaceMode::Mode2D;
                    }
                    ui.add_space(4.0);
                    if nav_btn(ui, self.mode == WorkspaceMode::Mode3D, "3D", "3D Windows (Cmd+2)") {
                        self.mode = WorkspaceMode::Mode3D;
                    }
                    ui.add_space(4.0);
                    if nav_btn(ui, self.mode == WorkspaceMode::Mode2D3D, "2D/3D", "2D / 3D Split View (Cmd+3)") {
                        self.mode = WorkspaceMode::Mode2D3D;
                    }
                    ui.add_space(4.0);
                    if nav_btn(ui, self.mode == WorkspaceMode::Headers, "Hdr", "EBCDIC, Binary & Trace Headers (Cmd+4)") {
                        self.mode = WorkspaceMode::Headers;
                    }
                    ui.separator();
                    if nav_btn(ui, self.show_sidebar, "⚙", "Toggle Panel Object (Cmd+\\ / Shift+F11)") {
                        self.show_sidebar = !self.show_sidebar;
                    }
                });
            });

        // Collapsible Left Project Tree (Clean clickable & draggable objects, NO Gain/Min/Max, NO 3D Cube!)
        if self.show_sidebar {
            egui::SidePanel::left("objects_panel")
                .exact_width(210.0)
                .resizable(false)
                .frame(
                    egui::Frame::none()
                        .fill(Color32::from_rgb(250, 251, 253))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(220, 224, 232)))
                        .inner_margin(egui::Margin::same(8.0)),
                )
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 220, 228)))
                        .rounding(4.0)
                        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                        .show(ui, |ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.search_query).frame(false).hint_text("Search..."));
                        });
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                        ui.painter().rect_filled(badge_rect, 2.5, Color32::from_rgb(242, 169, 44));
                        ui.label(RichText::new("Project Objects").strong().size(12.0).color(Color32::from_rgb(55, 62, 74)));
                        if self.watched_folder.is_some() {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Refresh").on_hover_text("Scan opened folder for new SEG-Y files").clicked() {
                                    self.refresh_watched_folder();
                                }
                            });
                        }
                    });
                    ui.separator();

                    egui::ScrollArea::vertical().id_salt("proj_objs_scroll").show(ui, |ui| {
                    if self.proc_volumes.is_empty() {
                        ui.label(RichText::new("No SEG-Y loaded.\nDrop files or use File -> Open.").size(11.0).color(Color32::GRAY));
                    } else {
                        let mut remove_idx: Option<usize> = None;
                        for idx in 0..self.proc_volumes.len() {
                            let (name_match, accent, is_3d, name_str) = {
                                let vol = &self.proc_volumes[idx];
                                let nm = self.search_query.is_empty()
                                    || vol.name.to_lowercase().contains(&self.search_query.to_lowercase());
                                (nm, vol.accent_color, vol.is_3d, vol.name.clone())
                            };
                            if !name_match {
                                continue;
                            }
                            let is_selected = self.selected_proj_vol == Some(idx);
                            let row_frame = if is_selected {
                                egui::Frame::none().fill(Color32::from_rgb(228, 238, 252)).rounding(3.0).inner_margin(egui::Margin::symmetric(4.0, 2.0))
                            } else {
                                egui::Frame::none().inner_margin(egui::Margin::symmetric(4.0, 2.0))
                            };
                            row_frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let col = Color32::from_rgb(accent[0], accent[1], accent[2]);
                                    let tag = if is_3d { "3D" } else { "2D" };
                                    ui.label(RichText::new(tag).strong().size(10.0).color(col));

                                    let drag_resp = ui.add(
                                        egui::Label::new(
                                            RichText::new(&name_str)
                                                .size(11.5)
                                                .color(if is_selected { Color32::from_rgb(0, 76, 151) } else { Color32::from_rgb(45, 52, 64) }),
                                        )
                                        .truncate()
                                        .sense(egui::Sense::click_and_drag()),
                                    );
                                    if drag_resp.clicked() {
                                        self.selected_proj_vol = Some(idx);
                                        self.headers_selected_trace = None;
                                    }
                                    if drag_resp.drag_started() || drag_resp.dragged() {
                                        ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new("drag_vol_idx"), idx));
                                    }
                                    if drag_resp.hovered() {
                                        ctx.set_cursor_icon(egui::CursorIcon::Grab);
                                    }
                                    drag_resp.on_hover_text("Click to select for Headers, or drag onto any 2D/3D window");

                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("×").on_hover_text("Remove from project").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    });
                                });
                            });
                        }
                        if let Some(ri) = remove_idx {
                            self.remove_volume(ri);
                        }
                    }
                    });
                });
        }

        // Right-edge tool strip (clean reserved strip without R and / tools)
        egui::SidePanel::right("right_strip")
            .exact_width(28.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(250, 251, 253))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(220, 224, 232)))
                    .inner_margin(egui::Margin::symmetric(2.0, 8.0)),
            )
            .show(ctx, |_ui| {});

        // Floating Tools -> Difference / Norm window
        if self.show_diff_window {
            let mut open = self.show_diff_window;
            egui::Window::new("Tools — Difference / Per-Trace Norm")
                .open(&mut open)
                .resizable(false)
                .show(ctx, |ui| {
                    if self.proc_volumes.len() < 2 {
                        ui.label("Load at least 2 SEG-Y files to compute a difference or norm.");
                    } else {
                        ui.horizontal(|ui| {
                            ui.label("Mode:");
                            egui::ComboBox::from_id_salt("diff_metric_win_combo")
                                .selected_text(self.diff_metric.label())
                                .width(160.0)
                                .show_ui(ui, |ui| {
                                    for m in [
                                        DiffMetric::Raw,
                                        DiffMetric::Abs,
                                        DiffMetric::TraceL1,
                                        DiffMetric::TraceL2,
                                        DiffMetric::TraceRms,
                                    ] {
                                        ui.selectable_value(&mut self.diff_metric, m, m.label());
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Object A:");
                            egui::ComboBox::from_id_salt("diff_a_win_combo")
                                .selected_text(&self.proc_volumes[self.diff_a.min(self.proc_volumes.len() - 1)].name)
                                .width(180.0)
                                .show_ui(ui, |ui| {
                                    for (i, v) in self.proc_volumes.iter().enumerate() {
                                        ui.selectable_value(&mut self.diff_a, i, &v.name);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Object B:");
                            egui::ComboBox::from_id_salt("diff_b_win_combo")
                                .selected_text(&self.proc_volumes[self.diff_b.min(self.proc_volumes.len() - 1)].name)
                                .width(180.0)
                                .show_ui(ui, |ui| {
                                    for (i, v) in self.proc_volumes.iter().enumerate() {
                                        ui.selectable_value(&mut self.diff_b, i, &v.name);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Name:");
                            ui.add(egui::TextEdit::singleline(&mut self.diff_name).desired_width(180.0).hint_text("Diff_1"));
                        });
                        ui.add_space(6.0);
                        if ui.button("Create Temporary Diff Object").clicked() {
                            self.create_diff_object();
                        }
                    }
                });
            self.show_diff_window = open;
        }

        // Shortcuts Help Window
        if self.show_shortcuts {
            egui::Window::new("MacBook Trackpad Gestures & Shortcuts")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(RichText::new("Drag & Drop").strong());
                    ui.label("• Drop .sgy/.segy files from Finder onto any window");
                    ui.label("• Drag objects from Project Objects onto any 2D/3D window");
                    ui.add_space(6.0);
                    ui.label(RichText::new("Trackpad Gestures").strong());
                    ui.label("• Two-finger drag/scroll: Orbit 3D Cube / Pan 2D Section");
                    ui.label("• Two-finger pinch: Zoom in/out smoothly");
                    ui.label("• Shift + two-finger scroll: Move Arbitrary Cut Plane");
                    ui.add_space(6.0);
                    ui.label(RichText::new("Keyboard Shortcuts").strong());
                    ui.label("• Cmd+O: Open SEG-Y  |  Cmd+E: Export PNG  |  Esc: Clear trace");
                    ui.label("• Click trace in 2D: Open horizontal 1D trace + FFT (Amp & Phase)");
                    ui.label("• Cmd+\\ or Shift+F11: Toggle Project Objects panel");
                    if ui.button("Close").clicked() {
                        self.show_shortcuts = false;
                    }
                });
        }

        // Bottom Status Bar (matches SeiSee / g-Viewer status bar)
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(22.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(244, 246, 249))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(218, 222, 230)))
                    .inner_margin(egui::Margin::symmetric(10.0, 2.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(&self.status_msg).size(11.0).color(Color32::from_rgb(70, 78, 92)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Trc= —   T= —   Amp= —")
                                .size(11.0)
                                .color(Color32::from_rgb(100, 108, 122)),
                        );
                    });
                });
            });

        // Central Workspace
        let mut trace_windows: Vec<(usize, String, Slice2D)> = Vec::new();
        let mut sync_2d_src: Option<(f32, f32, Vec2)> = None;
        let mut sync_3d_src: Option<(f32, f32, f32, Vec2)> = None;
        let mut link_slice_src: Option<(SliceAxis, usize, usize, usize, usize, Cube3DState)> = None;
        let mut close_win_idx: Option<usize> = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::from_rgb(240, 242, 246)))
            .show(ctx, |ui| {
                match self.mode {
                    WorkspaceMode::Headers => {
                        let hdr_vi = self
                            .selected_proj_vol
                            .filter(|&i| i < self.proc_volumes.len())
                            .or_else(|| self.windows.iter().find(|w| w.id == self.active_win_id).and_then(|w| w.first_visible_vol()))
                            .or_else(|| if self.proc_volumes.is_empty() { None } else { Some(0) });
                        if let Some(vi) = hdr_vi {
                            views::render_headers_view(ui, &mut self.proc_volumes[vi], &mut self.headers_selected_trace, &mut self.status_msg);
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.label("No SEG-Y file loaded. Drop a SEG-Y file or use File -> Open SEG-Y.");
                            });
                        }
                    }
                    WorkspaceMode::Mode2D | WorkspaceMode::Mode3D => {
                        let target_kind = if self.mode == WorkspaceMode::Mode2D {
                            WindowKind::View2D
                        } else {
                            WindowKind::View3D
                        };
                        let matching_indices: Vec<usize> = self
                            .windows
                            .iter()
                            .enumerate()
                            .filter(|(_, w)| w.kind == target_kind)
                            .map(|(i, _)| i)
                            .collect();

                        if matching_indices.is_empty() {
                            ui.centered_and_justified(|ui| {
                                ui.label("No windows of this type. Use '+ Add Window' in the top bar.");
                            });
                        } else if matching_indices.len() == 2 {
                            let avail = ui.available_rect_before_wrap();
                            let split_w = 6.0;
                            let left_w = ((avail.width() - split_w) * self.split_same_ratio).clamp(180.0, avail.width() - 180.0 - split_w);
                            let left_rect = Rect::from_min_size(avail.min, Vec2::new(left_w, avail.height()));
                            let div_rect = Rect::from_min_size(Pos2::new(avail.left() + left_w, avail.top()), Vec2::new(split_w, avail.height()));
                            let right_rect = Rect::from_min_size(
                                Pos2::new(avail.left() + left_w + split_w, avail.top()),
                                Vec2::new(avail.width() - left_w - split_w, avail.height()),
                            );
                            let div_resp = ui.interact(div_rect, ui.id().with("split_same_divider"), egui::Sense::drag());
                            if div_resp.hovered() || div_resp.dragged() {
                                ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                            }
                            if div_resp.dragged() {
                                self.split_same_ratio = ((self.split_same_ratio * avail.width() + div_resp.drag_delta().x) / avail.width()).clamp(0.2, 0.8);
                            }
                            ui.painter().rect_filled(
                                div_rect,
                                0.0,
                                if div_resp.hovered() || div_resp.dragged() {
                                    Color32::from_rgb(180, 195, 215)
                                } else {
                                    Color32::from_rgb(222, 226, 234)
                                },
                            );
                            for (r, wi) in [(left_rect, matching_indices[0]), (right_rect, matching_indices[1])] {
                                let can_close = self.windows.len() > 1;
                                let mut close_req = false;
                                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(r), |ui| {
                                    Self::render_viewport_window(
                                        ui,
                                        &mut self.windows[wi],
                                        &self.proc_volumes,
                                        &mut self.active_win_id,
                                        self.cmap,
                                        self.clip_pct,
                                        can_close,
                                        &mut close_req,
                                        &mut trace_windows,
                                        &mut sync_2d_src,
                                        &mut sync_3d_src,
                                        &mut link_slice_src,
                                        &mut self.confirm_remove_win_obj,
                                        &dropped_os_files,
                                        &mut os_drop_target_win,
                                    );
                                });
                                if close_req {
                                    close_win_idx = Some(wi);
                                }
                            }
                        } else {
                            let avail = ui.available_rect_before_wrap();
                            let count = matching_indices.len();
                            let pane_w = (avail.width() - (count as f32 - 1.0) * 4.0) / count as f32;
                            for (slot, &wi) in matching_indices.iter().enumerate() {
                                let r = Rect::from_min_size(
                                    Pos2::new(avail.left() + slot as f32 * (pane_w + 4.0), avail.top()),
                                    Vec2::new(pane_w, avail.height()),
                                );
                                let can_close = self.windows.len() > 1;
                                let mut close_req = false;
                                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(r), |ui| {
                                    Self::render_viewport_window(
                                        ui,
                                        &mut self.windows[wi],
                                        &self.proc_volumes,
                                        &mut self.active_win_id,
                                        self.cmap,
                                        self.clip_pct,
                                        can_close,
                                        &mut close_req,
                                        &mut trace_windows,
                                        &mut sync_2d_src,
                                        &mut sync_3d_src,
                                        &mut link_slice_src,
                                        &mut self.confirm_remove_win_obj,
                                        &dropped_os_files,
                                        &mut os_drop_target_win,
                                    );
                                });
                                if close_req {
                                    close_win_idx = Some(wi);
                                }
                            }
                        }
                    }
                    WorkspaceMode::Mode2D3D => {
                        let avail = ui.available_rect_before_wrap();
                        let split_w = 6.0;
                        let left_w = ((avail.width() - split_w) * self.split_ratio).clamp(180.0, avail.width() - 180.0 - split_w);
                        let left_rect = Rect::from_min_size(avail.min, Vec2::new(left_w, avail.height()));
                        let div_rect = Rect::from_min_size(Pos2::new(avail.left() + left_w, avail.top()), Vec2::new(split_w, avail.height()));
                        let right_rect = Rect::from_min_size(
                            Pos2::new(avail.left() + left_w + split_w, avail.top()),
                            Vec2::new(avail.width() - left_w - split_w, avail.height()),
                        );

                        let div_resp = ui.interact(div_rect, ui.id().with("split_divider"), egui::Sense::drag());
                        if div_resp.hovered() || div_resp.dragged() {
                            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                        }
                        if div_resp.dragged() {
                            self.split_ratio = ((self.split_ratio * avail.width() + div_resp.drag_delta().x) / avail.width()).clamp(0.2, 0.8);
                        }
                        ui.painter().rect_filled(
                            div_rect,
                            0.0,
                            if div_resp.hovered() || div_resp.dragged() {
                                Color32::from_rgb(180, 195, 215)
                            } else {
                                Color32::from_rgb(222, 226, 234)
                            },
                        );

                        if let Some(wi2d) = self.windows.iter().position(|w| w.kind == WindowKind::View2D) {
                            let can_close = self.windows.len() > 1;
                            let mut close_req = false;
                            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left_rect), |ui| {
                                Self::render_viewport_window(
                                    ui,
                                    &mut self.windows[wi2d],
                                    &self.proc_volumes,
                                    &mut self.active_win_id,
                                    self.cmap,
                                    self.clip_pct,
                                    can_close,
                                    &mut close_req,
                                    &mut trace_windows,
                                    &mut sync_2d_src,
                                    &mut sync_3d_src,
                                    &mut link_slice_src,
                                    &mut self.confirm_remove_win_obj,
                                    &dropped_os_files,
                                    &mut os_drop_target_win,
                                );
                            });
                            if close_req {
                                close_win_idx = Some(wi2d);
                            }
                        }

                        if let Some(wi3d) = self.windows.iter().position(|w| w.kind == WindowKind::View3D) {
                            let can_close = self.windows.len() > 1;
                            let mut close_req = false;
                            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                                Self::render_viewport_window(
                                    ui,
                                    &mut self.windows[wi3d],
                                    &self.proc_volumes,
                                    &mut self.active_win_id,
                                    self.cmap,
                                    self.clip_pct,
                                    can_close,
                                    &mut close_req,
                                    &mut trace_windows,
                                    &mut sync_2d_src,
                                    &mut sync_3d_src,
                                    &mut link_slice_src,
                                    &mut self.confirm_remove_win_obj,
                                    &dropped_os_files,
                                    &mut os_drop_target_win,
                                );
                            });
                            if close_req {
                                close_win_idx = Some(wi3d);
                            }
                        }
                    }
                }
            });

        if let Some(ci) = close_win_idx {
            self.windows.remove(ci);
            if !self.windows.iter().any(|w| w.id == self.active_win_id) {
                if let Some(first) = self.windows.first() {
                    self.active_win_id = first.id;
                }
            }
        }

        // Load any OS-dropped SEG-Y files
        for p in dropped_os_files {
            self.load_segy_path(&p, os_drop_target_win);
        }

        // Apply Linked Windows Sync (zoom, camera, and slice)
        if let Some((zx, zy, pan)) = sync_2d_src {
            for w in &mut self.windows {
                if w.linked {
                    w.state_2d.zoom_x = zx;
                    w.state_2d.zoom_y = zy;
                    w.state_2d.pan = pan;
                    w.state_3d.zoom = (zx * 1.15).clamp(0.45, 4.0);
                }
            }
        }
        if let Some((yaw, pitch, zoom, pan)) = sync_3d_src {
            for w in &mut self.windows {
                if w.linked {
                    w.state_3d.yaw_deg = yaw;
                    w.state_3d.pitch_deg = pitch;
                    w.state_3d.zoom = zoom;
                    w.state_3d.pan = pan;
                    let z = (zoom / 1.15).clamp(0.4, 16.0);
                    w.state_2d.zoom_x = z;
                    w.state_2d.zoom_y = z;
                }
            }
        }
        if let Some((ax, il, xl, tm, st, c3d)) = link_slice_src {
            for w in &mut self.windows {
                if w.linked {
                    w.slice_axis = ax;
                    w.inline_idx = il;
                    w.xline_idx = xl;
                    w.time_idx = tm;
                    w.slice_step = st;
                    w.state_3d.show_inline = c3d.show_inline;
                    w.state_3d.show_xline = c3d.show_xline;
                    w.state_3d.show_time = c3d.show_time;
                    w.state_3d.cutaway_mode = c3d.cutaway_mode;
                    w.state_3d.show_box = c3d.show_box;
                    w.state_3d.show_cut = c3d.show_cut;
                    w.state_3d.cut_az_deg = c3d.cut_az_deg;
                    w.state_3d.cut_dip_deg = c3d.cut_dip_deg;
                    w.state_3d.cut_offset = c3d.cut_offset;
                    w.state_2d.invalidate_texture();
                }
            }
        }

        // Confirmation dialog for removing an object from Window Objects
        if let Some((wid, item_idx, obj_name)) = self.confirm_remove_win_obj.clone() {
            let mut keep_open = true;
            egui::Window::new("Confirm Remove")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut keep_open)
                .show(ctx, |ui| {
                    ui.label(format!("Remove \"{obj_name}\" from Window №{wid}?"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Remove").clicked() {
                            if let Some(w) = self.windows.iter_mut().find(|w| w.id == wid) {
                                if item_idx < w.items.len() {
                                    w.items.remove(item_idx);
                                    w.state_2d.invalidate_texture();
                                }
                            }
                            self.confirm_remove_win_obj = None;
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm_remove_win_obj = None;
                        }
                    });
                });
            if !keep_open {
                self.confirm_remove_win_obj = None;
            }
        }

        // Open 1D Trace Windows for any selected traces
        for (wid, vname, slice) in trace_windows {
            if let Some(w) = self.windows.iter_mut().find(|w| w.id == wid) {
                Self::draw_1d_trace_window(
                    ctx,
                    wid,
                    &vname,
                    &slice,
                    &mut w.state_2d.selected_col,
                    &mut w.state_2d.trace_1d,
                );
            }
        }
        // Draw drag ghost & clear drag_vol_idx AFTER all viewports had a chance to handle drop
        if let Some(drag_idx) = ctx.memory(|m| m.data.get_temp::<usize>(egui::Id::new("drag_vol_idx"))) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()).or(i.pointer.latest_pos())) {
                if let Some(v) = self.proc_volumes.get(drag_idx) {
                    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("drag_ghost")));
                    let g = painter.layout_no_wrap(v.name.clone(), FontId::proportional(11.5), Color32::WHITE);
                    let r = Rect::from_min_size(pos + Vec2::new(12.0, 12.0), g.size() + Vec2::new(12.0, 6.0));
                    painter.rect_filled(r, 4.0, Color32::from_rgb(0, 100, 190));
                    painter.galley(r.min + Vec2::new(6.0, 3.0), g, Color32::WHITE);
                }
            }
            if ctx.input(|i| i.pointer.any_released()) {
                ctx.memory_mut(|m| m.data.remove::<usize>(egui::Id::new("drag_vol_idx")));
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot_path: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--export-demo" && i + 1 < args.len() {
            let demo = SeismicVolume::generate_demo_cube();
            if let Err(e) = demo.save_to_file(std::path::Path::new(&args[i + 1])) {
                eprintln!("Failed to export demo SEG-Y: {e}");
                std::process::exit(1);
            }
            return Ok(());
        } else if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }

    let is_shot = screenshot_path.is_some();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 900.0])
        .with_drag_and_drop(true)
        .with_title("ViscopuppyViewer");

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    if is_shot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    #[cfg(target_os = "macos")]
    if is_shot {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }));
    }

    eframe::run_native(
        "ViscopuppyViewer",
        options,
        Box::new(move |cc| Ok(Box::new(GViewerApp::new(cc, screenshot_path)))),
    )
}
