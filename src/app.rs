use crate::automation::{AutomationAction, AutomationRunner, AutomationStateView};
use crate::cache::CacheManager;
use crate::cloud::{
    browse_remote_dir, build_object_store, discover_remote_folder, parse_remote_uri,
    CloudAuthConfig, ObjectStoreByteStore, RemoteBrowserEntry, RemoteFormatHint, RemoteScheme,
};
use crate::config::{
    AppConfig, FolderConfig, SavedSeries4D, SavedWindow, SavedWindowObject, SavedWorkspace,
};
use crate::cube3d::{render_cube_3d, Cube3DSlices, Cube3DState};
use crate::derived::{DiffMetric, LazyDerivedSource};
use crate::dsp::{apply_bandpass, apply_rms_agc, compute_trace_fft, BlendMode, ClipMode, Colormap};
use crate::i18n::{self, tr, Language};
use eframe::egui::{self, Color32, FontId, Key, Pos2, Rect, RichText, Stroke, Vec2};
use futures::stream::{self, StreamExt};
use crate::profiles::{
    delete_profile_secret, load_profile_secret, store_profile_secret, ConnectionProfile,
    ProfileKind, ProfileStore,
};
use crate::segy::{
    Endian, HeaderPlotField, SegyReadSettings, SeismicVolume, Slice2D, SliceAxis, TraceHeader,
};
use crate::segy_ooc::SegyOutOfCoreSource;
use crate::seismic2d::{render_seismic_2d, LayerRenderInput, Seismic2DState, Trace1DState};
use crate::series4d::Series4D;
use crate::sftp::{
    browse_sftp_dir, discover_sftp_folder, parse_ssh_command_line, parse_ssh_config_hosts,
    SftpAuthConfig, SftpByteStore, SftpSession,
};
use std::collections::{hash_map::DefaultHasher, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use crate::storage::{
    DatasetKind, GeometryStatus, IndexJobHandle, LocalIoMode, NetworkTelemetry, OpenFolderJobHandle,
    SliceRequestKey, SliceScheduler, SliceSlotId,
};
use crate::views;
use crate::zarr_ooc::ZarrMdioSource;

fn is_symlink_path(p: &std::path::Path) -> bool {
    std::fs::symlink_metadata(p)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

fn is_zarr_or_mdio_dir(p: &std::path::Path) -> bool {
    p.is_dir()
        && (p.join("zarr.json").exists() || p.join(".zgroup").exists() || p.join(".zarray").exists())
}

fn has_segy_ext(p: &std::path::Path) -> bool {
    p.extension()
        .and_then(|s| s.to_str())
        .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "sgy" | "segy"))
        .unwrap_or(false)
}

fn is_segy_file_or_link(p: &std::path::Path) -> bool {
    let Ok(meta) = std::fs::metadata(p) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    if has_segy_ext(p) {
        return true;
    }
    std::fs::canonicalize(p)
        .map(|canon| has_segy_ext(&canon))
        .unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemotePaletteStep {
    Connect,
    Configure(ProfileKind),
    BrowseFolder(ProfileKind),
}

#[derive(Clone, Debug)]
struct RemotePaletteState {
    open: bool,
    step: RemotePaletteStep,
    search: String,
    ssh_cmd_input: String,
}

impl Default for RemotePaletteState {
    fn default() -> Self {
        Self {
            open: false,
            step: RemotePaletteStep::Connect,
            search: String::new(),
            ssh_cmd_input: String::new(),
        }
    }
}

/// Configurable URL for online documentation (Help -> Documentation).
pub const DOCS_URL: &str =
    "https://sultanovmuratfff-glitch.github.io/simple-seismic-viewer/";

#[cfg(target_os = "macos")]
struct MacMenuBar {
    menu: muda::Menu,
    language: Language,
    initialized: bool,
    open_folder_id: muda::MenuId,
    connect_remote_id: muda::MenuId,
    close_remote_id: muda::MenuId,
    reset_config_id: muda::MenuId,
    cmap_rwb_id: muda::MenuId,
    cmap_bwr_id: muda::MenuId,
    cmap_gray_id: muda::MenuId,
    cmap_classic_id: muda::MenuId,
    cmap_turbo_id: muda::MenuId,
    cmap_jet_id: muda::MenuId,
    cmap_viridis_id: muda::MenuId,
    cmap_inferno_id: muda::MenuId,
    cmap_plasma_id: muda::MenuId,
    op_hdr_id: muda::MenuId,
    op_wiggle_id: muda::MenuId,
    op_color_id: muda::MenuId,
    op_timelines_id: muda::MenuId,
    op_polarity_id: muda::MenuId,
    op_cube_box_id: muda::MenuId,
    op_cutaway_id: muda::MenuId,
    op_cut_plane_id: muda::MenuId,
    lang_ids: Vec<(muda::MenuId, Language)>,
    diff_id: muda::MenuId,
    anim_4d_id: muda::MenuId,
    cache_id: muda::MenuId,
    help_id: muda::MenuId,
}

#[cfg(target_os = "macos")]
impl MacMenuBar {
    fn new(language: Language) -> Self {
        use muda::accelerator::{Accelerator, Code, Modifiers};
        let menu = muda::Menu::new();

        let app_menu = muda::Submenu::new(tr("Simple Seismic Viewer"), true);
        let _ = app_menu.append(&muda::PredefinedMenuItem::about(
            Some(tr("About Simple Seismic Viewer")),
            None,
        ));
        let _ = app_menu.append(&muda::PredefinedMenuItem::separator());
        let _ = app_menu.append(&muda::PredefinedMenuItem::quit(Some(
            tr("Quit Simple Seismic Viewer"),
        )));

        let file_menu = muda::Submenu::new(tr("File"), true);
        let open_folder_item = muda::MenuItem::new(
            tr("Open Local Folder..."),
            true,
            Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)),
        );
        let connect_remote_item = muda::MenuItem::new(
            tr("Connect to Remote..."),
            true,
            Some(Accelerator::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyO)),
        );
        let close_remote_item = muda::MenuItem::new(tr("Close Remote Connection"), true, None);
        let _ = file_menu.append_items(&[
            &open_folder_item,
            &connect_remote_item,
            &close_remote_item,
        ]);

        let view_menu = muda::Submenu::new(tr("View"), true);
        let reset_config_item = muda::MenuItem::new(tr("Reset Saved Settings..."), true, None);

        let lang_sub = muda::Submenu::new(tr("Language"), true);
        let mut lang_ids = Vec::with_capacity(Language::ALL.len());
        for lang in Language::ALL {
            let item = muda::MenuItem::new(lang.native_name(), true, None);
            let _ = lang_sub.append(&item);
            lang_ids.push((item.id().clone(), lang));
        }

        let ops_sub = muda::Submenu::new(tr("Operations"), true);
        let cmap_rwb = muda::MenuItem::new(tr("Colormap: Red-White-Blue"), true, None);
        let cmap_bwr = muda::MenuItem::new(tr("Colormap: Blue-White-Red"), true, None);
        let cmap_gray = muda::MenuItem::new(tr("Colormap: Grayscale"), true, None);
        let cmap_classic = muda::MenuItem::new(tr("Colormap: Seismic Classic"), true, None);
        let cmap_turbo = muda::MenuItem::new(tr("Colormap: Turbo"), true, None);
        let cmap_jet = muda::MenuItem::new(tr("Colormap: Jet"), true, None);
        let cmap_viridis = muda::MenuItem::new(tr("Colormap: Viridis"), true, None);
        let cmap_inferno = muda::MenuItem::new(tr("Colormap: Inferno"), true, None);
        let cmap_plasma = muda::MenuItem::new(tr("Colormap: Plasma"), true, None);
        let op_hdr = muda::MenuItem::new(tr("Toggle Header Plot"), true, None);
        let op_wiggle = muda::MenuItem::new(tr("Toggle Wiggle (W)"), true, None);
        let op_color = muda::MenuItem::new(tr("Toggle Color"), true, None);
        let op_timelines = muda::MenuItem::new(tr("Toggle Z-Lines"), true, None);
        let op_polarity = muda::MenuItem::new(tr("Toggle Reversed Polarity"), true, None);
        let op_cube_box = muda::MenuItem::new(tr("Toggle 3D Cube Box"), true, None);
        let op_cutaway = muda::MenuItem::new(tr("Toggle 3D Cutaway"), true, None);
        let op_cut_plane = muda::MenuItem::new(tr("Toggle 3D Cut Plane"), true, None);
        let _ = ops_sub.append_items(&[
            &cmap_rwb,
            &cmap_bwr,
            &cmap_gray,
            &cmap_classic,
            &cmap_turbo,
            &cmap_jet,
            &cmap_viridis,
            &cmap_inferno,
            &cmap_plasma,
            &muda::PredefinedMenuItem::separator(),
            &op_hdr,
            &op_wiggle,
            &op_color,
            &op_timelines,
            &op_polarity,
            &muda::PredefinedMenuItem::separator(),
            &op_cube_box,
            &op_cutaway,
            &op_cut_plane,
        ]);
        let _ = view_menu.append_items(&[
            &ops_sub,
            &lang_sub,
            &muda::PredefinedMenuItem::separator(),
            &reset_config_item,
        ]);

        let tools_menu = muda::Submenu::new(tr("Tools"), true);
        let anim_4d_item = muda::MenuItem::new(tr("4D Animation..."), true, None);
        let diff_item = muda::MenuItem::new(tr("Difference / Norm..."), true, None);
        let cache_item = muda::MenuItem::new(tr("Cache & Storage..."), true, None);
        let _ = tools_menu.append_items(&[
            &anim_4d_item,
            &diff_item,
            &muda::PredefinedMenuItem::separator(),
            &cache_item,
        ]);

        let help_menu = muda::Submenu::new(tr("Help"), true);
        let help_item = muda::MenuItem::new(tr("Documentation"), true, None);
        let _ = help_menu.append_items(&[&help_item]);

        let _ = menu.append_items(&[&app_menu, &file_menu, &view_menu, &tools_menu, &help_menu]);

        Self {
            menu,
            language,
            initialized: false,
            open_folder_id: open_folder_item.id().clone(),
            connect_remote_id: connect_remote_item.id().clone(),
            close_remote_id: close_remote_item.id().clone(),
            reset_config_id: reset_config_item.id().clone(),
            cmap_rwb_id: cmap_rwb.id().clone(),
            cmap_bwr_id: cmap_bwr.id().clone(),
            cmap_gray_id: cmap_gray.id().clone(),
            cmap_classic_id: cmap_classic.id().clone(),
            cmap_turbo_id: cmap_turbo.id().clone(),
            cmap_jet_id: cmap_jet.id().clone(),
            cmap_viridis_id: cmap_viridis.id().clone(),
            cmap_inferno_id: cmap_inferno.id().clone(),
            cmap_plasma_id: cmap_plasma.id().clone(),
            op_hdr_id: op_hdr.id().clone(),
            op_wiggle_id: op_wiggle.id().clone(),
            op_color_id: op_color.id().clone(),
            op_timelines_id: op_timelines.id().clone(),
            op_polarity_id: op_polarity.id().clone(),
            op_cube_box_id: op_cube_box.id().clone(),
            op_cutaway_id: op_cutaway.id().clone(),
            op_cut_plane_id: op_cut_plane.id().clone(),
            lang_ids,
            diff_id: diff_item.id().clone(),
            anim_4d_id: anim_4d_item.id().clone(),
            cache_id: cache_item.id().clone(),
            help_id: help_item.id().clone(),
        }
    }
}

const WORKSPACE_DOT_COLORS: [Color32; 15] = [
    Color32::from_rgb(33, 150, 243),  // 1: Blue
    Color32::from_rgb(76, 175, 80),   // 2: Green
    Color32::from_rgb(255, 152, 0),   // 3: Orange
    Color32::from_rgb(156, 39, 176),  // 4: Purple
    Color32::from_rgb(244, 67, 54),   // 5: Red
    Color32::from_rgb(0, 188, 212),   // 6: Cyan
    Color32::from_rgb(233, 30, 99),   // 7: Pink
    Color32::from_rgb(121, 85, 72),   // 8: Brown
    Color32::from_rgb(63, 81, 181),   // 9: Indigo
    Color32::from_rgb(0, 150, 136),   // 10: Teal
    Color32::from_rgb(205, 220, 57),  // 11: Lime
    Color32::from_rgb(255, 87, 34),   // 12: Deep Orange
    Color32::from_rgb(103, 58, 183),  // 13: Deep Purple
    Color32::from_rgb(3, 169, 244),   // 14: Light Blue
    Color32::from_rgb(96, 125, 139),  // 15: Blue Grey
];

#[derive(Clone, Copy)]
struct ThemePalette {
    rail_bg: Color32,
    sidebar_bg: Color32,
    workspace_bg: Color32,
    win_hdr_bg: Color32,
    subpanel_bg: Color32,
    canvas_bg: Color32,
    border: Color32,
    text_primary: Color32,
    text_muted: Color32,
    btn_bg: Color32,
    active_bg: Color32,
    active_fg: Color32,
}

impl ThemePalette {
    fn light() -> Self {
        Self {
            rail_bg: Color32::WHITE,
            sidebar_bg: Color32::from_rgb(249, 250, 252),
            workspace_bg: Color32::from_rgb(239, 242, 246),
            win_hdr_bg: Color32::from_rgb(245, 247, 250),
            subpanel_bg: Color32::from_rgb(244, 246, 249),
            canvas_bg: Color32::WHITE,
            border: Color32::from_rgb(214, 220, 229),
            text_primary: Color32::from_rgb(42, 49, 61),
            text_muted: Color32::from_rgb(98, 108, 124),
            btn_bg: Color32::from_rgb(230, 235, 242),
            active_bg: Color32::from_rgb(220, 232, 248),
            active_fg: Color32::from_rgb(0, 82, 164),
        }
    }
}

/// Uniform height for viewport header toolbar controls.
const TOOLBAR_CTRL_H: f32 = 22.0;

/// Paint an `egui_phosphor` glyph centered inside `rect`.
fn paint_icon(painter: &egui::Painter, rect: Rect, glyph: &str, size: f32, color: Color32) {
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(size),
        color,
    );
}

/// Allocate and paint a compact rounded icon button with hover background.
fn icon_btn(
    ui: &mut egui::Ui,
    size: Vec2,
    glyph: &str,
    icon_size: f32,
    bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    tooltip: &str,
) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let fill = if resp.hovered() { hover_bg } else { bg };
    ui.painter().rect_filled(r, 3.0, fill);
    paint_icon(ui.painter(), r, glyph, icon_size, fg);
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WorkspaceMode {
    Workspace(usize),
    Headers,
}

#[derive(Clone)]
struct WindowObject {
    vol_idx: usize,
    series_name: Option<String>,
    visible: bool,
    gain: f32,
    clip_mode: ClipMode,
    clip_percentile: f32,
    clip_min: f32,
    clip_max: f32,
    agc_enabled: bool,
    agc_win_ms: f32,
    cmap: Colormap,
    show_color: bool,
    show_wiggle: bool,
    reversed_polarity: bool,
}

#[derive(Clone)]
struct Scrubber4DState {
    frame_idx: usize,
    playing: bool,
    fps: f32,
    loop_play: bool,
    live_follow: bool,
    last_tick: std::time::Instant,
}

impl Default for Scrubber4DState {
    fn default() -> Self {
        Self {
            frame_idx: 0,
            playing: false,
            fps: 4.0,
            loop_play: true,
            live_follow: true,
            last_tick: std::time::Instant::now(),
        }
    }
}

type Cached3DSliceEntry = (usize, f32, f32, f32, Arc<Slice2D>);

struct ViewportWindow {
    id: usize,
    title: Option<String>,
    comment: Option<String>,
    clip_group: Option<u32>,
    render_3d: bool,
    items: Vec<WindowObject>,
    show_subpanel: bool,
    subpanel_w: f32,
    linked: bool,
    slice_axis: SliceAxis,
    inline_idx: usize,
    xline_idx: usize,
    time_idx: usize,
    slice_step: usize,
    cmap: Colormap,
    state_2d: Seismic2DState,
    state_3d: Cube3DState,
    scrubber_4d: Scrubber4DState,
    cached_slices: HashMap<usize, (u64, Slice2D)>,
    last_valid_slices: HashMap<usize, Slice2D>,
    last_valid_3d_slices: HashMap<(u64, u64, u8), Cached3DSliceEntry>,
}

impl ViewportWindow {
    fn new(id: usize) -> Self {
        Self {
            id,
            title: None,
            comment: None,
            clip_group: None,
            render_3d: false,
            items: Vec::new(),
            show_subpanel: true,
            subpanel_w: 175.0,
            linked: false,
            slice_axis: SliceAxis::Inline,
            inline_idx: 0,
            xline_idx: 0,
            time_idx: 0,
            slice_step: 5,
            cmap: Colormap::RedWhiteBlue,
            state_2d: Seismic2DState::default(),
            state_3d: Cube3DState::default(),
            scrubber_4d: Scrubber4DState::default(),
            cached_slices: HashMap::new(),
            last_valid_slices: HashMap::new(),
            last_valid_3d_slices: HashMap::new(),
        }
    }

    fn first_visible_vol(&self) -> Option<usize> {
        self.items.iter().find(|it| it.visible).map(|it| it.vol_idx)
    }

    fn add_volume(&mut self, vol_idx: usize) {
        if !self.items.iter().any(|it| it.series_name.is_none() && it.vol_idx == vol_idx) {
            self.items.push(WindowObject {
                vol_idx,
                series_name: None,
                visible: true,
                gain: 1.0,
                clip_mode: ClipMode::SymmetricPercentile,
                clip_percentile: 99.0,
                clip_min: -1.0,
                clip_max: 1.0,
                agc_enabled: false,
                agc_win_ms: 200.0,
                cmap: Colormap::RedWhiteBlue,
                show_color: true,
                show_wiggle: false,
                reversed_polarity: false,
            });
            self.state_2d.invalidate_texture();
        }
    }

    fn add_series(&mut self, series: &Series4D, vols: &[SeismicVolume]) {
        if series.frames.is_empty() {
            return;
        }
        if !self.items.iter().any(|it| it.series_name.as_deref() == Some(series.name.as_str())) {
            let vidx = series.frames[0];
            let non_neg = vols.get(vidx).map(|v| v.min_amp >= 0.0).unwrap_or(false);
            self.items.push(WindowObject {
                vol_idx: vidx,
                series_name: Some(series.name.clone()),
                visible: true,
                gain: 1.0,
                clip_mode: if non_neg {
                    ClipMode::AsymmetricPercentile
                } else {
                    ClipMode::SymmetricPercentile
                },
                clip_percentile: 99.0,
                clip_min: -1.0,
                clip_max: 1.0,
                agc_enabled: false,
                agc_win_ms: 200.0,
                cmap: if non_neg { Colormap::Turbo } else { Colormap::RedWhiteBlue },
                show_color: true,
                show_wiggle: false,
                reversed_polarity: false,
            });
            self.scrubber_4d.frame_idx = 0;
            self.scrubber_4d.last_tick = std::time::Instant::now();
            self.state_2d.invalidate_texture();
        }
    }
}

struct WorkspaceTab {
    name: Option<String>,
    rows: usize,
    cols: usize,
    col_weights: Vec<f32>,
    row_weights: Vec<f32>,
    windows: Vec<ViewportWindow>,
}

impl WorkspaceTab {
    fn new(next_win_id: &mut usize) -> Self {
        let id = *next_win_id;
        *next_win_id += 1;
        Self {
            name: None,
            rows: 1,
            cols: 1,
            col_weights: vec![1.0],
            row_weights: vec![1.0],
            windows: vec![ViewportWindow::new(id)],
        }
    }

    fn ensure_grid(&mut self, next_win_id: &mut usize) {
        self.rows = self.rows.clamp(1, 20);
        self.cols = self.cols.clamp(1, 20);
        if self.col_weights.len() != self.cols {
            self.col_weights.resize(self.cols, 1.0);
        }
        if self.row_weights.len() != self.rows {
            self.row_weights.resize(self.rows, 1.0);
        }
        let needed = self.rows * self.cols;
        while self.windows.len() < needed {
            let id = *next_win_id;
            *next_win_id += 1;
            self.windows.push(ViewportWindow::new(id));
        }
        if self.windows.len() > needed {
            self.windows.truncate(needed);
        }
    }
}

pub struct GViewerApp {
    volumes: Vec<SeismicVolume>,
    cache_manager: Arc<CacheManager>,
    network_telemetry: Arc<NetworkTelemetry>,
    scheduler: SliceScheduler,
    egui_ctx: egui::Context,
    local_io_mode: LocalIoMode,
    ram_budget_mb: usize,
    disk_budget_mb: u64,
    show_cache_window: bool,
    remote_palette: RemotePaletteState,
    remote_s3_cfg: CloudAuthConfig,
    remote_gcs_cfg: CloudAuthConfig,
    remote_http_cfg: CloudAuthConfig,
    remote_sftp_cfg: SftpAuthConfig,
    remote_error: Option<String>,
    watched_remote_cfg: Option<CloudAuthConfig>,
    watched_sftp_cfg: Option<SftpAuthConfig>,
    watched_remote_uri: Option<String>,
    last_remote_scan: std::time::Instant,
    profile_store: ProfileStore,
    profile_save_name: String,
    ssh_config_hosts: Vec<String>,
    remote_browser_uri: String,
    remote_browser_entries: Vec<RemoteBrowserEntry>,
    remote_browser_loading: bool,
    remote_browser_error: Option<String>,
    remote_browser_job: Option<Arc<Mutex<Option<Result<Vec<RemoteBrowserEntry>, String>>>>>,
    nd_filter_vol_idx: Option<usize>,
    open_jobs: Vec<(String, bool, OpenFolderJobHandle)>,
    index_jobs: HashMap<u64, IndexJobHandle>,
    series_4d: Vec<Series4D>,
    file_mtimes: HashMap<PathBuf, std::time::SystemTime>,
    data_gen: u64,
    selected_proj_vol: Option<usize>,
    mode: WorkspaceMode,
    active_workspace: usize,
    workspaces: Vec<WorkspaceTab>,
    app_config: AppConfig,
    language: Language,
    last_config_save: std::time::Instant,
    show_sidebar: bool,
    sidebar_width: f32,
    search_query: String,

    cmap: Colormap,
    clip_pct: f32,

    bp_enabled: bool,
    bp_freqs: [f32; 4],
    resample_dt: f32,

    active_win_id: usize,
    next_win_id: usize,
    watched_folder: Option<PathBuf>,
    last_folder_scan: std::time::Instant,

    show_diff_window: bool,
    diff_metric: DiffMetric,
    diff_a: usize,
    diff_b: usize,
    diff_name: String,

    show_anim_builder: bool,
    anim_builder_name: String,
    anim_builder_frames: Vec<String>,
    anim_builder_editing: Option<String>,
    anim_builder_search: String,

    config_warning: Option<String>,
    last_saved_config_text: String,

    headers_selected_trace: Option<usize>,
    headers_page: usize,
    headers_cached_trace: Option<(u64, usize, TraceHeader, Vec<f32>)>,
    segy_settings_by_file: HashMap<String, SegyReadSettings>,
    segy_settings_folder_default: Option<SegyReadSettings>,
    segy_editor_state: Option<views::SegySettingsEditorState>,
    dismissed_detect_banners: HashSet<u64>,
    confirm_remove_win_obj: Option<(usize, usize, String)>,
    show_about: bool,
    confirm_reset_config: bool,
    status_msg: String,

    screenshot_path: Option<PathBuf>,
    frame_count: u32,
    screenshot_requested: bool,
    headless_mode: bool,
    config_dir_override: Option<PathBuf>,
    headless_secrets: HashMap<String, String>,
    automation: Option<AutomationRunner>,
    automation_exit_code: Arc<AtomicI32>,

    #[cfg(target_os = "macos")]
    mac_menu: Option<MacMenuBar>,
}

fn process_slice_for_display(
    raw: &Slice2D,
    bp_enabled: bool,
    bp_freqs: [f32; 4],
    agc_enabled: bool,
    agc_win_ms: f32,
) -> Slice2D {
    let mut slice = raw.clone();
    if bp_enabled && slice.rows >= 4 && !slice.is_time_slice {
        let dt = slice.row_step_ms.max(0.05);
        for tr in slice.data.chunks_exact_mut(slice.rows) {
            apply_bandpass(tr, dt, bp_freqs[0], bp_freqs[1], bp_freqs[2], bp_freqs[3]);
        }
    }
    if agc_enabled && slice.rows > 2 {
        let hw = ((agc_win_ms / 2.0) / slice.row_step_ms.max(0.1))
            .round()
            .max(2.0) as usize;
        for tr in slice.data.chunks_exact_mut(slice.rows) {
            apply_rms_agc(tr, hw);
        }
    }
    slice
}

impl GViewerApp {
    fn apply_theme(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        fonts.font_data.insert(
            "noto_sans".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/fonts/NotoSans-Regular.ttf"
            ))),
        );
        fonts.font_data.insert(
            "noto_sans_sc".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/fonts/NotoSansSC-Regular.otf"
            ))),
        );
        fonts.font_data.insert(
            "noto_sans_jp".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/fonts/NotoSansJP-Regular.otf"
            ))),
        );
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            fam.insert(0, "noto_sans".to_owned());
            fam.push("noto_sans_sc".to_owned());
            fam.push("noto_sans_jp".to_owned());
        }
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            fam.push("noto_sans".to_owned());
            fam.push("noto_sans_sc".to_owned());
            fam.push("noto_sans_jp".to_owned());
        }
        ctx.set_fonts(fonts);

        let mut visuals = egui::Visuals::light();
        let pal = ThemePalette::light();
        visuals.window_fill = pal.sidebar_bg;
        visuals.panel_fill = pal.workspace_bg;
        visuals.extreme_bg_color = pal.canvas_bg;
        visuals.widgets.noninteractive.bg_fill = pal.win_hdr_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
        ctx.set_visuals(visuals);
    }

    fn load_config_checked_from_override(dir_override: Option<&PathBuf>) -> Result<AppConfig, String> {
        if let Some(dir) = dir_override {
            AppConfig::load_checked_from_path(&dir.join("config_v2.txt"))
        } else {
            AppConfig::load_checked()
        }
    }

    fn reload_config_checked(&self) -> Result<AppConfig, String> {
        Self::load_config_checked_from_override(self.config_dir_override.as_ref())
    }

    fn save_config_app(&self) {
        if let Some(ref dir) = self.config_dir_override {
            self.app_config.save_to_path(&dir.join("config_v2.txt"));
        } else {
            self.app_config.save();
        }
    }

    fn load_profiles_from_override(dir_override: Option<&PathBuf>) -> ProfileStore {
        if let Some(dir) = dir_override {
            ProfileStore::load_from_path(&dir.join("profiles.json"))
        } else {
            ProfileStore::load()
        }
    }

    fn save_profiles_app(&self) -> Result<(), String> {
        if let Some(ref dir) = self.config_dir_override {
            self.profile_store.save_to_path(&dir.join("profiles.json"))
        } else {
            self.profile_store.save()
        }
    }

    fn store_secret(&mut self, profile_id: &str, secret: &str) -> Result<(), String> {
        if self.headless_mode {
            self.headless_secrets
                .insert(profile_id.to_string(), secret.to_string());
            Ok(())
        } else {
            store_profile_secret(profile_id, secret)
        }
    }

    fn load_secret(&self, profile_id: &str) -> Option<String> {
        if self.headless_mode {
            self.headless_secrets.get(profile_id).cloned()
        } else {
            load_profile_secret(profile_id)
        }
    }

    fn delete_secret(&mut self, profile_id: &str) {
        if self.headless_mode {
            self.headless_secrets.remove(profile_id);
        } else {
            delete_profile_secret(profile_id);
        }
    }

    pub fn new(
        cc: &eframe::CreationContext<'_>,
        screenshot_path: Option<PathBuf>,
        config_dir_override: Option<PathBuf>,
        automation: Option<AutomationRunner>,
        automation_exit_code: Arc<AtomicI32>,
    ) -> Self {
        Self::new_internal(
            &cc.egui_ctx,
            screenshot_path,
            config_dir_override,
            automation,
            automation_exit_code,
            false,
            true,
        )
    }

    pub fn new_for_test(ctx: &egui::Context, temp_dir: PathBuf) -> Self {
        Self::new_internal(
            ctx,
            None,
            Some(temp_dir),
            None,
            Arc::new(AtomicI32::new(0)),
            true,
            false,
        )
    }

    pub fn new_for_test_with_restore(ctx: &egui::Context, temp_dir: PathBuf) -> Self {
        Self::new_internal(
            ctx,
            None,
            Some(temp_dir),
            None,
            Arc::new(AtomicI32::new(0)),
            true,
            true,
        )
    }

    fn new_internal(
        ctx: &egui::Context,
        screenshot_path: Option<PathBuf>,
        config_dir_override: Option<PathBuf>,
        automation: Option<AutomationRunner>,
        automation_exit_code: Arc<AtomicI32>,
        headless_mode: bool,
        restore_last_folder: bool,
    ) -> Self {
        Self::apply_theme(ctx);

        let (app_config, mut config_warning, last_saved_config_text) =
            match Self::load_config_checked_from_override(config_dir_override.as_ref()) {
                Ok(cfg) => {
                    let serialized = cfg.serialize_to_string();
                    (cfg, None, serialized)
                }
                Err(err) => {
                    let warn = format!(
                        "Configuration integrity check failed:\n{err}\n\nStarted with a fresh default workspace."
                    );
                    (AppConfig::default(), Some(warn), String::new())
                }
            };

        i18n::set_language(app_config.language);

        let mut next_win_id = 1usize;
        let workspaces: Vec<WorkspaceTab> = (0..15).map(|_| WorkspaceTab::new(&mut next_win_id)).collect();
        let profile_store = Self::load_profiles_from_override(config_dir_override.as_ref());
        let cache_manager = if let Some(ref dir) = config_dir_override {
            let cache_dir = dir.join("disk_cache");
            CacheManager::new_with_dirs(1024 * 1024 * 1024, cache_dir, 2 * 1024 * 1024 * 1024)
        } else {
            CacheManager::new_default()
        };
        let has_automation = automation.is_some();
        let last_folder_raw = if restore_last_folder
            && !has_automation
            && screenshot_path.is_none()
            && config_warning.is_none()
        {
            app_config.last_folder.clone()
        } else {
            None
        };
        let restore_remote_uri = last_folder_raw
            .as_ref()
            .filter(|s| AppConfig::is_remote_folder_key(s))
            .map(|s| AppConfig::folder_key_from_uri(s));
        let restore_dir = last_folder_raw
            .as_ref()
            .filter(|s| !AppConfig::is_remote_folder_key(s))
            .map(PathBuf::from)
            .filter(|p| p.is_dir());

        #[cfg(target_os = "macos")]
        let initial_lang = app_config.language;
        let mut app = Self {
            volumes: Vec::new(),
            cache_manager,
            network_telemetry: NetworkTelemetry::new(),
            scheduler: SliceScheduler::new(),
            egui_ctx: ctx.clone(),
            local_io_mode: LocalIoMode::Auto,
            ram_budget_mb: 1024,
            disk_budget_mb: 10240,
            show_cache_window: false,
            remote_palette: RemotePaletteState::default(),
            remote_s3_cfg: CloudAuthConfig::default(),
            remote_gcs_cfg: CloudAuthConfig::default(),
            remote_http_cfg: CloudAuthConfig::default(),
            remote_sftp_cfg: SftpAuthConfig::default(),
            remote_error: None,
            watched_remote_cfg: None,
            watched_sftp_cfg: None,
            watched_remote_uri: None,
            last_remote_scan: std::time::Instant::now(),
            profile_store,
            profile_save_name: String::new(),
            ssh_config_hosts: parse_ssh_config_hosts(None),
            remote_browser_uri: String::new(),
            remote_browser_entries: Vec::new(),
            remote_browser_loading: false,
            remote_browser_error: None,
            remote_browser_job: None,
            nd_filter_vol_idx: None,
            open_jobs: Vec::new(),
            index_jobs: HashMap::new(),
            series_4d: Vec::new(),
            file_mtimes: HashMap::new(),
            data_gen: 0,
            selected_proj_vol: None,
            mode: WorkspaceMode::Workspace(0),
            active_workspace: 0,
            workspaces,
            show_sidebar: app_config.show_sidebar,
            sidebar_width: app_config.sidebar_width,
            language: app_config.language,
            app_config,
            last_config_save: std::time::Instant::now(),
            search_query: String::new(),

            cmap: Colormap::RedWhiteBlue,
            clip_pct: 1.0,

            bp_enabled: false,
            bp_freqs: [8.0, 15.0, 60.0, 80.0],
            resample_dt: 2.0,

            active_win_id: 1,
            next_win_id,
            watched_folder: restore_dir.clone(),
            last_folder_scan: std::time::Instant::now(),

            show_diff_window: false,
            diff_metric: DiffMetric::Raw,
            diff_a: 0,
            diff_b: 1,
            diff_name: "Diff_1".to_string(),

            show_anim_builder: false,
            anim_builder_name: "Anim_1".to_string(),
            anim_builder_frames: Vec::new(),
            anim_builder_editing: None,
            anim_builder_search: String::new(),

            config_warning: config_warning.take(),
            last_saved_config_text,

            headers_selected_trace: None,
            headers_page: 0,
            headers_cached_trace: None,
            segy_settings_by_file: HashMap::new(),
            segy_settings_folder_default: None,
            segy_editor_state: None,
            dismissed_detect_banners: HashSet::new(),
            confirm_remove_win_obj: None,
            show_about: false,
            confirm_reset_config: false,
            status_msg: tr("Open Local Folder or click Remote (Cmd+Shift+O), or drop a folder").to_string(),

            screenshot_path,
            frame_count: 0,
            screenshot_requested: false,
            headless_mode,
            config_dir_override,
            headless_secrets: HashMap::new(),
            automation,
            automation_exit_code,

            #[cfg(target_os = "macos")]
            mac_menu: (!headless_mode).then(|| MacMenuBar::new(initial_lang)),
        };

        if let Some(dir) = restore_dir {
            app.refresh_watched_folder();
            let fkey = AppConfig::folder_key(&dir);
            let label = dir.display().to_string();
            app.restore_folder_config_by_key(&fkey, &label);
        } else if let Some(remote_uri) = restore_remote_uri {
            if let Some(prof) = app.profile_store.find_by_folder_uri(&remote_uri).cloned() {
                app.connect_saved_profile(&prof);
            } else if remote_uri.to_ascii_lowercase().starts_with("sftp://") {
                if let Ok(scfg) = SftpAuthConfig::parse_sftp_uri(&remote_uri) {
                    app.remote_sftp_cfg = scfg.clone();
                    app.start_sftp_folder_open(scfg, true);
                }
            } else {
                let ccfg = CloudAuthConfig {
                    uri: remote_uri,
                    ..Default::default()
                };
                app.start_remote_folder_open(ccfg, true);
            }
        }
        app
    }

    fn active_project_key(&self) -> Option<String> {
        if let Some(ref dir) = self.watched_folder {
            Some(AppConfig::folder_key(dir))
        } else {
            self.watched_remote_uri
                .as_ref()
                .map(|u| AppConfig::folder_key_from_uri(u))
                .filter(|s| !s.is_empty())
        }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn set_language(&mut self, lang: Language) {
        if self.language == lang {
            return;
        }
        self.language = lang;
        self.app_config.language = lang;
        i18n::set_language(lang);
        #[cfg(target_os = "macos")]
        if self.mac_menu.is_some() {
            self.mac_menu = Some(MacMenuBar::new(lang));
        }
        self.save_current_folder_config();
        let text = self.app_config.serialize_to_string();
        if text != self.last_saved_config_text {
            self.save_config_app();
            self.last_saved_config_text = text;
        }
    }

    fn docs_url(&self) -> String {
        format!("{DOCS_URL}{}", self.language.docs_suffix())
    }

    fn active_windows(&self) -> &[ViewportWindow] {
        &self.workspaces[self.active_workspace].windows
    }

    fn active_windows_mut(&mut self) -> &mut Vec<ViewportWindow> {
        &mut self.workspaces[self.active_workspace].windows
    }

    fn save_current_folder_config(&mut self) {
        if self.config_warning.is_some() {
            return;
        }
        self.app_config.language = self.language;
        self.app_config.show_sidebar = self.show_sidebar;
        self.app_config.sidebar_width = self.sidebar_width;
        let proj_key = self.active_project_key();
        self.app_config.last_folder = proj_key.clone();
        if let Some(fkey) = proj_key {
            let mut saved_ws = Vec::with_capacity(self.workspaces.len());
            for ws in &self.workspaces {
                let mut saved_wins = Vec::with_capacity(ws.windows.len());
                for win in &ws.windows {
                    let items = win
                        .items
                        .iter()
                        .filter_map(|it| {
                            self.volumes.get(it.vol_idx).map(|v| SavedWindowObject {
                                file_name: v.name.clone(),
                                series_name: it.series_name.clone(),
                                visible: it.visible,
                                gain: it.gain,
                                custom_clip: it.clip_mode == ClipMode::Manual,
                                clip_mode: it.clip_mode,
                                clip_percentile: it.clip_percentile,
                                clip_min: it.clip_min,
                                clip_max: it.clip_max,
                                agc_enabled: it.agc_enabled,
                                agc_win_ms: it.agc_win_ms,
                                cmap: it.cmap,
                                show_color: it.show_color,
                                show_wiggle: it.show_wiggle,
                                reversed_polarity: it.reversed_polarity,
                            })
                        })
                        .collect();
                    saved_wins.push(SavedWindow {
                        title: win.title.clone(),
                        comment: win.comment.clone(),
                        clip_group: win.clip_group,
                        render_3d: win.render_3d,
                        show_subpanel: win.show_subpanel,
                        subpanel_w: win.subpanel_w,
                        linked: win.linked,
                        slice_axis: win.slice_axis,
                        inline_idx: win.inline_idx,
                        xline_idx: win.xline_idx,
                        time_idx: win.time_idx,
                        slice_step: win.slice_step,
                        zoom_x: win.state_2d.zoom_x,
                        zoom_y: win.state_2d.zoom_y,
                        true_aspect_ratio: win.state_2d.true_aspect_ratio,
                        show_colorbar: win.state_2d.show_colorbar,
                        cmap: win.cmap,
                        show_wiggle: win.state_2d.show_wiggle,
                        show_color: win.state_2d.show_color,
                        show_timelines: win.state_2d.show_timelines,
                        show_header_plot: win.state_2d.show_header_plot,
                        reversed_polarity: win.state_2d.reversed_polarity,
                        blend_mode: win.state_2d.blend_mode,
                        blend_alpha: win.state_2d.blend_alpha,
                        blend_swipe_pos: win.state_2d.blend_swipe_pos,
                        blend_swipe_vertical: win.state_2d.blend_swipe_vertical,
                        blend_checker_cells: win.state_2d.blend_checker_cells,
                        blend_interleave_traces: win.state_2d.blend_interleave_traces,
                        blend_invert: win.state_2d.blend_invert,
                        state_3d: win.state_3d.clone(),
                        items,
                    });
                }
                saved_ws.push(SavedWorkspace {
                    name: ws.name.clone(),
                    rows: ws.rows,
                    cols: ws.cols,
                    col_weights: ws.col_weights.clone(),
                    row_weights: ws.row_weights.clone(),
                    windows: saved_wins,
                });
            }
            let saved_series: Vec<SavedSeries4D> = self
                .series_4d
                .iter()
                .map(|s| SavedSeries4D {
                    name: s.name.clone(),
                    frame_names: s.frame_names.clone(),
                })
                .collect();
            self.app_config.folders.insert(
                fkey,
                FolderConfig {
                    active_workspace: self.active_workspace,
                    series_4d: saved_series,
                    derived_volumes: Vec::new(),
                    workspaces: saved_ws,
                    segy_settings_by_file: self.segy_settings_by_file.clone(),
                    segy_settings_folder_default: self.segy_settings_folder_default,
                },
            );
        }
        let serialized = self.app_config.serialize_to_string();
        if serialized != self.last_saved_config_text {
            self.save_config_app();
            self.last_saved_config_text = serialized;
        }
        self.last_config_save = std::time::Instant::now();
    }

    fn reset_project_and_workspaces(&mut self) {
        self.scheduler.cancel_all();
        for (_, job) in self.index_jobs.drain() {
            job.cancel.cancel();
        }
        self.volumes.clear();
        self.series_4d.clear();
        self.file_mtimes.clear();
        self.selected_proj_vol = None;
        self.headers_selected_trace = None;
        self.headers_page = 0;
        self.headers_cached_trace = None;
        self.segy_settings_by_file.clear();
        self.segy_settings_folder_default = None;
        self.segy_editor_state = None;
        self.dismissed_detect_banners.clear();
        self.confirm_remove_win_obj = None;
        self.anim_builder_frames.clear();
        self.anim_builder_editing = None;
        self.anim_builder_search.clear();
        self.diff_a = 0;
        self.diff_b = 1;
        self.data_gen = self.data_gen.wrapping_add(1);

        self.next_win_id = 1;
        self.workspaces = (0..15).map(|_| WorkspaceTab::new(&mut self.next_win_id)).collect();
        self.active_workspace = 0;
        self.mode = WorkspaceMode::Workspace(0);
        self.active_win_id = 1;
    }

    fn restore_folder_config_by_key(&mut self, fkey: &str, display_label: &str) {
        let Some(fcfg) = self.app_config.folders.get(fkey).cloned() else {
            return;
        };
        if let Err(err) = AppConfig::validate_folder_config(&fcfg) {
            self.app_config.folders.remove(fkey);
            self.reset_project_and_workspaces();
            self.config_warning = Some(format!(
                "Workspace configuration for \"{display_label}\" is corrupted:\n{err}\n\nCreated a fresh default workspace."
            ));
            return;
        }

        self.segy_settings_by_file = fcfg.segy_settings_by_file.clone();
        self.segy_settings_folder_default = fcfg.segy_settings_folder_default;

        self.series_4d = fcfg
            .series_4d
            .iter()
            .map(|s| Series4D::new(s.name.clone(), s.frame_names.clone()))
            .collect();
        self.resolve_series_4d();

        for (wi, sws) in fcfg.workspaces.iter().enumerate().take(15) {
            let ws = &mut self.workspaces[wi];
            ws.name = sws.name.clone();
            ws.rows = sws.rows.clamp(1, 20);
            ws.cols = sws.cols.clamp(1, 20);
            ws.col_weights = sws.col_weights.clone();
            ws.row_weights = sws.row_weights.clone();
            ws.ensure_grid(&mut self.next_win_id);
            for (wini, swin) in sws.windows.iter().enumerate() {
                if wini >= ws.windows.len() {
                    break;
                }
                let win = &mut ws.windows[wini];
                win.title = swin.title.clone();
                win.comment = swin.comment.clone();
                win.clip_group = swin.clip_group;
                win.render_3d = swin.render_3d;
                win.show_subpanel = swin.show_subpanel;
                win.subpanel_w = swin.subpanel_w;
                win.linked = swin.linked;
                win.slice_axis = swin.slice_axis;
                win.inline_idx = swin.inline_idx;
                win.xline_idx = swin.xline_idx;
                win.time_idx = swin.time_idx;
                win.slice_step = swin.slice_step;
                win.state_2d.zoom_x = swin.zoom_x;
                win.state_2d.zoom_y = swin.zoom_y;
                win.state_2d.true_aspect_ratio = swin.true_aspect_ratio;
                win.state_2d.show_colorbar = swin.show_colorbar;
                win.cmap = swin.cmap;
                win.state_2d.show_wiggle = swin.show_wiggle;
                win.state_2d.show_color = swin.show_color;
                win.state_2d.show_timelines = swin.show_timelines;
                win.state_2d.show_header_plot = swin.show_header_plot;
                win.state_2d.reversed_polarity = swin.reversed_polarity;
                win.state_2d.blend_mode = swin.blend_mode;
                win.state_2d.blend_alpha = swin.blend_alpha;
                win.state_2d.blend_swipe_pos = swin.blend_swipe_pos;
                win.state_2d.blend_swipe_vertical = swin.blend_swipe_vertical;
                win.state_2d.blend_checker_cells = swin.blend_checker_cells;
                win.state_2d.blend_interleave_traces = swin.blend_interleave_traces;
                win.state_2d.blend_invert = swin.blend_invert;
                win.state_3d = swin.state_3d.clone();
                win.items.clear();
                for sobj in &swin.items {
                    if let Some(vidx) = self.volumes.iter().position(|v| v.name == sobj.file_name) {
                        let sname = sobj
                            .series_name
                            .as_ref()
                            .filter(|sn| self.series_4d.iter().any(|s| &s.name == *sn && !s.frames.is_empty()))
                            .cloned();
                        win.items.push(WindowObject {
                            vol_idx: vidx,
                            series_name: sname,
                            visible: sobj.visible,
                            gain: sobj.gain,
                            clip_mode: sobj.clip_mode,
                            clip_percentile: sobj.clip_percentile,
                            clip_min: sobj.clip_min,
                            clip_max: sobj.clip_max,
                            agc_enabled: sobj.agc_enabled,
                            agc_win_ms: sobj.agc_win_ms,
                            cmap: sobj.cmap,
                            show_color: sobj.show_color,
                            show_wiggle: sobj.show_wiggle,
                            reversed_polarity: sobj.reversed_polarity,
                        });
                    }
                }
                win.state_2d.invalidate_texture();
            }
        }
        self.active_workspace = fcfg.active_workspace.min(14);
        self.mode = WorkspaceMode::Workspace(self.active_workspace);
        if let Some(first) = self.active_windows().first() {
            self.active_win_id = first.id;
        }
    }

    fn reset_all_settings(&mut self, ctx: &egui::Context) {
        self.show_sidebar = true;
        self.sidebar_width = 220.0;
        self.active_workspace = 0;
        self.mode = WorkspaceMode::Workspace(0);
        self.next_win_id = 1;
        self.workspaces = (0..15).map(|_| WorkspaceTab::new(&mut self.next_win_id)).collect();
        self.active_win_id = 1;
        self.series_4d.clear();
        self.config_warning = None;
        self.app_config = AppConfig::default();
        self.save_config_app();
        self.last_saved_config_text = self.app_config.serialize_to_string();
        Self::apply_theme(ctx);
        self.status_msg = tr("Reset all workspace settings to defaults.").to_string();
    }

    fn resolve_series_4d(&mut self) {
        let prev_counts: HashMap<String, usize> =
            self.series_4d.iter().map(|s| (s.name.clone(), s.frames.len())).collect();
        let names: Vec<String> = self.volumes.iter().map(|v| v.name.clone()).collect();
        let name_refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        for s in &mut self.series_4d {
            s.resolve(&name_refs);
        }
        let series_list = self.series_4d.clone();
        for ws in &mut self.workspaces {
            for w in &mut ws.windows {
                let mut primary_len: Option<(String, usize)> = None;
                for it in &mut w.items {
                    if let Some(ref sname) = it.series_name {
                        if let Some(s) = series_list.iter().find(|s| &s.name == sname && !s.frames.is_empty()) {
                            let n = s.frames.len();
                            if primary_len.is_none() {
                                primary_len = Some((sname.clone(), n));
                            }
                            let grew = prev_counts.get(sname).copied().unwrap_or(0) < n;
                            if grew && w.scrubber_4d.live_follow && !w.scrubber_4d.playing {
                                w.scrubber_4d.frame_idx = n.saturating_sub(1);
                                w.state_2d.invalidate_texture();
                            } else if w.scrubber_4d.frame_idx >= n {
                                w.scrubber_4d.frame_idx = n.saturating_sub(1);
                            }
                            it.vol_idx = s.frames[w.scrubber_4d.frame_idx];
                        } else {
                            it.series_name = None;
                        }
                    }
                }
                if let Some((ref sname, n)) = primary_len {
                    if prev_counts.get(sname).copied().unwrap_or(0) < n && w.scrubber_4d.live_follow {
                        w.state_2d.invalidate_texture();
                    }
                }
            }
        }
    }

    fn register_loaded_volume(&mut self, vol: SeismicVolume, target_win_id: Option<usize>) {
        self.status_msg = format!(
            "Loaded {} ({} traces, {} samples @ {:.2} ms · {} · {})",
            vol.name,
            vol.n_traces,
            vol.nz,
            vol.dt_ms,
            vol.backend_label(),
            vol.geometry_status().label()
        );
        self.resample_dt = vol.dt_ms;
        if vol.file_path.is_some()
            && vol.geometry_status() == GeometryStatus::IrregularUnindexed
            && vol.source.supports_full_index()
        {
            let handle = self
                .scheduler
                .spawn_index_job(vol.source.clone(), Some(self.egui_ctx.clone()));
            self.index_jobs.insert(vol.source.id(), handle);
        }
        let vol_uri = vol.source.uri().to_string();
        let existing_pos = if let Some(ref fp) = vol.file_path {
            self.volumes
                .iter()
                .position(|v| v.file_path.as_deref() == Some(fp.as_path()))
        } else {
            self.volumes
                .iter()
                .position(|v| v.source.uri() == vol_uri)
        };
        if let Some(existing) = existing_pos {
            let old_id = self.volumes[existing].source.id();
            if let Some(job) = self.index_jobs.remove(&old_id) {
                job.cancel.cancel();
            }
            self.volumes[existing] = vol;
            self.data_gen = self.data_gen.wrapping_add(1);
            self.reprocess_all();
            return;
        }
        self.volumes.push(vol);
        self.data_gen = self.data_gen.wrapping_add(1);
        let new_idx = self.volumes.len() - 1;
        let mid_il = self.volumes[new_idx].nx / 2;
        let mid_xl = self.volumes[new_idx].ny / 2;
        let mid_t = self.volumes[new_idx].nz / 2;
        if self.selected_proj_vol.is_none() {
            self.selected_proj_vol = Some(new_idx);
        }
        if let Some(wid) = target_win_id {
            if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                w.add_volume(new_idx);
                w.inline_idx = mid_il;
                w.xline_idx = mid_xl;
                w.time_idx = mid_t;
            }
        }
        self.reprocess_all();
    }

    fn effective_segy_settings_for_name(&self, file_name: &str) -> SegyReadSettings {
        if let Some(&s) = self.segy_settings_by_file.get(file_name) {
            return s;
        }
        if let Some(s) = self.segy_settings_folder_default {
            return s;
        }
        SegyReadSettings::default()
    }

    fn load_segy_path(&mut self, path: &std::path::Path, target_win_id: Option<usize>) {
        if let Ok(meta) = std::fs::metadata(path) {
            if let Ok(mt) = meta.modified() {
                self.file_mtimes.insert(path.to_path_buf(), mt);
            }
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("dataset.sgy");
        let settings = self.effective_segy_settings_for_name(file_name);
        match SeismicVolume::open_out_of_core_with_settings(
            path,
            self.local_io_mode,
            &self.cache_manager,
            settings,
        ) {
            Ok(vol) => self.register_loaded_volume(vol, target_win_id),
            Err(e) => {
                self.status_msg = format!("Error opening SEG-Y: {e}");
            }
        }
    }

    fn load_zarr_path(&mut self, dir: &std::path::Path, target_win_id: Option<usize>) {
        match ZarrMdioSource::open_local(
            dir,
            self.cache_manager.clone(),
            self.network_telemetry.clone(),
            self.scheduler.runtime_handle(),
        ) {
            Ok(src) => {
                let vol = SeismicVolume::from_source(Arc::new(src), Some(dir.to_path_buf()));
                self.register_loaded_volume(vol, target_win_id);
            }
            Err(e) => {
                self.status_msg = format!("Error opening Zarr/MDIO: {e}");
            }
        }
    }

    pub fn open_remote_palette(&mut self, step: RemotePaletteStep) {
        self.remote_palette.open = true;
        self.remote_palette.step = step;
        self.remote_error = None;
        self.remote_browser_loading = false;
        self.remote_browser_error = None;
        self.refresh_ssh_config_hosts();
    }

    pub fn close_remote_palette(&mut self) {
        self.remote_palette.open = false;
        self.remote_browser_loading = false;
    }

    pub fn refresh_ssh_config_hosts(&mut self) {
        let custom = if !self.remote_sftp_cfg.ssh_config_path.trim().is_empty() {
            self.remote_sftp_cfg.ssh_config_path.trim().to_string()
        } else {
            std::env::var("SSV_SSH_CONFIG").unwrap_or_default()
        };
        self.ssh_config_hosts = parse_ssh_config_hosts(
            (!custom.is_empty()).then(|| std::path::Path::new(&custom)),
        );
    }

    pub fn set_ssh_config_path(&mut self, path: &str) {
        self.remote_sftp_cfg.ssh_config_path = path.trim().to_string();
        self.refresh_ssh_config_hosts();
    }

    pub fn close_remote_connection(&mut self) {
        if self.active_project_key().is_some() && self.config_warning.is_none() {
            self.save_current_folder_config();
        }
        self.watched_remote_cfg = None;
        self.watched_sftp_cfg = None;
        self.watched_remote_uri = None;
        self.watched_folder = None;
        self.remote_error = None;
        self.remote_browser_entries.clear();
        self.remote_browser_error = None;
        self.reset_project_and_workspaces();
        self.status_msg = tr("Closed remote connection.").to_string();
    }

    pub fn remote_indicator_label(&self) -> String {
        if let Some(ref scfg) = self.watched_sftp_cfg {
            return format!("SSH: {}", scfg.host.trim());
        }
        if let Some(ref rcfg) = self.watched_remote_cfg {
            let trimmed = rcfg.uri.trim();
            if let Ok(parsed) = parse_remote_uri(trimmed) {
                return match parsed.scheme {
                    RemoteScheme::S3 => format!("S3: {}", parsed.bucket_or_origin),
                    RemoteScheme::Gcs => format!("GCS: {}", parsed.bucket_or_origin),
                    RemoteScheme::Http | RemoteScheme::Https => {
                        let host = parsed
                            .bucket_or_origin
                            .trim_start_matches("http://")
                            .trim_start_matches("https://");
                        format!("HTTP: {host}")
                    }
                };
            }
            return format!("Remote: {trimmed}");
        }
        tr("Remote").to_string()
    }

    #[doc(hidden)]
    pub fn set_watched_cloud_for_test(&mut self, cfg: CloudAuthConfig) {
        self.watched_sftp_cfg = None;
        self.watched_remote_uri = Some(cfg.uri.clone());
        self.watched_remote_cfg = Some(cfg.clone());
        self.remote_s3_cfg = cfg;
    }

    pub fn is_remote_connected(&self) -> bool {
        self.watched_remote_uri.is_some()
            || self.watched_sftp_cfg.is_some()
            || self.watched_remote_cfg.is_some()
    }

    pub fn open_local_folder(&mut self, dir: PathBuf) {
        self.switch_to_folder(dir);
    }

    pub fn has_pending_jobs(&self) -> bool {
        !self.open_jobs.is_empty()
            || !self.index_jobs.is_empty()
            || self.remote_browser_loading
            || self.scheduler.active_requests() > 0
    }

    pub fn status_message(&self) -> &str {
        &self.status_msg
    }

    pub fn volume_count(&self) -> usize {
        self.volumes.len()
    }

    pub fn volume_names(&self) -> Vec<String> {
        self.volumes.iter().map(|v| v.name.clone()).collect()
    }

    pub fn active_workspace_index(&self) -> usize {
        self.active_workspace
    }

    pub fn active_window_count(&self) -> usize {
        self.active_windows().len()
    }

    pub fn profile_count(&self) -> usize {
        self.profile_store.profiles.len()
    }

    pub fn active_mode_is_headers(&self) -> bool {
        matches!(self.mode, WorkspaceMode::Headers)
    }

    pub fn is_remote_palette_open(&self) -> bool {
        self.remote_palette.open
    }

    pub fn is_cache_window_open(&self) -> bool {
        self.show_cache_window
    }

    pub fn set_active_colormap(&mut self, cmap: Colormap) {
        self.cmap = cmap;
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            for item in &mut w.items {
                item.cmap = cmap;
            }
            w.cmap = cmap;
            w.state_2d.invalidate_texture();
        }
    }

    pub fn set_slice_axis(&mut self, axis: SliceAxis) {
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            w.slice_axis = axis;
            w.state_2d.invalidate_texture();
        }
    }

    pub fn add_volume_to_active_window(&mut self, vi: usize) {
        if vi >= self.volumes.len() {
            return;
        }
        let mid_il = self.volumes[vi].nx / 2;
        let mid_xl = self.volumes[vi].ny / 2;
        let mid_t = self.volumes[vi].nz / 2;
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            w.add_volume(vi);
            w.inline_idx = mid_il;
            w.xline_idx = mid_xl;
            w.time_idx = mid_t;
            w.state_2d.invalidate_texture();
        }
    }

    pub fn set_slice_index(&mut self, idx: usize) {
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            match w.slice_axis {
                SliceAxis::Inline => w.inline_idx = idx,
                SliceAxis::Crossline => w.xline_idx = idx,
                SliceAxis::TimeSlice | SliceAxis::ArbitraryCut => w.time_idx = idx,
            }
            w.state_2d.invalidate_texture();
        }
    }

    pub fn set_active_render_3d(&mut self, render_3d: bool) {
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            w.render_3d = render_3d;
        }
    }

    pub fn create_4d_series_from_all_volumes(&mut self, name: &str) -> bool {
        let mut frames: Vec<String> = self.volumes.iter().map(|v| v.name.clone()).collect();
        frames.sort_by(|a, b| Series4D::natural_cmp(a, b));
        if frames.len() < 2 {
            return false;
        }
        let mut s = Series4D::new(name.to_string(), frames);
        let name_refs: Vec<&str> = self.volumes.iter().map(|v| v.name.as_str()).collect();
        s.resolve(&name_refs);
        self.series_4d.push(s);
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            if let Some(item) = w.items.first_mut() {
                item.series_name = Some(name.to_string());
                item.clip_mode = ClipMode::Manual;
                item.clip_min = -1.20;
                item.clip_max = 1.20;
            }
            w.scrubber_4d.frame_idx = 0;
            w.scrubber_4d.fps = 18.0;
            w.scrubber_4d.live_follow = false;
            w.state_2d.invalidate_texture();
        }
        self.resolve_series_4d();
        true
    }

    pub fn create_derived_diff_between(&mut self, a: usize, b: usize, metric: DiffMetric, name: &str) -> bool {
        if a >= self.volumes.len() || b >= self.volumes.len() {
            return false;
        }
        let va = self.volumes[a].source.clone();
        let vb = self.volumes[b].source.clone();
        let src = LazyDerivedSource::new(name.to_string(), metric, va, vb);
        let vol = SeismicVolume::from_source(Arc::new(src), None);
        self.register_loaded_volume(vol, None);
        true
    }

    pub fn open_nd_filter_for_volume(&mut self, vi: usize) {
        if vi < self.volumes.len() {
            self.nd_filter_vol_idx = Some(vi);
        }
    }

    pub fn active_volume_matched_traces(&self, vi: usize) -> Option<(usize, usize)> {
        self.volumes.get(vi).and_then(|v| {
            v.source
                .segy_multidim_info()
                .map(|info| (info.matched_traces, info.total_traces))
        })
    }

    pub fn save_config_now(&mut self) {
        self.save_current_folder_config();
    }

    fn connect_saved_profile(&mut self, profile: &ConnectionProfile) {
        match profile.kind {
            ProfileKind::Sftp => {
                let scfg = profile.to_sftp_auth();
                self.remote_sftp_cfg = scfg.clone();
                self.profile_save_name = profile.name.clone();
                self.start_sftp_folder_open(scfg, true);
            }
            ProfileKind::S3 | ProfileKind::Gcs | ProfileKind::Http => {
                let secret = self.load_secret(&profile.id);
                let cfg = profile.to_cloud_auth(secret);
                self.profile_save_name = profile.name.clone();
                match profile.kind {
                    ProfileKind::S3 => self.remote_s3_cfg = cfg.clone(),
                    ProfileKind::Gcs => self.remote_gcs_cfg = cfg.clone(),
                    ProfileKind::Http => self.remote_http_cfg = cfg.clone(),
                    ProfileKind::Sftp => unreachable!(),
                }
                self.start_remote_folder_open(cfg, true);
            }
        }
    }

    fn trigger_remote_browse(&mut self, kind: ProfileKind, target_uri_or_dir: Option<String>) {
        let slot: Arc<Mutex<Option<Result<Vec<RemoteBrowserEntry>, String>>>> =
            Arc::new(Mutex::new(None));
        let slot_w = slot.clone();
        let ctx_c = self.egui_ctx.clone();
        self.remote_palette.open = true;
        self.remote_palette.step = RemotePaletteStep::BrowseFolder(kind);
        self.remote_browser_loading = true;
        self.remote_browser_error = None;
        self.remote_error = None;
        self.remote_browser_job = Some(slot);

        match kind {
            ProfileKind::Sftp => {
                let scfg = self.remote_sftp_cfg.clone();
                let dir = target_uri_or_dir
                    .map(|s| SftpAuthConfig::extract_remote_path(&s))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| scfg.normalized_remote_path());
                self.remote_browser_uri = dir.clone();
                self.scheduler.runtime_handle().spawn(async move {
                    let res = browse_sftp_dir(&scfg, Some(&dir)).await;
                    *slot_w.lock().unwrap() = Some(res);
                    ctx_c.request_repaint();
                });
            }
            ProfileKind::S3 | ProfileKind::Gcs | ProfileKind::Http => {
                let mut cfg = match kind {
                    ProfileKind::S3 => self.remote_s3_cfg.clone(),
                    ProfileKind::Gcs => self.remote_gcs_cfg.clone(),
                    ProfileKind::Http => self.remote_http_cfg.clone(),
                    ProfileKind::Sftp => unreachable!(),
                };
                if let Some(u) = target_uri_or_dir {
                    cfg.uri = u;
                }
                let raw = cfg.uri.trim().to_string();
                if !raw.is_empty() && !raw.contains("://") {
                    cfg.uri = match kind {
                        ProfileKind::S3 => format!("s3://{raw}"),
                        ProfileKind::Gcs => format!("gs://{raw}"),
                        ProfileKind::Http => format!("https://{raw}"),
                        ProfileKind::Sftp => unreachable!(),
                    };
                }
                self.remote_browser_uri = cfg.uri.clone();
                self.scheduler.runtime_handle().spawn(async move {
                    let res = browse_remote_dir(&cfg).await;
                    *slot_w.lock().unwrap() = Some(res);
                    ctx_c.request_repaint();
                });
            }
        }
    }

    fn start_remote_folder_open(&mut self, cfg: CloudAuthConfig, replace_project: bool) {
        let uri = cfg.uri.trim().to_string();
        if uri.is_empty() {
            self.remote_error = Some("Folder URI cannot be empty.".to_string());
            return;
        }
        if replace_project && self.active_project_key().is_some() && self.config_warning.is_none() {
            self.save_current_folder_config();
        }
        self.remote_error = None;
        self.watched_sftp_cfg = None;
        self.watched_remote_cfg = Some(cfg.clone());
        let existing_uris: HashSet<String> = if replace_project {
            HashSet::new()
        } else {
            self.volumes.iter().map(|v| v.source.uri().to_string()).collect()
        };
        let fkey = AppConfig::folder_key_from_uri(&uri);
        let (saved_by_file, saved_folder_default) = self
            .app_config
            .folders
            .get(&fkey)
            .map(|f| (f.segy_settings_by_file.clone(), f.segy_settings_folder_default))
            .unwrap_or_default();
        let cache = self.cache_manager.clone();
        let telemetry = self.network_telemetry.clone();
        let rt_handle = self.scheduler.runtime_handle();
        let uri_c = uri.clone();
        let handle = self.scheduler.spawn_folder_open_job(
            async move {
                let discovered = discover_remote_folder(&cfg).await?;
                let to_open: Vec<_> = discovered
                    .into_iter()
                    .filter(|it| !existing_uris.contains(&it.uri))
                    .collect();
                if to_open.is_empty() && !replace_project {
                    return Ok(Vec::new());
                }
                let cfg_ref = &cfg;
                let cache_ref = &cache;
                let telemetry_ref = &telemetry;
                let rt_ref = &rt_handle;
                let by_file_ref = &saved_by_file;

                let results: Vec<(usize, Result<SeismicVolume, String>)> =
                    stream::iter(to_open.into_iter().enumerate().map(|(idx, item)| async move {
                        let mut item_cfg = cfg_ref.clone();
                        item_cfg.uri = item.uri.clone();
                        item_cfg.format = item.format;
                        let res = match item.format {
                            RemoteFormatHint::Segy => {
                                match build_object_store(&item_cfg) {
                                    Ok((store, path, label)) => {
                                        match ObjectStoreByteStore::open(
                                            store,
                                            path,
                                            item.uri.clone(),
                                            label,
                                            cache_ref.clone(),
                                            telemetry_ref.clone(),
                                            rt_ref.clone(),
                                        )
                                        .await
                                        {
                                            Ok(bs) => {
                                                let byte_store = Arc::new(bs);
                                                let cache_c = cache_ref.clone();
                                                let name_c = item.name.clone();
                                                let segy_settings = by_file_ref
                                                    .get(&item.name)
                                                    .copied()
                                                    .or(saved_folder_default)
                                                    .unwrap_or_default();
                                                match tokio::task::spawn_blocking(move || {
                                                    SegyOutOfCoreSource::open_with_settings(
                                                        byte_store,
                                                        name_c,
                                                        cache_c,
                                                        segy_settings,
                                                    )
                                                })
                                                .await
                                                {
                                                    Ok(Ok(src)) => Ok(SeismicVolume::from_source(Arc::new(src), None)),
                                                    Ok(Err(e)) => Err(e),
                                                    Err(e) => Err(format!("SEG-Y task failed: {e}")),
                                                }
                                            }
                                            Err(e) => Err(e),
                                        }
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            RemoteFormatHint::ZarrMdio | RemoteFormatHint::Auto => {
                                match ZarrMdioSource::open_remote(
                                    &item_cfg,
                                    cache_ref.clone(),
                                    telemetry_ref.clone(),
                                    rt_ref.clone(),
                                )
                                .await
                                {
                                    Ok(src) => Ok(SeismicVolume::from_source(Arc::new(src), None)),
                                    Err(e) => Err(e),
                                }
                            }
                        };
                        (idx, res)
                    }))
                    .buffer_unordered(4)
                    .collect()
                    .await;

                let mut ordered = results;
                ordered.sort_by_key(|(idx, _)| *idx);
                let mut loaded = Vec::new();
                let mut last_err: Option<String> = None;
                for (_, res) in ordered {
                    match res {
                        Ok(vol) => loaded.push(vol),
                        Err(e) => last_err = Some(e),
                    }
                }
                if loaded.is_empty() && replace_project {
                    return Err(last_err.unwrap_or_else(|| {
                        format!("Could not open any recognized dataset in {uri_c}")
                    }));
                }
                Ok(loaded)
            },
            Some(self.egui_ctx.clone()),
        );
        self.status_msg = format!("Scanning remote folder: {uri}");
        self.open_jobs.push((AppConfig::folder_key_from_uri(&uri), replace_project, handle));
    }

    fn start_sftp_folder_open(&mut self, cfg: SftpAuthConfig, replace_project: bool) {
        if cfg.host.trim().is_empty() {
            self.remote_error = Some("SSH Host cannot be empty.".to_string());
            return;
        }
        if replace_project && self.active_project_key().is_some() && self.config_warning.is_none() {
            self.save_current_folder_config();
        }
        let folder_uri = cfg.folder_uri();
        self.remote_error = None;
        self.watched_remote_cfg = None;
        self.watched_sftp_cfg = Some(cfg.clone());
        let existing_uris: HashSet<String> = if replace_project {
            HashSet::new()
        } else {
            self.volumes.iter().map(|v| v.source.uri().to_string()).collect()
        };
        let fkey = AppConfig::folder_key_from_uri(&folder_uri);
        let (saved_by_file, saved_folder_default) = self
            .app_config
            .folders
            .get(&fkey)
            .map(|f| (f.segy_settings_by_file.clone(), f.segy_settings_folder_default))
            .unwrap_or_default();
        let cache = self.cache_manager.clone();
        let telemetry = self.network_telemetry.clone();
        let rt_handle = self.scheduler.runtime_handle();
        let uri_c = folder_uri.clone();

        let handle = self.scheduler.spawn_folder_open_job(
            async move {
                let session = SftpSession::connect(&cfg).await?;
                let discovered = discover_sftp_folder(&session, &cfg).await?;
                let to_open: Vec<_> = discovered
                    .into_iter()
                    .filter(|it| !existing_uris.contains(&it.uri))
                    .collect();
                if to_open.is_empty() && !replace_project {
                    return Ok(Vec::new());
                }
                let session_ref = &session;
                let cache_ref = &cache;
                let telemetry_ref = &telemetry;
                let rt_ref = &rt_handle;
                let by_file_ref = &saved_by_file;

                let results: Vec<(usize, Result<SeismicVolume, String>)> =
                    stream::iter(to_open.into_iter().enumerate().map(|(idx, item)| async move {
                        let rpath = SftpAuthConfig::extract_remote_path(&item.uri);
                        let res = match item.format {
                            RemoteFormatHint::Segy => {
                                match SftpByteStore::open(
                                    session_ref.clone(),
                                    rpath,
                                    item.uri.clone(),
                                    cache_ref.clone(),
                                    telemetry_ref.clone(),
                                    rt_ref.clone(),
                                )
                                .await
                                {
                                    Ok(bs) => {
                                        let byte_store = Arc::new(bs);
                                        let cache_c = cache_ref.clone();
                                        let name_c = item.name.clone();
                                        let segy_settings = by_file_ref
                                            .get(&item.name)
                                            .copied()
                                            .or(saved_folder_default)
                                            .unwrap_or_default();
                                        match tokio::task::spawn_blocking(move || {
                                            SegyOutOfCoreSource::open_with_settings(
                                                byte_store,
                                                name_c,
                                                cache_c,
                                                segy_settings,
                                            )
                                        })
                                        .await
                                        {
                                            Ok(Ok(src)) => Ok(SeismicVolume::from_source(Arc::new(src), None)),
                                            Ok(Err(e)) => Err(e),
                                            Err(e) => Err(format!("SEG-Y task failed: {e}")),
                                        }
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            RemoteFormatHint::ZarrMdio | RemoteFormatHint::Auto => {
                                match ZarrMdioSource::open_sftp(
                                    session_ref.clone(),
                                    rpath,
                                    item.uri.clone(),
                                    cache_ref.clone(),
                                    telemetry_ref.clone(),
                                    rt_ref.clone(),
                                )
                                .await
                                {
                                    Ok(src) => Ok(SeismicVolume::from_source(Arc::new(src), None)),
                                    Err(e) => Err(e),
                                }
                            }
                        };
                        (idx, res)
                    }))
                    .buffer_unordered(4)
                    .collect()
                    .await;

                let mut ordered = results;
                ordered.sort_by_key(|(idx, _)| *idx);
                let mut loaded = Vec::new();
                let mut last_err: Option<String> = None;
                for (_, res) in ordered {
                    match res {
                        Ok(vol) => loaded.push(vol),
                        Err(e) => last_err = Some(e),
                    }
                }
                if loaded.is_empty() && replace_project {
                    return Err(last_err.unwrap_or_else(|| {
                        format!("Could not open any recognized dataset in {uri_c}")
                    }));
                }
                Ok(loaded)
            },
            Some(self.egui_ctx.clone()),
        );
        self.status_msg = format!("Connecting SSH/SFTP: {folder_uri}");
        self.open_jobs.push((folder_uri, replace_project, handle));
    }

    fn on_volume_filter_changed(&mut self, vol_idx: usize) {
        let Some((nx, ny, nz)) = self.volumes.get(vol_idx).map(|v| (v.nx, v.ny, v.nz)) else {
            return;
        };
        self.data_gen = self.data_gen.wrapping_add(1);
        for ws in &mut self.workspaces {
            for w in &mut ws.windows {
                if w.items.iter().any(|it| it.vol_idx == vol_idx) {
                    w.inline_idx = w.inline_idx.min(nx.saturating_sub(1));
                    w.xline_idx = w.xline_idx.min(ny.saturating_sub(1));
                    w.time_idx = w.time_idx.min(nz.saturating_sub(1));
                }
                w.cached_slices.clear();
                w.last_valid_slices.clear();
                w.last_valid_3d_slices.clear();
                w.state_2d.invalidate_texture();
            }
        }
    }

    pub fn apply_segy_settings_to_volume(
        &mut self,
        vol_idx: usize,
        settings: SegyReadSettings,
        apply_to_folder: bool,
    ) {
        if vol_idx >= self.volumes.len() {
            return;
        }
        let target_name = self.volumes[vol_idx].name.clone();
        if apply_to_folder {
            self.segy_settings_folder_default = if settings.is_default() {
                None
            } else {
                Some(settings)
            };
            self.segy_settings_by_file.remove(&target_name);
        } else if settings.is_default() {
            self.segy_settings_by_file.remove(&target_name);
        } else {
            self.segy_settings_by_file.insert(target_name.clone(), settings);
        }

        let indices_to_reopen: Vec<usize> = if apply_to_folder {
            (0..self.volumes.len())
                .filter(|&i| {
                    self.volumes[i].source.dataset_kind() == DatasetKind::Segy
                        && (i == vol_idx
                            || !self.segy_settings_by_file.contains_key(&self.volumes[i].name))
                })
                .collect()
        } else {
            vec![vol_idx]
        };

        let mut reopened_ok = 0usize;
        let mut last_err: Option<String> = None;
        for vi in indices_to_reopen {
            let file_path = self.volumes[vi].file_path.clone();
            let accent = self.volumes[vi].accent_color;
            match self.volumes[vi].source.segy_reopen_with_settings(settings) {
                Ok(new_src) => {
                    let mut new_vol = SeismicVolume::from_source(new_src, file_path);
                    new_vol.accent_color = accent;
                    let (nx, ny, nz) = (new_vol.nx, new_vol.ny, new_vol.nz);
                    self.volumes[vi] = new_vol;
                    self.on_volume_filter_changed(vi);
                    for ws in &mut self.workspaces {
                        for w in &mut ws.windows {
                            if w.items.iter().any(|it| it.vol_idx == vi) {
                                w.inline_idx = (nx / 2).min(nx.saturating_sub(1));
                                w.xline_idx = (ny / 2).min(ny.saturating_sub(1));
                                w.time_idx = (nz / 2).min(nz.saturating_sub(1));
                            }
                        }
                    }
                    reopened_ok += 1;
                }
                Err(e) => {
                    last_err = Some(e);
                }
            }
        }

        self.headers_selected_trace = None;
        self.headers_cached_trace = None;
        self.headers_page = 0;
        self.segy_editor_state = None;
        self.reprocess_all();
        self.save_current_folder_config();

        if let Some(e) = last_err {
            self.status_msg = format!("Error applying SEG-Y settings: {e}");
        } else if reopened_ok > 1 {
            self.status_msg = format!(
                "Applied SEG-Y geometry/byte-order settings to {reopened_ok} files in folder."
            );
        } else if let Some(v) = self.volumes.get(vol_idx) {
            self.status_msg = format!(
                "Reopened '{}' ({} × {} × {}, {})",
                v.name,
                v.nx,
                v.ny,
                v.nz,
                v.geometry_status().label()
            );
        }
    }

    pub fn reset_segy_settings_for_volume(&mut self, vol_idx: usize) {
        if let Some(v) = self.volumes.get(vol_idx) {
            self.segy_settings_by_file.remove(&v.name);
        }
        self.apply_segy_settings_to_volume(vol_idx, SegyReadSettings::default(), false);
    }

    fn switch_to_folder(&mut self, dir: PathBuf) {
        self.nd_filter_vol_idx = None;
        match self.reload_config_checked() {
            Ok(disk_cfg) => {
                if self.active_project_key().is_some() && self.config_warning.is_none() {
                    self.save_current_folder_config();
                    self.app_config = self.reload_config_checked().unwrap_or(disk_cfg);
                } else {
                    self.app_config = disk_cfg;
                }
            }
            Err(err) => {
                self.watched_remote_cfg = None;
                self.watched_sftp_cfg = None;
                self.watched_remote_uri = None;
                self.reset_project_and_workspaces();
                self.app_config = AppConfig::default();
                self.watched_folder = Some(dir.clone());
                self.refresh_watched_folder();
                self.config_warning = Some(format!(
                    "Config integrity error while opening \"{}\":\n{err}\n\nA fresh default workspace has been created.",
                    dir.display()
                ));
                self.status_msg = format!("Config error — started fresh workspace for {}", dir.display());
                return;
            }
        }
        self.watched_remote_cfg = None;
        self.watched_sftp_cfg = None;
        self.watched_remote_uri = None;
        self.reset_project_and_workspaces();
        let fkey = AppConfig::folder_key(&dir);
        if let Some(Ok(proj_cfg)) = crate::project::ProjectFile::load_from_folder(&dir) {
            self.app_config.folders.insert(fkey.clone(), proj_cfg);
        }
        if let Some(fcfg) = self.app_config.folders.get(&fkey) {
            self.segy_settings_by_file = fcfg.segy_settings_by_file.clone();
            self.segy_settings_folder_default = fcfg.segy_settings_folder_default;
        }
        self.watched_folder = Some(dir.clone());
        self.refresh_watched_folder();
        let label = dir.display().to_string();
        self.restore_folder_config_by_key(&fkey, &label);
        self.status_msg = format!("Opened folder: {label}");
    }

    fn open_folder_dialog(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            self.switch_to_folder(dir);
        }
    }

    fn refresh_watched_folder(&mut self) {
        let Some(dir) = self.watched_folder.clone() else { return };
        self.last_folder_scan = std::time::Instant::now();
        if is_zarr_or_mdio_dir(&dir) {
            if !self.volumes.iter().any(|v| v.file_path.as_ref() == Some(&dir)) {
                self.load_zarr_path(&dir, None);
            }
            return;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|de| de.path())).collect();
        paths.sort();
        for p in paths {
            if is_segy_file_or_link(&p) {
                let loaded_pos = self.volumes.iter().position(|v| v.file_path.as_ref() == Some(&p));
                let disk_mtime = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                let modified = match (loaded_pos, disk_mtime) {
                    (None, _) => true,
                    (Some(_), Some(mt)) => self.file_mtimes.get(&p).copied() != Some(mt),
                    (Some(_), None) => false,
                };
                if modified {
                    self.load_segy_path(&p, None);
                }
            } else if is_zarr_or_mdio_dir(&p)
                && !self.volumes.iter().any(|v| v.file_path.as_ref() == Some(&p))
            {
                self.load_zarr_path(&p, None);
            }
        }
    }

    fn create_diff_object(&mut self) {
        if self.volumes.len() < 2 {
            return;
        }
        let a = &self.volumes[self.diff_a.min(self.volumes.len() - 1)];
        let b = &self.volumes[self.diff_b.min(self.volumes.len() - 1)];
        let custom = self.diff_name.trim();
        let name = if custom.is_empty() {
            format!("Diff_{}", self.volumes.len() + 1)
        } else {
            custom.to_string()
        };
        let derived = Arc::new(LazyDerivedSource::new(
            name,
            self.diff_metric,
            a.source.clone(),
            b.source.clone(),
        ));
        let mut out = SeismicVolume::from_source(derived, None);
        out.accent_color = [155, 65, 195];

        self.volumes.push(out);
        self.data_gen = self.data_gen.wrapping_add(1);
        self.resolve_series_4d();
        let new_idx = self.volumes.len() - 1;
        let wid = self.active_win_id;
        if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
            w.add_volume(new_idx);
        }
        self.status_msg = format!(
            "Created virtual {} object: {}",
            self.diff_metric.label(),
            self.volumes[new_idx].name
        );
    }

    fn reprocess_all(&mut self) {
        self.data_gen = self.data_gen.wrapping_add(1);
        for ws in &mut self.workspaces {
            for w in &mut ws.windows {
                w.cached_slices.clear();
                w.state_2d.invalidate_texture();
            }
        }
        self.resolve_series_4d();
    }

    fn step_slice(&mut self, dir: isize) {
        let Some(aw_pos) = self.active_windows().iter().position(|w| w.id == self.active_win_id) else {
            return;
        };
        let vol_idx = self.active_windows()[aw_pos].first_visible_vol().unwrap_or(0);
        let Some(vol) = self.volumes.get(vol_idx) else { return };
        let nx = vol.nx;
        let ny = vol.ny;
        let nz = vol.nz;
        let active_wid = self.active_win_id;
        let wins = self.active_windows_mut();
        let w = &mut wins[aw_pos];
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
            for ow in wins {
                if ow.linked && ow.id != active_wid {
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
        let active_wid = self.active_win_id;
        let wins = &mut self.workspaces[self.active_workspace].windows;
        ctx.input(|i| {
            let cmd = i.modifiers.command;
            let shift = i.modifiers.shift;

            if (cmd && i.key_pressed(Key::Backslash)) || (shift && i.key_pressed(Key::F11)) {
                self.show_sidebar = !self.show_sidebar;
            }
            if cmd && i.key_pressed(Key::Num1) {
                self.active_workspace = 0;
                self.mode = WorkspaceMode::Workspace(0);
            }
            if cmd && i.key_pressed(Key::Num2) {
                self.active_workspace = 1;
                self.mode = WorkspaceMode::Workspace(1);
            }
            if cmd && i.key_pressed(Key::Num3) {
                self.active_workspace = 2;
                self.mode = WorkspaceMode::Workspace(2);
            }
            if cmd && i.key_pressed(Key::Num4) { self.mode = WorkspaceMode::Headers; }

            if !cmd {
                if i.key_pressed(Key::Num1) {
                    if let Some(w) = wins.iter_mut().find(|w| w.id == active_wid) {
                        w.slice_axis = SliceAxis::Inline;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::Num2) {
                    if let Some(w) = wins.iter_mut().find(|w| w.id == active_wid) {
                        w.slice_axis = SliceAxis::Crossline;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::Num3) {
                    if let Some(w) = wins.iter_mut().find(|w| w.id == active_wid) {
                        w.slice_axis = SliceAxis::TimeSlice;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::Num4) {
                    if let Some(w) = wins.iter_mut().find(|w| w.id == active_wid) {
                        w.slice_axis = SliceAxis::ArbitraryCut;
                        w.state_3d.show_cut = true;
                        w.state_2d.invalidate_texture();
                    }
                }
                if i.key_pressed(Key::W) {
                    if let Some(w) = wins.iter_mut().find(|w| w.id == active_wid) {
                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                            item.show_wiggle = !item.show_wiggle;
                            w.state_2d.invalidate_texture();
                        }
                    }
                }
                if i.key_pressed(Key::R) {
                    for w in wins.iter_mut() {
                        w.state_2d.ruler_active = !w.state_2d.ruler_active;
                    }
                }
                if i.key_pressed(Key::A) {
                    if let Some(w) = wins.iter_mut().find(|w| w.id == active_wid) {
                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                            item.agc_enabled = !item.agc_enabled;
                            w.state_2d.invalidate_texture();
                        }
                    }
                }
                if i.key_pressed(Key::B) {
                    self.bp_enabled = !self.bp_enabled;
                    need_reproc = true;
                }
                if i.key_pressed(Key::Escape) {
                    for w in wins.iter_mut() {
                        w.state_2d.selected_col = None;
                    }
                }
                if i.key_pressed(Key::Space) {
                    for w in wins.iter_mut() {
                        w.state_3d.reset_camera();
                        w.state_2d.reset_view();
                    }
                }
            }
        });

        let open_folder_pressed = ctx.input(|i| i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::O));
        let open_remote_pressed = ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::O));
        let prev_pressed = ctx.input(|i| !i.modifiers.command && (i.key_pressed(Key::OpenBracket) || i.key_pressed(Key::ArrowLeft)));
        let next_pressed = ctx.input(|i| !i.modifiers.command && (i.key_pressed(Key::CloseBracket) || i.key_pressed(Key::ArrowRight)));

        if open_folder_pressed {
            self.open_folder_dialog();
        }
        if open_remote_pressed {
            self.open_remote_palette(RemotePaletteStep::Connect);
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
        let bg_col = Color32::WHITE;
        let border_col = Color32::from_rgb(214, 220, 230);
        let axis_col = Color32::from_rgb(190, 198, 210);
        let grid_col_minor = Color32::from_rgb(235, 238, 245);
        let tick_col = Color32::from_rgb(120, 128, 142);
        let lbl_col = Color32::from_rgb(80, 88, 102);
        let lbl_muted = Color32::from_rgb(90, 98, 112);
        let wave_line_col = Color32::from_rgb(30, 36, 46);
        let amp_curve_col = Color32::from_rgb(0, 76, 151);
        let trc_lbl = slice.col_labels.get(col).copied().unwrap_or(col as i32 + 1);
        let mut is_open = true;
        egui::Window::new(i18n::tr_1d_trace_title(win_id, &vol_name, trc_lbl))
            .id(egui::Id::new(("trace_1d_win", win_id)))
            .fade_out(false)
            .open(&mut is_open)
            .default_size([560.0, 420.0])
            .resizable(true)
            .show(ctx, |ui| {
                let start = col * slice.rows;
                let mut trace = slice.data[start..start + slice.rows].to_vec();
                let dt_ms = slice.row_step_ms.max(0.1);

                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut t1d.show_fft, crate::i18n::tr("FFT (Amp & Phase)"));
                    ui.separator();
                    ui.checkbox(&mut t1d.agc, "AGC");
                    if t1d.agc {
                        ui.add(egui::DragValue::new(&mut t1d.agc_win_ms).speed(5.0).range(20.0..=800.0).suffix(" ms"));
                    }
                    ui.separator();
                    ui.checkbox(&mut t1d.bandpass, crate::i18n::tr("Bandpass"));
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
                    apply_rms_agc(&mut trace, hw);
                }

                let max_abs = trace.iter().fold(0.0f32, |m, &v| m.max(v.abs())).max(1e-6);
                let rms = (trace.iter().map(|&v| v * v).sum::<f32>() / trace.len() as f32).sqrt();
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Trc {trc_lbl} | Peak: {max_abs:.4} | RMS: {rms:.4} | dZ: {dt_ms:.2}"
                        ))
                        .size(11.0),
                    );
                    ui.separator();
                    ui.label(crate::i18n::tr("Zoom X:"));
                    ui.add(egui::DragValue::new(&mut t1d.zoom_x).speed(0.05).range(0.5..=20.0).suffix("x"));
                    ui.label(crate::i18n::tr("Zoom Y:"));
                    ui.add(egui::DragValue::new(&mut t1d.zoom_y).speed(0.05).range(0.25..=20.0).suffix("x"));
                    if ui.small_button(crate::i18n::tr("Reset")).clicked() {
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
                wp_all.rect(wave_rect, 3.0, bg_col, Stroke::new(1.0_f32, border_col));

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
                    Stroke::new(1.0_f32, axis_col),
                );
                wp_all.line_segment(
                    [Pos2::new(plot_r.left(), plot_r.bottom()), Pos2::new(plot_r.right(), plot_r.bottom())],
                    Stroke::new(1.0_f32, axis_col),
                );

                // Vertical amplitude scale ticks & grid lines
                let cy = plot_r.center().y + t1d.pan_y;
                let half_h = plot_r.height() * 0.44 * t1d.zoom_y;
                let wp = ui.painter_at(plot_r);
                for &frac in &[1.0f32, 0.5, 0.0, -0.5, -1.0] {
                    let y = cy - frac * half_h;
                    if y >= plot_r.top() - 2.0 && y <= plot_r.bottom() + 2.0 {
                        let grid_col = if frac == 0.0 { axis_col } else { grid_col_minor };
                        wp.line_segment([Pos2::new(plot_r.left(), y), Pos2::new(plot_r.right(), y)], Stroke::new(1.0_f32, grid_col));
                        let amp_lbl = frac * max_abs;
                        wp_all.line_segment(
                            [Pos2::new(plot_r.left() - 4.0, y), Pos2::new(plot_r.left(), y)],
                            Stroke::new(1.0_f32, tick_col),
                        );
                        wp_all.text(
                            Pos2::new(plot_r.left() - 6.0, y),
                            egui::Align2::RIGHT_CENTER,
                            format!("{amp_lbl:.3}"),
                            FontId::monospace(9.5),
                            lbl_col,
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
                wp.add(egui::Shape::line(pts, Stroke::new(1.4_f32, wave_line_col)));

                for i in 0..=4 {
                    let frac = i as f32 / 4.0;
                    let x = plot_r.left() + frac * plot_r.width();
                    let u_view = ((x - x_start) / plot_w.max(1.0)).clamp(0.0, 1.0);
                    let t_ms = slice.row_start_ms + u_view * (trace.len() - 1) as f32 * dt_ms;
                    wp_all.text(
                        Pos2::new(x, wave_rect.bottom() - 3.0),
                        egui::Align2::CENTER_BOTTOM,
                        format!("{t_ms:.0}"),
                        FontId::proportional(9.5),
                        lbl_muted,
                    );
                }

                if t1d.show_fft {
                    let (amp_db, phase_rad) = compute_trace_fft(&trace, dt_ms);
                    let nyq = (500.0 / dt_ms).max(50.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(crate::i18n::tr("Spectrum:")).size(11.0).strong());
                        ui.label(crate::i18n::tr("Zoom X:"));
                        ui.add(egui::DragValue::new(&mut t1d.spec_zoom_x).speed(0.05).range(0.5..=20.0).suffix("x"));
                        ui.label(crate::i18n::tr("Zoom Y:"));
                        ui.add(egui::DragValue::new(&mut t1d.spec_zoom_y).speed(0.05).range(0.25..=20.0).suffix("x"));
                        if ui.small_button(crate::i18n::tr("Reset Spec")).clicked() {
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
                    ap_all.rect(amp_rect, 3.0, bg_col, Stroke::new(1.0_f32, border_col));
                    let a_in = Rect::from_min_max(
                        Pos2::new(amp_rect.left() + spec_left_w, amp_rect.top() + 16.0),
                        Pos2::new(amp_rect.right() - 10.0, amp_rect.bottom() - spec_bot_h),
                    );
                    ap_all.line_segment([Pos2::new(a_in.left(), a_in.top()), Pos2::new(a_in.left(), a_in.bottom())], Stroke::new(1.0_f32, axis_col));
                    ap_all.line_segment([Pos2::new(a_in.left(), a_in.bottom()), Pos2::new(a_in.right(), a_in.bottom())], Stroke::new(1.0_f32, axis_col));

                    let ap = ui.painter_at(a_in);
                    let a_h = a_in.height() * t1d.spec_zoom_y;
                    let a_top = a_in.top() + t1d.spec_pan_y;
                    for &db_val in &[0.0f32, -20.0, -40.0, -60.0] {
                        let v = (-db_val) / 70.0;
                        let y = a_top + v * a_h;
                        if y >= a_in.top() - 2.0 && y <= a_in.bottom() + 2.0 {
                            ap.line_segment([Pos2::new(a_in.left(), y), Pos2::new(a_in.right(), y)], Stroke::new(1.0_f32, grid_col_minor));
                            ap_all.text(
                                Pos2::new(a_in.left() - 6.0, y),
                                egui::Align2::RIGHT_CENTER,
                                format!("{db_val:.0} dB"),
                                FontId::monospace(9.0),
                                lbl_col,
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
                        ap.add(egui::Shape::line(a_pts, Stroke::new(1.8_f32, amp_curve_col)));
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
                            lbl_muted,
                        );
                    }
                    ap_all.text(
                        Pos2::new(a_in.left() + 4.0, amp_rect.top() + 2.0),
                        egui::Align2::LEFT_TOP,
                        tr("Amplitude Spectrum (dB vs Hz)"),
                        FontId::proportional(9.5),
                        lbl_col,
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
                    pp_all.rect(ph_rect, 3.0, bg_col, Stroke::new(1.0_f32, border_col));
                    let p_in = Rect::from_min_max(
                        Pos2::new(ph_rect.left() + spec_left_w, ph_rect.top() + 16.0),
                        Pos2::new(ph_rect.right() - 10.0, ph_rect.bottom() - spec_bot_h),
                    );
                    pp_all.line_segment([Pos2::new(p_in.left(), p_in.top()), Pos2::new(p_in.left(), p_in.bottom())], Stroke::new(1.0_f32, axis_col));
                    pp_all.line_segment([Pos2::new(p_in.left(), p_in.bottom()), Pos2::new(p_in.right(), p_in.bottom())], Stroke::new(1.0_f32, axis_col));

                    let pp = ui.painter_at(p_in);
                    let p_cy = p_in.center().y + t1d.spec_pan_y;
                    let p_half_h = p_in.height() * 0.46 * t1d.spec_zoom_y;
                    for &deg in &[180.0f32, 90.0, 0.0, -90.0, -180.0] {
                        let y = p_cy - (deg / 180.0) * p_half_h;
                        if y >= p_in.top() - 2.0 && y <= p_in.bottom() + 2.0 {
                            let gc = if deg == 0.0 { axis_col } else { grid_col_minor };
                            pp.line_segment([Pos2::new(p_in.left(), y), Pos2::new(p_in.right(), y)], Stroke::new(1.0_f32, gc));
                            pp_all.text(
                                Pos2::new(p_in.left() - 6.0, y),
                                egui::Align2::RIGHT_CENTER,
                                format!("{deg:.0}°"),
                                FontId::monospace(9.0),
                                lbl_col,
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
                            lbl_muted,
                        );
                    }
                    pp_all.text(
                        Pos2::new(p_in.left() + 4.0, ph_rect.top() + 2.0),
                        egui::Align2::LEFT_TOP,
                        tr("Phase Spectrum (deg vs Hz)"),
                        FontId::proportional(9.5),
                        lbl_col,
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
        volumes: &[SeismicVolume],
        series_4d: &[Series4D],
        cache_manager: &Arc<CacheManager>,
        scheduler: &SliceScheduler,
        bp_enabled: bool,
        bp_freqs: [f32; 4],
        data_gen: u64,
        active_win_id: &mut usize,
        _cmap: Colormap,
        _clip_pct: f32,
        pal: ThemePalette,
        can_close: bool,
        close_requested: &mut bool,
        trace_windows: &mut Vec<(usize, String, Slice2D)>,
        sync_2d_src: &mut Option<(f32, f32, Vec2)>,
        sync_3d_src: &mut Option<(f32, f32, f32, Vec2)>,
        link_slice_src: &mut Option<(SliceAxis, usize, usize, usize, usize, Cube3DState)>,
        link_4d_src: &mut Option<usize>,
        confirm_remove_win_obj: &mut Option<(usize, usize, String)>,
        nd_filter_req: &mut Option<usize>,
        dropped_os_files: &[PathBuf],
        os_drop_target_win: &mut Option<usize>,
    ) {
        let win_rect = ui.available_rect_before_wrap();

        // Check internal drag-and-drop from Project Tree (volumes & 4D series)
        if let Some(dragged_series) = ui
            .ctx()
            .memory(|m| m.data.get_temp::<String>(egui::Id::new("drag_series_name")))
        {
            let ptr = ui.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()).or(i.pointer.latest_pos()));
            if let Some(pos) = ptr {
                if win_rect.contains(pos) {
                    ui.painter().rect_stroke(win_rect, 2.0, Stroke::new(2.5_f32, Color32::from_rgb(130, 60, 200)));
                    if ui.input(|i| i.pointer.any_released()) {
                        if let Some(s) = series_4d.iter().find(|s| s.name == dragged_series) {
                            let was_empty = win.items.is_empty();
                            win.add_series(s, volumes);
                            if was_empty {
                                if let Some(v0) = s.frames.first().and_then(|&vi| volumes.get(vi)) {
                                    win.inline_idx = v0.nx / 2;
                                    win.xline_idx = v0.ny / 2;
                                    win.time_idx = v0.nz / 2;
                                }
                            }
                            *active_win_id = win.id;
                        }
                    }
                }
            }
        }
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
        ui.painter().rect_filled(hdr_r, 0.0, pal.win_hdr_bg);
        if is_active {
            ui.painter().line_segment(
                [Pos2::new(hdr_r.left(), hdr_r.bottom()), Pos2::new(hdr_r.right(), hdr_r.bottom())],
                Stroke::new(2.0_f32, Color32::from_rgb(0, 102, 204)),
            );
        } else {
            ui.painter().line_segment(
                [Pos2::new(hdr_r.left(), hdr_r.bottom()), Pos2::new(hdr_r.right(), hdr_r.bottom())],
                Stroke::new(1.0_f32, pal.border),
            );
        }

        let sub_btn_r = Rect::from_min_size(Pos2::new(hdr_r.left() + 4.0, hdr_r.top() + 3.0), Vec2::new(24.0, 20.0));
        let sub_resp = ui.interact(sub_btn_r, ui.id().with(("obj_icon_btn", win.id)), egui::Sense::click());
        let sub_bg = if win.show_subpanel {
            pal.active_bg
        } else if sub_resp.hovered() {
            pal.btn_bg
        } else {
            Color32::TRANSPARENT
        };
        let sub_fg = if win.show_subpanel { pal.active_fg } else { pal.text_primary };
        ui.painter().rect_filled(sub_btn_r, 3.0, sub_bg);
        paint_icon(
            ui.painter(),
            sub_btn_r,
            egui_phosphor::regular::LIST_BULLETS,
            14.0,
            sub_fg,
        );
        if sub_resp.on_hover_text(crate::i18n::tr("Toggle Window Objects")).clicked() {
            win.show_subpanel = !win.show_subpanel;
        }

        let vis_names: Vec<String> = win
            .items
            .iter()
            .filter(|it| it.visible)
            .filter_map(|it| {
                if let Some(ref sname) = it.series_name {
                    if let Some(s) = series_4d.iter().find(|s| &s.name == sname && !s.frames.is_empty()) {
                        let f = win.scrubber_4d.frame_idx.min(s.frames.len() - 1);
                        let fname = volumes
                            .get(s.frames[f])
                            .map(|v| v.name.as_str())
                            .unwrap_or("?");
                        return Some(format!("{sname} [{}/{} {fname}]", f + 1, s.frames.len()));
                    }
                }
                volumes.get(it.vol_idx).map(|v| v.name.clone())
            })
            .collect();
        let title_names = match vis_names.len() {
            0 => tr("Empty").to_string(),
            1 => vis_names[0].clone(),
            2 => format!("{} + {}", vis_names[0], vis_names[1]),
            n => format!("{} + {} (+{})", vis_names[0], vis_names[1], n - 2),
        };

        let ctrl_right = hdr_r.right() - if can_close { 28.0 } else { 6.0 };
        let mut slice_changed = false;
        let mut stretch_changed = false;
        let ctrl_left = (hdr_r.left() + 164.0).min(ctrl_right - 60.0);

        let title_clip = Rect::from_min_max(
            Pos2::new(hdr_r.left() + 30.0, hdr_r.top()),
            Pos2::new((ctrl_left - 4.0).max(hdr_r.left() + 30.0), hdr_r.bottom()),
        );
        let display_title = match win.title.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(t) => format!("#{} {t} — {title_names}", win.id),
            None => format!("#{} — {title_names}", win.id),
        };
        ui.painter().with_clip_rect(title_clip).text(
            hdr_r.left_center() + Vec2::new(32.0, 0.0),
            egui::Align2::LEFT_CENTER,
            &display_title,
            FontId::proportional(11.5),
            pal.text_primary,
        );
        let title_resp = ui.interact(
            title_clip,
            egui::Id::new(("win_hdr_title", win.id)),
            egui::Sense::click(),
        );
        if let Some(ref c) = win.comment.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            title_resp.clone().on_hover_text(format!("{display_title}\n{c}"));
        }
        let editor_open_id = egui::Id::new(("win_title_editor_open", win.id));
        let editor_title_id = egui::Id::new(("win_title_editor_title", win.id));
        let editor_comment_id = egui::Id::new(("win_title_editor_comment", win.id));
        title_resp.context_menu(|ui| {
            if ui.button("Добавить заголовок и комментарий").clicked() {
                ui.data_mut(|d| {
                    d.insert_temp(editor_open_id, true);
                    d.insert_temp(editor_title_id, win.title.clone().unwrap_or_default());
                    d.insert_temp(editor_comment_id, win.comment.clone().unwrap_or_default());
                });
                ui.close_menu();
            }
            if (win.title.is_some() || win.comment.is_some())
                && ui.button("Очистить заголовок и комментарий").clicked()
            {
                win.title = None;
                win.comment = None;
                ui.close_menu();
            }
        });
        let mut editor_open = ui.data_mut(|d| d.get_temp::<bool>(editor_open_id).unwrap_or(false));
        if editor_open {
            let mut draft_title =
                ui.data_mut(|d| d.get_temp::<String>(editor_title_id).unwrap_or_default());
            let mut draft_comment =
                ui.data_mut(|d| d.get_temp::<String>(editor_comment_id).unwrap_or_default());
            let mut save_clicked = false;
            let mut cancel_clicked = false;
            egui::Window::new(format!("Заголовок и комментарий — окно #{}", win.id))
                .collapsible(false)
                .resizable(false)
                .open(&mut editor_open)
                .show(ui.ctx(), |ui| {
                    ui.label("Заголовок:");
                    ui.text_edit_singleline(&mut draft_title);
                    ui.add_space(4.0);
                    ui.label("Комментарий:");
                    ui.add(
                        egui::TextEdit::multiline(&mut draft_comment)
                            .desired_rows(3)
                            .desired_width(300.0),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("Сохранить").clicked() {
                            save_clicked = true;
                        }
                        if ui.button("Отмена").clicked() {
                            cancel_clicked = true;
                        }
                    });
                });
            if save_clicked {
                let t = draft_title.trim().to_string();
                let c = draft_comment.trim().to_string();
                win.title = if t.is_empty() { None } else { Some(t) };
                win.comment = if c.is_empty() { None } else { Some(c) };
                editor_open = false;
            } else if cancel_clicked {
                editor_open = false;
            }
            ui.data_mut(|d| {
                d.insert_temp(editor_open_id, editor_open);
                d.insert_temp(editor_title_id, draft_title);
                d.insert_temp(editor_comment_id, draft_comment);
            });
        }

        if ctrl_right - ctrl_left > 80.0 {
            let ctrl_rect = Rect::from_min_max(
                Pos2::new(ctrl_left, hdr_r.top() + 2.0),
                Pos2::new(ctrl_right, hdr_r.bottom() - 2.0),
            );
            let avail_w = ctrl_rect.width();
            let show_stretch = !win.render_3d && avail_w > 360.0;
            let op_widths = [28.0_f32, 22.0_f32, 22.0_f32, 22.0_f32];
            let base_fixed = 60.0_f32;
            let slice_w = 205.0_f32;
            let stretch_w = if show_stretch { 185.0_f32 } else { 0.0_f32 };
            let ops_budget = (avail_w - base_fixed - slice_w - stretch_w).max(0.0);
            let inline_count = if ops_budget >= 112.0 {
                4usize
            } else {
                let mut rem = (ops_budget - 28.0).max(0.0);
                let mut cnt = 0usize;
                for &w in &op_widths[..3] {
                    if rem >= w + 4.0 {
                        rem -= w + 4.0;
                        cnt += 1;
                    } else {
                        break;
                    }
                }
                cnt
            };

            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(ctrl_rect), |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.spacing_mut().interact_size.y = TOOLBAR_CTRL_H;
                    ui.spacing_mut().button_padding = Vec2::new(6.0, 2.0);
                    // Link icon button
                    let link_bg = if win.linked {
                        Color32::from_rgb(0, 100, 190)
                    } else {
                        pal.btn_bg
                    };
                    let link_hover = if win.linked {
                        Color32::from_rgb(0, 100, 190)
                    } else {
                        pal.active_bg
                    };
                    let link_fg = if win.linked { Color32::WHITE } else { pal.text_primary };
                    let link_glyph = if win.linked {
                        egui_phosphor::regular::LINK
                    } else {
                        egui_phosphor::regular::LINK_BREAK
                    };
                    if icon_btn(
                        ui,
                        Vec2::new(26.0, TOOLBAR_CTRL_H),
                        link_glyph,
                        13.5,
                        link_bg,
                        link_hover,
                        link_fg,
                        tr("Link this window's slice & zoom with other linked windows"),
                    )
                    .clicked()
                    {
                        win.linked = !win.linked;
                        if win.linked {
                            slice_changed = true;
                        }
                    }

                    // 2D / 3D toggle button inside unified window
                    let mode_lbl = if win.render_3d { "3D" } else { "2D" };
                    let mode_btn = egui::Button::new(
                        RichText::new(mode_lbl)
                            .strong()
                            .size(10.5)
                            .color(if win.render_3d { Color32::WHITE } else { pal.text_primary }),
                    )
                    .fill(if win.render_3d { Color32::from_rgb(0, 100, 190) } else { pal.btn_bg })
                    .min_size(Vec2::new(28.0, TOOLBAR_CTRL_H));
                    if ui.add(mode_btn).on_hover_text(crate::i18n::tr("Toggle 2D / 3D rendering in this window")).clicked() {
                        win.render_3d = !win.render_3d;
                    }

                    // Operations controls (compact inline icons + overflow dropdown when tight)
                    if inline_count < 4 {
                        let any_hidden_active = (inline_count..4).any(|idx| match idx {
                            0 => win.state_2d.true_aspect_ratio,
                            1 => win.state_2d.show_colorbar,
                            2 => win.state_2d.show_timelines,
                            3 => win.state_2d.show_header_plot,
                            _ => false,
                        });
                        let menu_text = RichText::new(egui_phosphor::regular::SLIDERS_HORIZONTAL)
                            .size(13.5)
                            .color(if any_hidden_active {
                                Color32::from_rgb(0, 100, 190)
                            } else {
                                pal.text_primary
                            });
                        let mb = ui.menu_button(menu_text, |ui| {
                            ui.set_min_width(155.0);
                            for idx in inline_count..4 {
                                match idx {
                                    0 => {
                                        if ui
                                            .checkbox(&mut win.state_2d.true_aspect_ratio, tr("True Aspect (1:1)"))
                                            .on_hover_text(crate::i18n::tr("Preserve 1:1 aspect ratio"))
                                            .changed()
                                        {
                                            if win.state_2d.true_aspect_ratio {
                                                win.state_2d.zoom_y = win.state_2d.zoom_x;
                                            }
                                            win.state_2d.invalidate_texture();
                                            stretch_changed = true;
                                        }
                                    }
                                    1 => {
                                        if ui.checkbox(&mut win.state_2d.show_colorbar, crate::i18n::tr("Colorbar")).changed() {
                                            win.state_2d.invalidate_texture();
                                        }
                                    }
                                    2 => {
                                        if ui.checkbox(&mut win.state_2d.show_timelines, crate::i18n::tr("Z-Lines")).changed() {
                                            win.state_2d.invalidate_texture();
                                        }
                                    }
                                    3 => {
                                        if ui.checkbox(&mut win.state_2d.show_header_plot, crate::i18n::tr("Header Plot")).changed() {
                                            win.state_2d.invalidate_texture();
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        });
                        mb.response.on_hover_text(crate::i18n::tr("View operations (1:1, Colorbar, Z-Lines, Header Plot)"));
                    }

                    for op_idx in (0..inline_count).rev() {
                        let w = op_widths[op_idx].max(24.0);
                        let active = match op_idx {
                            0 => win.state_2d.true_aspect_ratio,
                            1 => win.state_2d.show_colorbar,
                            2 => win.state_2d.show_timelines,
                            3 => win.state_2d.show_header_plot,
                            _ => false,
                        };
                        let (btn_r, btn_resp) = ui.allocate_exact_size(Vec2::new(w, TOOLBAR_CTRL_H), egui::Sense::click());
                        let bg = if active {
                            Color32::from_rgb(0, 100, 190)
                        } else if btn_resp.hovered() {
                            pal.active_bg
                        } else {
                            pal.btn_bg
                        };
                        let fg = if active { Color32::WHITE } else { pal.text_primary };
                        ui.painter().rect_filled(btn_r, 3.0, bg);
                        match op_idx {
                            0 => {
                                ui.painter().text(
                                    btn_r.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "1:1",
                                    FontId::proportional(10.5),
                                    fg,
                                );
                            }
                            1 => paint_icon(ui.painter(), btn_r, egui_phosphor::regular::PALETTE, 13.5, fg),
                            2 => paint_icon(ui.painter(), btn_r, egui_phosphor::regular::ROWS, 13.5, fg),
                            3 => paint_icon(ui.painter(), btn_r, egui_phosphor::regular::CHART_LINE, 13.5, fg),
                            _ => {}
                        }
                        let tip = match op_idx {
                            0 => tr("True Aspect (1:1)"),
                            1 => tr("Show Colorbar"),
                            2 => tr("Show Z-Lines"),
                            3 => tr("Show Header Plot"),
                            _ => "",
                        };
                        if btn_resp.on_hover_text(tip).clicked() {
                            match op_idx {
                                0 => {
                                    win.state_2d.true_aspect_ratio = !win.state_2d.true_aspect_ratio;
                                    if win.state_2d.true_aspect_ratio {
                                        win.state_2d.zoom_y = win.state_2d.zoom_x;
                                    }
                                    stretch_changed = true;
                                }
                                1 => win.state_2d.show_colorbar = !win.state_2d.show_colorbar,
                                2 => win.state_2d.show_timelines = !win.state_2d.show_timelines,
                                3 => win.state_2d.show_header_plot = !win.state_2d.show_header_plot,
                                _ => {}
                            }
                            win.state_2d.invalidate_texture();
                        }
                    }

                    if show_stretch {
                        let reset_btn = egui::Button::new(RichText::new(crate::i18n::tr("Reset")).size(10.5))
                            .min_size(Vec2::new(0.0, TOOLBAR_CTRL_H));
                        if ui.add(reset_btn).on_hover_text(crate::i18n::tr("Reset 2D stretch & pan")).clicked() {
                            win.state_2d.zoom_x = 1.0;
                            win.state_2d.zoom_y = 1.0;
                            win.state_2d.pan = Vec2::ZERO;
                            stretch_changed = true;
                        }
                        if ui
                            .add(egui::DragValue::new(&mut win.state_2d.zoom_y).speed(0.05).range(0.05..=1000.0).suffix("x"))
                            .on_hover_text(crate::i18n::tr("Vertical stretch (length)"))
                            .changed()
                        {
                            if win.state_2d.true_aspect_ratio {
                                win.state_2d.zoom_x = win.state_2d.zoom_y;
                            }
                            stretch_changed = true;
                        }
                        ui.label(RichText::new("H:").size(10.5).color(pal.text_muted));
                        if ui
                            .add(egui::DragValue::new(&mut win.state_2d.zoom_x).speed(0.05).range(0.05..=1000.0).suffix("x"))
                            .on_hover_text(crate::i18n::tr("Horizontal stretch (width)"))
                            .changed()
                        {
                            if win.state_2d.true_aspect_ratio {
                                win.state_2d.zoom_y = win.state_2d.zoom_x;
                            }
                            stretch_changed = true;
                        }
                        ui.label(RichText::new("W:").size(10.5).color(pal.text_muted));
                    }

                    // Per-window slice controls
                    if ui
                        .add(egui::DragValue::new(&mut win.slice_step).range(1..=50).speed(0.2))
                        .on_hover_text(crate::i18n::tr("Slice step increment"))
                        .changed()
                    {
                        slice_changed = true;
                    }
                    if let Some(vol) = win.first_visible_vol().and_then(|vi| volumes.get(vi)) {
                        if icon_btn(
                            ui,
                            Vec2::splat(TOOLBAR_CTRL_H),
                            egui_phosphor::regular::CARET_RIGHT,
                            12.0,
                            pal.btn_bg,
                            pal.active_bg,
                            pal.text_primary,
                            tr("Next slice"),
                        )
                        .clicked()
                        {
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
                        ui.label(RichText::new(format!("{cur_val}")).size(11.0).monospace());
                        if icon_btn(
                            ui,
                            Vec2::splat(TOOLBAR_CTRL_H),
                            egui_phosphor::regular::CARET_LEFT,
                            12.0,
                            pal.btn_bg,
                            pal.active_bg,
                            pal.text_primary,
                            tr("Previous slice"),
                        )
                        .clicked()
                        {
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

        if can_close {
            let close_r = Rect::from_min_size(Pos2::new(hdr_r.right() - 25.0, hdr_r.top() + 3.0), Vec2::splat(TOOLBAR_CTRL_H));
            let close_resp = ui.allocate_rect(close_r, egui::Sense::click());
            let close_bg = if close_resp.hovered() { Color32::from_rgb(248, 224, 224) } else { pal.btn_bg };
            ui.painter().rect_filled(close_r, 3.0, close_bg);
            paint_icon(ui.painter(), close_r, egui_phosphor::regular::X, 12.0, pal.text_primary);
            if close_resp.on_hover_text(crate::i18n::tr("Close window")).clicked() {
                *close_requested = true;
            }
        }

        // Per-window "Objects" sub-panel on the left of the window (resizable!)
        let max_sub_w = (body_r.width() - 80.0).max(80.0);
        let sub_w = if win.show_subpanel && body_r.width() > 160.0 {
            win.subpanel_w.clamp(80.0, max_sub_w)
        } else {
            0.0
        };
        let mut canvas_r = if sub_w > 0.0 {
            let sub_r = Rect::from_min_size(body_r.min, Vec2::new(sub_w, body_r.height()));
            let split_w = 5.0;
            let div_r = Rect::from_min_size(Pos2::new(sub_r.right(), body_r.top()), Vec2::new(split_w, body_r.height()));

            let div_resp = ui.interact(div_r, ui.id().with(("win_sub_div", win.id)), egui::Sense::drag());
            if div_resp.hovered() || div_resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if div_resp.dragged() {
                win.subpanel_w = (win.subpanel_w + div_resp.drag_delta().x).clamp(80.0, max_sub_w);
            }
            ui.painter().rect_filled(
                div_r,
                0.0,
                if div_resp.hovered() || div_resp.dragged() {
                    pal.active_bg
                } else {
                    pal.border
                },
            );

            ui.painter().rect_filled(sub_r, 0.0, pal.subpanel_bg);
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sub_r.shrink(6.0)), |ui| {
                ui.label(RichText::new(crate::i18n::tr("Window Objects")).strong().size(11.0).color(pal.text_primary));
                ui.separator();
                if !win.render_3d && !win.items.is_empty() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let r_bg = if win.state_2d.ruler_active {
                            Color32::from_rgb(0, 100, 190)
                        } else {
                            pal.btn_bg
                        };
                        let r_fg = if win.state_2d.ruler_active {
                            Color32::WHITE
                        } else {
                            pal.text_primary
                        };
                        let r_btn = egui::Button::new(
                            RichText::new(format!("{} {}", egui_phosphor::regular::RULER, tr("Ruler")))
                                .size(10.5)
                                .color(r_fg),
                        )
                        .fill(r_bg)
                        .min_size(Vec2::new(0.0, 20.0));
                        if ui
                            .add(r_btn)
                            .on_hover_text(crate::i18n::tr("Toggle 2D distance/time ruler (R)"))
                            .clicked()
                        {
                            win.state_2d.ruler_active = !win.state_2d.ruler_active;
                        }
                        if win.state_2d.show_header_plot {
                            egui::ComboBox::from_id_salt(("hdr_plot_field", win.id))
                                .selected_text(win.state_2d.header_plot_field.label())
                                .width(72.0)
                                .show_ui(ui, |ui| {
                                    for f in [
                                        HeaderPlotField::Offset,
                                        HeaderPlotField::CdpX,
                                        HeaderPlotField::Elevation,
                                        HeaderPlotField::InlineOrXline,
                                        HeaderPlotField::TraceId,
                                    ] {
                                        if ui
                                            .selectable_value(
                                                &mut win.state_2d.header_plot_field,
                                                f,
                                                f.label(),
                                            )
                                            .changed()
                                        {
                                            win.state_2d.invalidate_texture();
                                        }
                                    }
                                });
                        }
                    });
                    ui.add_space(4.0);
                }
                if win.items.is_empty() {
                    ui.label(RichText::new(crate::i18n::tr("Drag dataset from Project Objects")).size(10.5).color(pal.text_muted));
                } else {
                    egui::ScrollArea::both().id_salt(("win_objs_scroll", win.id)).show(ui, |ui| {
                        let has_3d_vol = win
                            .first_visible_vol()
                            .and_then(|vi| volumes.get(vi))
                            .map(|v| v.is_3d)
                            .unwrap_or(false);
                        let visible_indices: Vec<usize> = win
                            .items
                            .iter()
                            .enumerate()
                            .filter(|(_, it)| it.visible)
                            .map(|(i, _)| i)
                            .collect();
                        let total_items = win.items.len();

                        if total_items >= 2 && !win.render_3d {
                            ui.label(RichText::new(crate::i18n::tr("Layer Blend")).strong().size(11.0).color(pal.text_primary));
                            ui.separator();
                            let mut blend_tex_changed = false;
                            let vis_a_idx = visible_indices.first().copied();
                            let vis_b_idx = visible_indices.get(1).copied();
                            let name_a = vis_a_idx
                                .and_then(|i| volumes.get(win.items[i].vol_idx))
                                .map(|v| v.name.as_str())
                                .unwrap_or(tr("None"));
                            let name_b = vis_b_idx
                                .and_then(|i| volumes.get(win.items[i].vol_idx))
                                .map(|v| v.name.as_str())
                                .unwrap_or(tr("None"));
                            let mut pick_a: Option<usize> = None;
                            let mut pick_b: Option<usize> = None;
                            let mut swap_ab = false;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                ui.label(RichText::new("A:").size(10.0).strong().color(Color32::from_rgb(0, 102, 204)));
                                egui::ComboBox::from_id_salt(("win_layer_a_sel", win.id))
                                    .selected_text(name_a)
                                    .width(114.0)
                                    .show_ui(ui, |ui| {
                                        for (ii, it) in win.items.iter().enumerate() {
                                            if let Some(v) = volumes.get(it.vol_idx) {
                                                let selected = vis_a_idx == Some(ii);
                                                if ui.selectable_label(selected, &v.name).clicked() && !selected {
                                                    pick_a = Some(ii);
                                                }
                                            }
                                        }
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                ui.label(RichText::new("B:").size(10.0).strong().color(Color32::from_rgb(200, 100, 25)));
                                egui::ComboBox::from_id_salt(("win_layer_b_sel", win.id))
                                    .selected_text(name_b)
                                    .width(82.0)
                                    .show_ui(ui, |ui| {
                                        for (ii, it) in win.items.iter().enumerate() {
                                            if vis_a_idx == Some(ii) {
                                                continue;
                                            }
                                            if let Some(v) = volumes.get(it.vol_idx) {
                                                let selected = vis_b_idx == Some(ii);
                                                if ui.selectable_label(selected, &v.name).clicked() && !selected {
                                                    pick_b = Some(ii);
                                                }
                                            }
                                        }
                                    });
                                if vis_a_idx.is_some() && vis_b_idx.is_some() && ui.small_button(crate::i18n::tr("Swap")).on_hover_text(crate::i18n::tr("Swap Layer A and Layer B")).clicked() {
                                    swap_ab = true;
                                }
                            });
                            if let Some(ia) = pick_a {
                                let mut picked = win.items.remove(ia);
                                picked.visible = true;
                                win.items.insert(0, picked);
                                blend_tex_changed = true;
                            } else if let Some(ib) = pick_b {
                                let anchor = win.items.iter().position(|it| it.visible).unwrap_or(0);
                                let mut picked = win.items.remove(ib);
                                picked.visible = true;
                                let new_anchor = if ib < anchor { anchor - 1 } else { anchor };
                                let insert_at = (new_anchor + 1).min(win.items.len());
                                win.items.insert(insert_at, picked);
                                blend_tex_changed = true;
                            } else if swap_ab {
                                if let (Some(a), Some(b)) = (vis_a_idx, vis_b_idx) {
                                    win.items.swap(a, b);
                                    blend_tex_changed = true;
                                }
                            }
                            let visible_indices: Vec<usize> = win
                                .items
                                .iter()
                                .enumerate()
                                .filter(|(_, it)| it.visible)
                                .map(|(i, _)| i)
                                .collect();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                ui.label(RichText::new(crate::i18n::tr("Mode")).size(10.0).color(pal.text_muted));
                                egui::ComboBox::from_id_salt(("win_blend_mode", win.id))
                                    .selected_text(win.state_2d.blend_mode.label())
                                    .width(102.0)
                                    .show_ui(ui, |ui| {
                                        for m in BlendMode::ALL {
                                            if ui.selectable_value(&mut win.state_2d.blend_mode, m, m.label()).changed() {
                                                blend_tex_changed = true;
                                            }
                                        }
                                    });
                            });
                            match win.state_2d.blend_mode {
                                BlendMode::Alpha => {
                                    if ui
                                        .add(
                                            egui::Slider::new(&mut win.state_2d.blend_alpha, 0.0..=1.0)
                                                .step_by(0.01)
                                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                                .text(crate::i18n::tr("Opacity")),
                                        )
                                        .changed()
                                    {
                                        blend_tex_changed = true;
                                    }
                                }
                                BlendMode::SwipeCurtain => {
                                    ui.add(
                                        egui::Slider::new(&mut win.state_2d.blend_swipe_pos, 0.02..=0.98)
                                            .step_by(0.01)
                                            .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                            .text(crate::i18n::tr("Split")),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let dir_lbl = if win.state_2d.blend_swipe_vertical { tr("Vert") } else { tr("Horiz") };
                                        if ui
                                            .small_button(dir_lbl)
                                            .on_hover_text(crate::i18n::tr("Toggle vertical/horizontal curtain split"))
                                            .clicked()
                                        {
                                            win.state_2d.blend_swipe_vertical = !win.state_2d.blend_swipe_vertical;
                                        }
                                        ui.checkbox(&mut win.state_2d.blend_invert, crate::i18n::tr("Swap"));
                                    });
                                }
                                BlendMode::Checkerboard => {
                                    if ui
                                        .add(egui::Slider::new(&mut win.state_2d.blend_checker_cells, 2..=32).text(crate::i18n::tr("Grid")))
                                        .changed()
                                    {
                                        blend_tex_changed = true;
                                    }
                                    if ui.checkbox(&mut win.state_2d.blend_invert, crate::i18n::tr("Invert")).changed() {
                                        blend_tex_changed = true;
                                    }
                                }
                                BlendMode::Interleaved => {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        ui.label(RichText::new(crate::i18n::tr("Traces")).size(10.0).color(pal.text_muted));
                                        if ui
                                            .add(egui::DragValue::new(&mut win.state_2d.blend_interleave_traces).speed(0.5).range(1..=200))
                                            .changed()
                                        {
                                            blend_tex_changed = true;
                                        }
                                        if ui.checkbox(&mut win.state_2d.blend_invert, crate::i18n::tr("Inv")).changed() {
                                            blend_tex_changed = true;
                                        }
                                    });
                                }
                                BlendMode::WiggleOverColor => {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(crate::i18n::tr("A: Color | B: Wiggle")).size(10.0).color(pal.text_muted));
                                        if visible_indices.len() >= 2 && ui.small_button(crate::i18n::tr("Swap A/B")).clicked() {
                                            win.items.swap(visible_indices[0], visible_indices[1]);
                                            blend_tex_changed = true;
                                        }
                                    });
                                }
                            }
                            if blend_tex_changed {
                                win.state_2d.invalidate_texture();
                            }
                            ui.add_space(4.0);
                            ui.separator();
                        }

                        let visible_indices: Vec<usize> = win
                            .items
                            .iter()
                            .enumerate()
                            .filter(|(_, it)| it.visible)
                            .map(|(i, _)| i)
                            .collect();
                        let mut swap_req: Option<(usize, usize)> = None;
                        let show_badges = visible_indices.len() >= 2;
                        for (ii, item) in win.items.iter_mut().enumerate() {
                            let vi = item.vol_idx;
                            if let Some(v) = volumes.get(vi) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    if ui.checkbox(&mut item.visible, "").on_hover_text(crate::i18n::tr("Show / Hide in this window")).changed() {
                                        win.state_2d.invalidate_texture();
                                    }
                                    if icon_btn(
                                        ui,
                                        Vec2::splat(18.0),
                                        egui_phosphor::regular::X,
                                        11.0,
                                        pal.btn_bg,
                                        Color32::from_rgb(248, 224, 224),
                                        pal.text_primary,
                                        tr("Remove from window"),
                                    )
                                    .clicked()
                                    {
                                        *confirm_remove_win_obj = Some((win.id, ii, v.name.clone()));
                                    }
                                    if total_items >= 2 {
                                        let disabled_fg = Color32::from_rgb(178, 185, 198);
                                        let can_up = ii > 0;
                                        if icon_btn(
                                            ui,
                                            Vec2::splat(18.0),
                                            egui_phosphor::regular::CARET_UP,
                                            11.0,
                                            pal.btn_bg,
                                            if can_up { pal.active_bg } else { pal.btn_bg },
                                            if can_up { pal.text_primary } else { disabled_fg },
                                            tr("Move layer earlier (A)"),
                                        )
                                        .clicked()
                                            && can_up
                                        {
                                            swap_req = Some((ii, ii - 1));
                                        }

                                        let can_dn = ii + 1 < total_items;
                                        if icon_btn(
                                            ui,
                                            Vec2::splat(18.0),
                                            egui_phosphor::regular::CARET_DOWN,
                                            11.0,
                                            pal.btn_bg,
                                            if can_dn { pal.active_bg } else { pal.btn_bg },
                                            if can_dn { pal.text_primary } else { disabled_fg },
                                            tr("Move layer later (B)"),
                                        )
                                        .clicked()
                                            && can_dn
                                        {
                                            swap_req = Some((ii, ii + 1));
                                        }
                                    }
                                    if show_badges {
                                        if let Some(vis_rank) = visible_indices.iter().position(|&idx| idx == ii) {
                                            let badge = match vis_rank {
                                                0 => "[A]",
                                                1 => "[B]",
                                                _ => "[+]",
                                            };
                                            let bcol = if vis_rank == 0 {
                                                Color32::from_rgb(0, 102, 204)
                                            } else {
                                                Color32::from_rgb(160, 75, 15)
                                            };
                                            ui.label(RichText::new(badge).size(10.0).strong().color(bcol));
                                        }
                                    }
                                    if item.series_name.is_some() {
                                        ui.label(
                                            RichText::new("[4D]")
                                                .size(10.0)
                                                .strong()
                                                .color(Color32::from_rgb(130, 60, 200)),
                                        );
                                    }
                                    let disp_name = item.series_name.as_deref().unwrap_or(v.name.as_str());
                                    ui.label(RichText::new(disp_name).size(11.0).strong());
                                });
                                let mut obj_changed = false;
                                let stable_id = item.series_name.clone().unwrap_or_else(|| v.name.clone());
                                egui::CollapsingHeader::new(
                                    RichText::new(crate::i18n::tr("Display & Scale"))
                                        .size(10.5)
                                        .color(pal.text_muted),
                                )
                                .id_salt(("win_obj_props", win.id, &stable_id))
                                .default_open(ii == 0)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        ui.label(RichText::new(crate::i18n::tr("Gain")).size(10.0).color(Color32::GRAY));
                                        if ui
                                            .add(egui::DragValue::new(&mut item.gain).speed(0.1).range(0.01..=100_000.0).prefix("x"))
                                            .changed()
                                        {
                                            obj_changed = true;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        ui.label(RichText::new(crate::i18n::tr("Clip")).size(10.0).color(Color32::GRAY));
                                        egui::ComboBox::from_id_salt(("obj_clip_mode", win.id, &stable_id))
                                            .selected_text(item.clip_mode.label())
                                            .width(76.0)
                                            .show_ui(ui, |ui| {
                                                for m in ClipMode::ALL {
                                                    if ui.selectable_value(&mut item.clip_mode, m, m.label()).changed() {
                                                        if m == ClipMode::Manual && item.clip_min >= item.clip_max {
                                                            item.clip_min = v.min_amp;
                                                            item.clip_max = v.max_amp;
                                                        }
                                                        obj_changed = true;
                                                    }
                                                }
                                            });
                                    });
                                    if item.clip_mode != ClipMode::Manual {
                                        if ui
                                            .add(
                                                egui::Slider::new(&mut item.clip_percentile, 50.0..=100.0)
                                                    .step_by(0.1)
                                                    .suffix("%"),
                                            )
                                            .on_hover_text(crate::i18n::tr("Percentile clip (suppresses FWI/RTM singularities)"))
                                            .changed()
                                        {
                                            obj_changed = true;
                                        }
                                    }
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        ui.label(RichText::new(crate::i18n::tr("Min")).size(10.0).color(Color32::GRAY));
                                        if ui.add(egui::DragValue::new(&mut item.clip_min).speed(0.05)).changed() {
                                            if item.clip_mode != ClipMode::Manual {
                                                item.clip_max = v.max_amp;
                                            }
                                            item.clip_mode = ClipMode::Manual;
                                            obj_changed = true;
                                        }
                                        ui.label(RichText::new(crate::i18n::tr("Max")).size(10.0).color(Color32::GRAY));
                                        if ui.add(egui::DragValue::new(&mut item.clip_max).speed(0.05)).changed() {
                                            if item.clip_mode != ClipMode::Manual {
                                                item.clip_min = v.min_amp;
                                            }
                                            item.clip_mode = ClipMode::Manual;
                                            obj_changed = true;
                                        }
                                    });
                                    if item.clip_mode == ClipMode::Manual && ui.small_button(crate::i18n::tr("Auto %")).clicked() {
                                        item.clip_mode = if item.cmap.is_sequential() || v.min_amp >= 0.0 {
                                            ClipMode::AsymmetricPercentile
                                        } else {
                                            ClipMode::SymmetricPercentile
                                        };
                                        item.clip_min = v.min_amp;
                                        item.clip_max = v.max_amp;
                                        obj_changed = true;
                                    }
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        if ui.checkbox(&mut item.agc_enabled, "AGC").changed() {
                                            obj_changed = true;
                                        }
                                        if item.agc_enabled {
                                            if ui
                                                .add(egui::DragValue::new(&mut item.agc_win_ms).speed(5.0).range(20.0..=1000.0).suffix(" ms"))
                                                .changed()
                                            {
                                                obj_changed = true;
                                            }
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        if ui.checkbox(&mut item.show_color, crate::i18n::tr("Color")).changed() {
                                            obj_changed = true;
                                        }
                                        if ui.checkbox(&mut item.show_wiggle, crate::i18n::tr("Wiggle")).changed() {
                                            obj_changed = true;
                                        }
                                        if ui
                                            .checkbox(&mut item.reversed_polarity, tr("Rev"))
                                            .on_hover_text(crate::i18n::tr("Reversed polarity"))
                                            .changed()
                                        {
                                            obj_changed = true;
                                        }
                                    });
                                    egui::ComboBox::from_id_salt(("obj_cmap_combo", win.id, &stable_id))
                                        .selected_text(item.cmap.label())
                                        .width(126.0)
                                        .show_ui(ui, |ui| {
                                            for cm in Colormap::ALL {
                                                if ui.selectable_value(&mut item.cmap, cm, cm.label()).changed() {
                                                    if cm.is_sequential()
                                                        && v.min_amp >= 0.0
                                                        && item.clip_mode == ClipMode::SymmetricPercentile
                                                    {
                                                        item.clip_mode = ClipMode::AsymmetricPercentile;
                                                    }
                                                    obj_changed = true;
                                                }
                                            }
                                        });
                                    if v.source.dataset_kind() == DatasetKind::Segy {
                                        let has_filter = v
                                            .source
                                            .segy_filter()
                                            .map(|f| !f.is_default())
                                            .unwrap_or(false);
                                        let fold = v
                                            .source
                                            .segy_multidim_info()
                                            .map(|i| i.estimated_max_fold)
                                            .unwrap_or(1);
                                        let btn_lbl = if has_filter {
                                            RichText::new(crate::i18n::tr("Header Filters (Active)"))
                                                .size(10.0)
                                                .strong()
                                                .color(Color32::from_rgb(185, 85, 0))
                                        } else if fold > 1 {
                                            RichText::new(i18n::tr_header_filters_fold(fold))
                                                .size(10.0)
                                                .strong()
                                                .color(Color32::from_rgb(185, 85, 0))
                                        } else {
                                            RichText::new(crate::i18n::tr("Header Filters...")).size(10.0)
                                        };
                                        if ui
                                            .small_button(btn_lbl)
                                            .on_hover_text(crate::i18n::tr("Filter traces by Offset, FFID, ShotPoint, or custom SEG-Y headers"))
                                            .clicked()
                                        {
                                            *nd_filter_req = Some(vi);
                                        }
                                    }
                                });
                                if obj_changed {
                                    win.state_2d.invalidate_texture();
                                }
                                ui.add_space(2.0);
                            }
                        }
                        if let Some((a, b)) = swap_req {
                            win.items.swap(a, b);
                            win.state_2d.invalidate_texture();
                        }
                        if win.render_3d || has_3d_vol {
                            ui.add_space(6.0);
                            ui.label(RichText::new(crate::i18n::tr("3D Cube & Cut Plane")).strong().size(11.0).color(pal.text_primary));
                            ui.separator();
                            let (nx, ny, nz) = win
                                .first_visible_vol()
                                .and_then(|vi| volumes.get(vi))
                                .map(|v| (v.nx, v.ny, v.nz))
                                .unwrap_or((1, 1, 1));
                            let mut cube_slice_changed = false;
                            if nx > 1 {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut win.state_3d.show_inline, crate::i18n::tr("Inline")).changed() {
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
                                    if ui.checkbox(&mut win.state_3d.show_xline, crate::i18n::tr("Xline")).changed() {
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
                                    if ui.checkbox(&mut win.state_3d.show_time, "Z").changed() {
                                        cube_slice_changed = true;
                                    }
                                    if ui.add(egui::Slider::new(&mut win.time_idx, 0..=nz.saturating_sub(1)).show_value(false)).changed() {
                                        win.state_2d.invalidate_texture();
                                        cube_slice_changed = true;
                                    }
                                });
                            }
                            if ui.checkbox(&mut win.state_3d.cutaway_mode, crate::i18n::tr("Cutaway")).changed() {
                                cube_slice_changed = true;
                            }
                            if ui.checkbox(&mut win.state_3d.show_box, crate::i18n::tr("Cube Box")).changed() {
                                cube_slice_changed = true;
                            }
                            if ui.checkbox(&mut win.state_3d.show_cut, crate::i18n::tr("Cut Plane")).changed() {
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
                                if ui.add(egui::Slider::new(&mut win.state_3d.cut_dip_deg, -45.0..=45.0).text(crate::i18n::tr("Dip°"))).changed() {
                                    win.state_2d.invalidate_texture();
                                    cube_slice_changed = true;
                                }
                                if ui.add(egui::Slider::new(&mut win.state_3d.cut_offset, -0.45..=0.45).text(crate::i18n::tr("Off"))).changed() {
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

        // Synchronize 4D Series frames & draw 4D Iteration Scrubber bar if any visible item is a 4D series
        let primary_series: Option<&Series4D> = win
            .items
            .iter()
            .filter(|it| it.visible)
            .find_map(|it| it.series_name.as_ref().and_then(|sn| series_4d.iter().find(|s| &s.name == sn)));
        if let Some(series) = primary_series {
            let n_frames = series.frames.len().max(1);
            if win.scrubber_4d.frame_idx >= n_frames {
                win.scrubber_4d.frame_idx = n_frames - 1;
            }
            let mut series_changed = false;
            if win.scrubber_4d.playing && n_frames >= 2 {
                let interval = 1.0 / win.scrubber_4d.fps.clamp(0.5, 30.0);
                if win.scrubber_4d.last_tick.elapsed().as_secs_f32() >= interval {
                    win.scrubber_4d.last_tick = std::time::Instant::now();
                    if win.scrubber_4d.frame_idx + 1 < n_frames {
                        win.scrubber_4d.frame_idx += 1;
                        series_changed = true;
                    } else if win.scrubber_4d.loop_play {
                        win.scrubber_4d.frame_idx = 0;
                        series_changed = true;
                    } else {
                        win.scrubber_4d.playing = false;
                    }
                }
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(
                    (1.0 / win.scrubber_4d.fps.clamp(1.0, 30.0)).min(0.25),
                ));
            }

            if canvas_r.height() > 80.0 && canvas_r.width() > 140.0 {
                let bar_h = 28.0_f32;
                let scrubber_r = Rect::from_min_max(
                    Pos2::new(canvas_r.left(), canvas_r.bottom() - bar_h),
                    canvas_r.max,
                );
                canvas_r.max.y -= bar_h;
                ui.painter().rect_filled(scrubber_r, 0.0, pal.win_hdr_bg);
                ui.painter().line_segment(
                    [Pos2::new(scrubber_r.left(), scrubber_r.top()), Pos2::new(scrubber_r.right(), scrubber_r.top())],
                    Stroke::new(1.0_f32, pal.border),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(scrubber_r.shrink2(Vec2::new(6.0, 3.0))), |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let play_bg = if win.scrubber_4d.playing {
                            Color32::from_rgb(0, 100, 190)
                        } else {
                            pal.btn_bg
                        };
                        let play_hover = if win.scrubber_4d.playing {
                            Color32::from_rgb(0, 100, 190)
                        } else {
                            pal.active_bg
                        };
                        let play_fg = if win.scrubber_4d.playing { Color32::WHITE } else { pal.text_primary };
                        let play_glyph = if win.scrubber_4d.playing {
                            egui_phosphor::regular::PAUSE
                        } else {
                            egui_phosphor::regular::PLAY
                        };
                        if icon_btn(
                            ui,
                            Vec2::new(24.0, 20.0),
                            play_glyph,
                            12.0,
                            play_bg,
                            play_hover,
                            play_fg,
                            "Play / Pause 4D evolution",
                        )
                        .clicked()
                        {
                            win.scrubber_4d.playing = !win.scrubber_4d.playing;
                            win.scrubber_4d.last_tick = std::time::Instant::now();
                        }

                        if icon_btn(
                            ui,
                            Vec2::splat(20.0),
                            egui_phosphor::regular::CARET_LEFT,
                            12.0,
                            pal.btn_bg,
                            pal.active_bg,
                            pal.text_primary,
                            tr("Previous iteration"),
                        )
                        .clicked()
                        {
                            win.scrubber_4d.playing = false;
                            win.scrubber_4d.live_follow = false;
                            win.scrubber_4d.frame_idx = win.scrubber_4d.frame_idx.saturating_sub(1);
                            series_changed = true;
                        }
                        let slider_w = (scrubber_r.width() - 360.0).clamp(48.0, 220.0);
                        ui.spacing_mut().slider_width = slider_w;
                        if ui
                            .add(egui::Slider::new(&mut win.scrubber_4d.frame_idx, 0..=n_frames.saturating_sub(1)).show_value(false))
                            .changed()
                        {
                            win.scrubber_4d.playing = false;
                            win.scrubber_4d.live_follow = false;
                            series_changed = true;
                        }
                        if icon_btn(
                            ui,
                            Vec2::splat(20.0),
                            egui_phosphor::regular::CARET_RIGHT,
                            12.0,
                            pal.btn_bg,
                            pal.active_bg,
                            pal.text_primary,
                            tr("Next iteration"),
                        )
                        .clicked()
                        {
                            win.scrubber_4d.playing = false;
                            win.scrubber_4d.live_follow = false;
                            win.scrubber_4d.frame_idx = (win.scrubber_4d.frame_idx + 1).min(n_frames.saturating_sub(1));
                            series_changed = true;
                        }

                        let cur_vidx = series.frames[win.scrubber_4d.frame_idx];
                        let cur_fname = volumes
                            .get(cur_vidx)
                            .map(|v| v.name.as_str())
                            .unwrap_or("?");
                        let short_name: String = if cur_fname.chars().count() > 20 {
                            let tail: String = cur_fname.chars().take(19).collect();
                            format!("{tail}…")
                        } else {
                            cur_fname.to_string()
                        };
                        ui.label(
                            RichText::new(i18n::tr_frame_of(
                                win.scrubber_4d.frame_idx + 1,
                                n_frames,
                                &short_name,
                            ))
                            .size(10.5)
                            .monospace()
                            .strong()
                            .color(pal.text_primary),
                        )
                        .on_hover_text(cur_fname);

                        if scrubber_r.width() > 380.0 {
                            ui.separator();
                            ui.label(RichText::new("FPS").size(10.0).color(pal.text_muted));
                            ui.add(egui::DragValue::new(&mut win.scrubber_4d.fps).speed(0.2).range(0.5..=30.0));
                            ui.checkbox(&mut win.scrubber_4d.loop_play, crate::i18n::tr("Loop"));
                        }

                        if scrubber_r.width() > 470.0 {
                            let live_on = win.scrubber_4d.live_follow;
                            let live_btn = egui::Button::new(
                                RichText::new(crate::i18n::tr("Live"))
                                    .size(10.0)
                                    .strong()
                                    .color(if live_on { Color32::WHITE } else { pal.text_primary }),
                            )
                            .fill(if live_on { Color32::from_rgb(20, 145, 75) } else { pal.btn_bg })
                            .small();
                            if ui
                                .add(live_btn)
                                .on_hover_text(crate::i18n::tr("Live Watch: auto-jump to newly detected iterations in folder"))
                                .clicked()
                            {
                                win.scrubber_4d.live_follow = !win.scrubber_4d.live_follow;
                                if win.scrubber_4d.live_follow {
                                    win.scrubber_4d.playing = false;
                                    win.scrubber_4d.frame_idx = n_frames.saturating_sub(1);
                                    series_changed = true;
                                }
                            }

                            let is_locked = win
                                .items
                                .iter()
                                .find(|it| it.visible && it.series_name.is_some())
                                .map(|it| it.clip_mode == ClipMode::Manual)
                                .unwrap_or(false);
                            let lock_btn = egui::Button::new(
                                RichText::new(if is_locked { tr("Clip Locked") } else { tr("Lock Clip") })
                                    .size(10.0)
                                    .color(if is_locked { Color32::WHITE } else { pal.text_primary }),
                            )
                            .fill(if is_locked { Color32::from_rgb(0, 100, 190) } else { pal.btn_bg })
                            .small();
                            if ui
                                .add(lock_btn)
                                .on_hover_text(crate::i18n::tr("Freeze colorbar min/max across all 4D iterations"))
                                .clicked()
                            {
                                let (lo, hi) = win.state_2d.eff_range;
                                for it in &mut win.items {
                                    if it.series_name.is_some() {
                                        if is_locked {
                                            it.clip_mode = ClipMode::AsymmetricPercentile;
                                        } else {
                                            it.clip_mode = ClipMode::Manual;
                                            it.clip_min = lo;
                                            it.clip_max = hi;
                                        }
                                    }
                                }
                                win.state_2d.invalidate_texture();
                            }
                        }
                    });
                });
            }

            for it in &mut win.items {
                if let Some(ref sn) = it.series_name {
                    if let Some(s) = series_4d.iter().find(|s| &s.name == sn && !s.frames.is_empty()) {
                        let fi = win.scrubber_4d.frame_idx.min(s.frames.len() - 1);
                        it.vol_idx = s.frames[fi];
                    }
                }
            }
            if series_changed {
                win.state_2d.invalidate_texture();
                if win.linked {
                    *link_4d_src = Some(win.scrubber_4d.frame_idx);
                }
            }
        }

        // Render active visible volume(s) in this window
        let visible_items: Vec<WindowObject> = win
            .items
            .iter()
            .filter(|it| it.visible && volumes.get(it.vol_idx).is_some())
            .cloned()
            .collect();
        if let Some(w_item) = visible_items.first().cloned() {
            let vol_idx = w_item.vol_idx;
            if let Some(vol) = volumes.get(vol_idx) {
                if !win.render_3d {
                        let slice_idx = match win.slice_axis {
                            SliceAxis::Inline => win.inline_idx,
                            SliceAxis::Crossline => win.xline_idx,
                            SliceAxis::TimeSlice => win.time_idx,
                            SliceAxis::ArbitraryCut => 0,
                        };
                        win.cached_slices
                            .retain(|vidx, _| visible_items.iter().any(|it| it.vol_idx == *vidx));
                        win.last_valid_slices
                            .retain(|vidx, _| visible_items.iter().any(|it| it.vol_idx == *vidx));

                        let mut layer_keys = Vec::with_capacity(visible_items.len());
                        let mut comp_hasher = DefaultHasher::new();
                        let mut any_loading = false;
                        let mut any_preview = false;

                        for it in &visible_items {
                            let v = &volumes[it.vol_idx];
                            let mut slice_hasher = DefaultHasher::new();
                            data_gen.hash(&mut slice_hasher);
                            v.source.id().hash(&mut slice_hasher);
                            v.source.geometry_gen().hash(&mut slice_hasher);
                            it.vol_idx.hash(&mut slice_hasher);
                            (win.slice_axis as u8).hash(&mut slice_hasher);
                            slice_idx.hash(&mut slice_hasher);
                            win.state_3d.cut_az_deg.to_bits().hash(&mut slice_hasher);
                            win.state_3d.cut_dip_deg.to_bits().hash(&mut slice_hasher);
                            win.state_3d.cut_offset.to_bits().hash(&mut slice_hasher);
                            bp_enabled.hash(&mut slice_hasher);
                            for f in bp_freqs {
                                f.to_bits().hash(&mut slice_hasher);
                            }
                            it.agc_enabled.hash(&mut slice_hasher);
                            it.agc_win_ms.to_bits().hash(&mut slice_hasher);
                            let slice_key = slice_hasher.finish();
                            let preview_slice_key = slice_key ^ 0x5052_4556_4945_5738;

                            let has_exact = matches!(win.cached_slices.get(&it.vol_idx), Some((k, _)) if *k == slice_key);
                            if !has_exact {
                                let raw_key = SliceRequestKey::new(
                                    v.source.id(),
                                    v.source.geometry_gen(),
                                    win.slice_axis,
                                    slice_idx,
                                    win.state_3d.cut_az_deg,
                                    win.state_3d.cut_dip_deg,
                                    win.state_3d.cut_offset,
                                    1,
                                );
                                if let Some(raw_arc) = cache_manager.get_slice(&raw_key) {
                                    let slice = process_slice_for_display(
                                        &raw_arc,
                                        bp_enabled,
                                        bp_freqs,
                                        it.agc_enabled,
                                        it.agc_win_ms,
                                    );
                                    win.last_valid_slices.insert(it.vol_idx, slice.clone());
                                    win.cached_slices.insert(it.vol_idx, (slice_key, slice));
                                } else {
                                    any_loading = true;
                                    let want_preview = v.source.supports_progressive_preview_for_axis(win.slice_axis);
                                    let preview_stride = if v.source.dataset_kind() == DatasetKind::Segy { 8 } else { 4 };
                                    if want_preview {
                                        let has_prev_cached = matches!(
                                            win.cached_slices.get(&it.vol_idx),
                                            Some((k, _)) if *k == preview_slice_key
                                        );
                                        if has_prev_cached {
                                            any_preview = true;
                                        } else {
                                            let preview_key = SliceRequestKey::new(
                                                v.source.id(),
                                                v.source.geometry_gen(),
                                                win.slice_axis,
                                                slice_idx,
                                                win.state_3d.cut_az_deg,
                                                win.state_3d.cut_dip_deg,
                                                win.state_3d.cut_offset,
                                                preview_stride,
                                            );
                                            if let Some(prev_arc) = cache_manager.get_slice(&preview_key) {
                                                let prev_slice = process_slice_for_display(
                                                    &prev_arc,
                                                    bp_enabled,
                                                    bp_freqs,
                                                    it.agc_enabled,
                                                    it.agc_win_ms,
                                                );
                                                win.cached_slices.insert(it.vol_idx, (preview_slice_key, prev_slice));
                                                any_preview = true;
                                            }
                                        }
                                    }
                                    let slot = SliceSlotId {
                                        win_id: win.id,
                                        vol_id: v.source.id(),
                                        plane_tag: 0,
                                    };
                                    scheduler.request_slice_progressive(
                                        slot,
                                        raw_key,
                                        if want_preview { Some(preview_stride) } else { None },
                                        v.source.clone(),
                                        cache_manager.clone(),
                                        Some(ui.ctx().clone()),
                                    );
                                }
                            }

                            let mut l_hasher = DefaultHasher::new();
                            let effective_skey = win
                                .cached_slices
                                .get(&it.vol_idx)
                                .map(|(k, _)| *k)
                                .unwrap_or(0);
                            effective_skey.hash(&mut l_hasher);
                            (it.cmap as u8).hash(&mut l_hasher);
                            it.show_color.hash(&mut l_hasher);
                            it.show_wiggle.hash(&mut l_hasher);
                            it.reversed_polarity.hash(&mut l_hasher);
                            (it.clip_mode as u8).hash(&mut l_hasher);
                            it.gain.to_bits().hash(&mut l_hasher);
                            it.clip_percentile.to_bits().hash(&mut l_hasher);
                            it.clip_min.to_bits().hash(&mut l_hasher);
                            it.clip_max.to_bits().hash(&mut l_hasher);
                            let lkey = l_hasher.finish();
                            lkey.hash(&mut comp_hasher);
                            layer_keys.push(lkey);
                        }
                        if visible_items.len() >= 2 {
                            win.state_2d.blend_mode.hash(&mut comp_hasher);
                            win.state_2d.blend_alpha.to_bits().hash(&mut comp_hasher);
                            win.state_2d.blend_checker_cells.hash(&mut comp_hasher);
                            win.state_2d.blend_interleave_traces.hash(&mut comp_hasher);
                            win.state_2d.blend_invert.hash(&mut comp_hasher);
                        }
                        let composite_key = comp_hasher.finish();

                        let mut layer_inputs: Vec<LayerRenderInput<'_>> = Vec::with_capacity(visible_items.len());
                        let mut missing_initial = false;
                        for (idx, it) in visible_items.iter().enumerate() {
                            let v = &volumes[it.vol_idx];
                            let slice_opt = win
                                .cached_slices
                                .get(&it.vol_idx)
                                .map(|(_, s)| s)
                                .or_else(|| win.last_valid_slices.get(&it.vol_idx));
                            if let Some(slice_ref) = slice_opt {
                                layer_inputs.push(LayerRenderInput {
                                    name: &v.name,
                                    slice: slice_ref,
                                    cmap: it.cmap,
                                    show_color: it.show_color,
                                    show_wiggle: it.show_wiggle,
                                    reversed_polarity: it.reversed_polarity,
                                    gain: it.gain,
                                    clip_mode: it.clip_mode,
                                    clip_percentile: it.clip_percentile,
                                    clip_min: it.clip_min,
                                    clip_max: it.clip_max,
                                    layer_key: layer_keys[idx],
                                });
                            } else {
                                missing_initial = true;
                            }
                        }

                        if missing_initial || layer_inputs.is_empty() {
                            let p = ui.painter_at(canvas_r);
                            p.rect_filled(canvas_r, 0.0, pal.canvas_bg);
                            p.text(
                                canvas_r.center(),
                                egui::Align2::CENTER_CENTER,
                                tr("Loading slice out-of-core..."),
                                FontId::proportional(13.0),
                                pal.text_muted,
                            );
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
                        } else {
                            let changed = render_seismic_2d(
                                ui,
                                win.id,
                                canvas_r,
                                &layer_inputs,
                                &mut win.state_2d,
                                composite_key,
                            );
                            if any_loading {
                                let p = ui.painter_at(canvas_r);
                                let badge_r = Rect::from_min_size(
                                    Pos2::new(canvas_r.left() + 8.0, canvas_r.top() + 8.0),
                                    Vec2::new(88.0, 20.0),
                                );
                                let badge_col = if any_preview {
                                    Color32::from_rgba_unmultiplied(180, 108, 12, 225)
                                } else {
                                    Color32::from_rgba_unmultiplied(0, 76, 151, 220)
                                };
                                p.rect_filled(badge_r, 4.0, badge_col);
                                p.text(
                                    badge_r.center(),
                                    egui::Align2::CENTER_CENTER,
                                    if any_preview { tr("Refining...") } else { tr("Loading...") },
                                    FontId::proportional(10.5),
                                    Color32::WHITE,
                                );
                                ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
                            }
                            if changed && win.linked {
                                *sync_2d_src = Some((win.state_2d.zoom_x, win.state_2d.zoom_y, win.state_2d.pan));
                            }
                            if let Some(series) = primary_series {
                                let nf = series.frames.len();
                                if nf >= 2 {
                                    let lookahead = if win.scrubber_4d.playing && nf >= 3 { 2 } else { 1 };
                                    for d in 1..=lookahead {
                                        let next_fi = (win.scrubber_4d.frame_idx + d) % nf;
                                        if let Some(nv) = volumes.get(series.frames[next_fi]) {
                                            let pidx = match win.slice_axis {
                                                SliceAxis::Inline => win.inline_idx.min(nv.nx.saturating_sub(1)),
                                                SliceAxis::Crossline => win.xline_idx.min(nv.ny.saturating_sub(1)),
                                                SliceAxis::TimeSlice => win.time_idx.min(nv.nz.saturating_sub(1)),
                                                SliceAxis::ArbitraryCut => 0,
                                            };
                                            let pkey = SliceRequestKey::new(
                                                nv.source.id(),
                                                nv.source.geometry_gen(),
                                                win.slice_axis,
                                                pidx,
                                                win.state_3d.cut_az_deg,
                                                win.state_3d.cut_dip_deg,
                                                win.state_3d.cut_offset,
                                                1,
                                            );
                                            if cache_manager.get_slice(&pkey).is_none() {
                                                scheduler.request_slice_progressive(
                                                    SliceSlotId {
                                                        win_id: win.id,
                                                        vol_id: nv.source.id(),
                                                        plane_tag: 100 + d as u8,
                                                    },
                                                    pkey,
                                                    None,
                                                    nv.source.clone(),
                                                    cache_manager.clone(),
                                                    Some(ui.ctx().clone()),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            if win.state_2d.selected_col.is_some() {
                                trace_windows.push((win.id, vol.name.clone(), layer_inputs[0].slice.clone()));
                            }
                        }
                } else {
                        let mut cube_loading = false;
                        let vol_id = vol.source.id();
                        let geom_gen = vol.source.geometry_gen();
                        win.last_valid_3d_slices
                            .retain(|&(vid, gg, _), _| vid == vol_id && gg == geom_gen);
                        let mut fetch_plane = |enabled: bool,
                                               axis: SliceAxis,
                                               idx: usize,
                                               plane_tag: u8|
                         -> Option<(usize, f32, f32, f32, Arc<Slice2D>)> {
                            if !enabled {
                                return None;
                            }
                            let key = SliceRequestKey::new(
                                vol_id,
                                geom_gen,
                                axis,
                                idx,
                                win.state_3d.cut_az_deg,
                                win.state_3d.cut_dip_deg,
                                win.state_3d.cut_offset,
                                1,
                            );
                            if let Some(s) = cache_manager.get_slice(&key) {
                                let entry = (
                                    idx,
                                    win.state_3d.cut_az_deg,
                                    win.state_3d.cut_dip_deg,
                                    win.state_3d.cut_offset,
                                    s,
                                );
                                win.last_valid_3d_slices
                                    .insert((vol_id, geom_gen, plane_tag), entry.clone());
                                Some(entry)
                            } else {
                                cube_loading = true;
                                let want_prev = vol.source.supports_progressive_preview_for_axis(axis);
                                let prev_stride = if vol.source.dataset_kind() == DatasetKind::Segy { 8 } else { 4 };
                                let slot = SliceSlotId {
                                    win_id: win.id,
                                    vol_id,
                                    plane_tag,
                                };
                                scheduler.request_slice_progressive(
                                    slot,
                                    key,
                                    if want_prev { Some(prev_stride) } else { None },
                                    vol.source.clone(),
                                    cache_manager.clone(),
                                    Some(ui.ctx().clone()),
                                );
                                if want_prev {
                                    let prev_key = SliceRequestKey::new(
                                        vol_id,
                                        geom_gen,
                                        axis,
                                        idx,
                                        win.state_3d.cut_az_deg,
                                        win.state_3d.cut_dip_deg,
                                        win.state_3d.cut_offset,
                                        prev_stride,
                                    );
                                    if let Some(prev_s) = cache_manager.get_slice(&prev_key) {
                                        return Some((
                                            idx,
                                            win.state_3d.cut_az_deg,
                                            win.state_3d.cut_dip_deg,
                                            win.state_3d.cut_offset,
                                            prev_s,
                                        ));
                                    }
                                }
                                win.last_valid_3d_slices
                                    .get(&(vol_id, geom_gen, plane_tag))
                                    .cloned()
                            }
                        };

                        let sl_il = fetch_plane(win.state_3d.show_inline, SliceAxis::Inline, win.inline_idx, 0);
                        let sl_xl = fetch_plane(win.state_3d.show_xline, SliceAxis::Crossline, win.xline_idx, 1);
                        let sl_tm = fetch_plane(win.state_3d.show_time, SliceAxis::TimeSlice, win.time_idx, 2);
                        let sl_cut = fetch_plane(win.state_3d.show_cut, SliceAxis::ArbitraryCut, 0, 3);
                        if cube_loading {
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
                        }
                        if let Some(series) = primary_series {
                            let nf = series.frames.len();
                            if nf >= 2 {
                                let lookahead = if win.scrubber_4d.playing && nf >= 3 { 2 } else { 1 };
                                let planes = [
                                    (win.state_3d.show_inline, SliceAxis::Inline, win.inline_idx, 0u8),
                                    (win.state_3d.show_xline, SliceAxis::Crossline, win.xline_idx, 1u8),
                                    (win.state_3d.show_time, SliceAxis::TimeSlice, win.time_idx, 2u8),
                                    (win.state_3d.show_cut, SliceAxis::ArbitraryCut, 0, 3u8),
                                ];
                                for d in 1..=lookahead {
                                    let next_fi = (win.scrubber_4d.frame_idx + d) % nf;
                                    if let Some(nv) = volumes.get(series.frames[next_fi]) {
                                        for &(enabled, axis, raw_idx, ptag) in &planes {
                                            if !enabled {
                                                continue;
                                            }
                                            let pidx = match axis {
                                                SliceAxis::Inline => raw_idx.min(nv.nx.saturating_sub(1)),
                                                SliceAxis::Crossline => raw_idx.min(nv.ny.saturating_sub(1)),
                                                SliceAxis::TimeSlice => raw_idx.min(nv.nz.saturating_sub(1)),
                                                SliceAxis::ArbitraryCut => 0,
                                            };
                                            let pkey = SliceRequestKey::new(
                                                nv.source.id(),
                                                nv.source.geometry_gen(),
                                                axis,
                                                pidx,
                                                win.state_3d.cut_az_deg,
                                                win.state_3d.cut_dip_deg,
                                                win.state_3d.cut_offset,
                                                1,
                                            );
                                            if cache_manager.get_slice(&pkey).is_none() {
                                                scheduler.request_slice_progressive(
                                                    SliceSlotId {
                                                        win_id: win.id,
                                                        vol_id: nv.source.id(),
                                                        plane_tag: 100 + (d as u8) * 4 + ptag,
                                                    },
                                                    pkey,
                                                    None,
                                                    nv.source.clone(),
                                                    cache_manager.clone(),
                                                    Some(ui.ctx().clone()),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        let cube_slices = Cube3DSlices {
                            inline: sl_il.as_ref().map(|(i, _, _, _, s)| (s.as_ref(), *i)),
                            xline: sl_xl.as_ref().map(|(i, _, _, _, s)| (s.as_ref(), *i)),
                            time: sl_tm.as_ref().map(|(i, _, _, _, s)| (s.as_ref(), *i)),
                            cut: sl_cut
                                .as_ref()
                                .map(|(_, az, dip, off, s)| (s.as_ref(), *az, *dip, *off)),
                            loading: cube_loading,
                        };
                        let changed = render_cube_3d(
                            ui,
                            win.id,
                            canvas_r,
                            vol,
                            &cube_slices,
                            &mut win.state_3d,
                            win.inline_idx,
                            win.xline_idx,
                            win.time_idx,
                            win.slice_axis,
                            w_item.cmap,
                            w_item.reversed_polarity,
                            win.state_2d.true_aspect_ratio,
                            win.state_2d.show_colorbar,
                            &mut win.state_2d.eff_range,
                            w_item.gain,
                            w_item.clip_mode,
                            w_item.clip_percentile,
                            w_item.clip_min,
                            w_item.clip_max,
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
        } else {
            win.cached_slices.clear();
            win.last_valid_slices.clear();
            win.last_valid_3d_slices.clear();
            let p = ui.painter_at(canvas_r);
            p.rect_filled(canvas_r, 0.0, pal.canvas_bg);
            p.text(
                canvas_r.center(),
                egui::Align2::CENTER_CENTER,
                tr("Drag a dataset from Project Objects\nor drop a project folder onto the window"),
                FontId::proportional(13.0),
                pal.text_muted,
            );
        }
    }
}

impl eframe::App for GViewerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_ui(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_current_folder_config();
    }
}

impl GViewerApp {
    fn current_active_remote_kind(&self) -> Option<ProfileKind> {
        if self.watched_sftp_cfg.is_some() {
            return Some(ProfileKind::Sftp);
        }
        if let Some(ref rcfg) = self.watched_remote_cfg {
            return match parse_remote_uri(&rcfg.uri).map(|p| p.scheme) {
                Ok(RemoteScheme::S3) => Some(ProfileKind::S3),
                Ok(RemoteScheme::Gcs) => Some(ProfileKind::Gcs),
                Ok(RemoteScheme::Http | RemoteScheme::Https) => Some(ProfileKind::Http),
                Err(_) => None,
            };
        }
        None
    }

    fn normalize_cloud_uri(kind: ProfileKind, raw: &str) -> String {
        let t = raw.trim();
        if t.is_empty() || t.contains("://") {
            return t.to_string();
        }
        match kind {
            ProfileKind::S3 => format!("s3://{t}"),
            ProfileKind::Gcs => format!("gs://{t}"),
            ProfileKind::Http => format!("https://{t}"),
            ProfileKind::Sftp => t.to_string(),
        }
    }

    fn save_remote_profile_for_kind(&mut self, kind: ProfileKind) -> Result<ConnectionProfile, String> {
        let pname = self.profile_save_name.trim().to_string();
        if pname.is_empty() {
            return Err("Enter a Profile name before saving.".to_string());
        }
        let pid = ProfileStore::make_profile_id(kind, &pname);
        let prof = match kind {
            ProfileKind::S3 => {
                let mut c = self.remote_s3_cfg.clone();
                c.uri = Self::normalize_cloud_uri(ProfileKind::S3, &c.uri);
                self.remote_s3_cfg.uri = c.uri.clone();
                let mut pr = ConnectionProfile::from_cloud_auth(pid.clone(), pname, kind, &c);
                if !c.secret_access_key.trim().is_empty() {
                    if let Err(e) = self.store_secret(&pid, &c.secret_access_key) {
                        pr.has_keychain_secret = false;
                        self.remote_error = Some(format!("Profile saved without Keychain secret ({e})"));
                    }
                } else {
                    self.delete_secret(&pid);
                }
                pr
            }
            ProfileKind::Gcs => {
                let mut c = self.remote_gcs_cfg.clone();
                c.uri = Self::normalize_cloud_uri(ProfileKind::Gcs, &c.uri);
                self.remote_gcs_cfg.uri = c.uri.clone();
                ConnectionProfile::from_cloud_auth(pid, pname, kind, &c)
            }
            ProfileKind::Http => {
                let mut c = self.remote_http_cfg.clone();
                c.uri = Self::normalize_cloud_uri(ProfileKind::Http, &c.uri);
                self.remote_http_cfg.uri = c.uri.clone();
                ConnectionProfile::from_cloud_auth(pid, pname, kind, &c)
            }
            ProfileKind::Sftp => {
                ConnectionProfile::from_sftp_auth(pid, pname, &self.remote_sftp_cfg)
            }
        };
        self.profile_store.upsert(prof.clone());
        self.save_profiles_app()?;
        self.status_msg = format!(
            "Saved profile '{}' ({}){}",
            prof.name,
            prof.kind.label(),
            if prof.has_keychain_secret {
                " — secret stored securely"
            } else {
                ""
            }
        );
        Ok(prof)
    }

    fn submit_remote_open(&mut self, kind: ProfileKind) {
        if kind == ProfileKind::Sftp {
            let scfg = self.remote_sftp_cfg.clone();
            self.start_sftp_folder_open(scfg, true);
            return;
        }
        let mut submit_cfg = match kind {
            ProfileKind::S3 => self.remote_s3_cfg.clone(),
            ProfileKind::Gcs => self.remote_gcs_cfg.clone(),
            ProfileKind::Http => self.remote_http_cfg.clone(),
            ProfileKind::Sftp => unreachable!(),
        };
        let raw_uri = submit_cfg.uri.trim().to_string();
        if raw_uri.is_empty() {
            self.remote_error = Some("Folder URI cannot be empty.".to_string());
            return;
        }
        submit_cfg.uri = Self::normalize_cloud_uri(kind, &raw_uri);
        let lower = submit_cfg.uri.to_ascii_lowercase();
        let scheme_ok = match kind {
            ProfileKind::S3 => lower.starts_with("s3://") || lower.starts_with("s3a://"),
            ProfileKind::Gcs => lower.starts_with("gs://") || lower.starts_with("gcs://"),
            ProfileKind::Http => lower.starts_with("http://") || lower.starts_with("https://"),
            ProfileKind::Sftp => unreachable!(),
        };
        if !scheme_ok {
            let expected = match kind {
                ProfileKind::S3 => "s3://",
                ProfileKind::Gcs => "gs://",
                ProfileKind::Http => "http:// or https://",
                ProfileKind::Sftp => unreachable!(),
            };
            self.remote_error = Some(format!(
                "Invalid URI scheme for this backend (expected {expected})."
            ));
        } else {
            self.start_remote_folder_open(submit_cfg, true);
        }
    }

    fn protocol_badge_color(kind: ProfileKind) -> Color32 {
        match kind {
            ProfileKind::Sftp => Color32::from_rgb(0, 122, 204),
            ProfileKind::S3 => Color32::from_rgb(200, 105, 18),
            ProfileKind::Gcs => Color32::from_rgb(38, 114, 210),
            ProfileKind::Http => Color32::from_rgb(108, 72, 178),
        }
    }

    fn protocol_short_tag(kind: ProfileKind) -> &'static str {
        match kind {
            ProfileKind::Sftp => "SSH",
            ProfileKind::S3 => "S3",
            ProfileKind::Gcs => "GCS",
            ProfileKind::Http => "HTTP",
        }
    }

    fn load_profile_into_editor(&mut self, prof: &ConnectionProfile) {
        self.profile_save_name = prof.name.clone();
        match prof.kind {
            ProfileKind::Sftp => {
                self.remote_sftp_cfg = prof.to_sftp_auth();
                self.refresh_ssh_config_hosts();
            }
            ProfileKind::S3 => {
                let sec = self.load_secret(&prof.id);
                self.remote_s3_cfg = prof.to_cloud_auth(sec);
            }
            ProfileKind::Gcs => {
                self.remote_gcs_cfg = prof.to_cloud_auth(None);
            }
            ProfileKind::Http => {
                self.remote_http_cfg = prof.to_cloud_auth(None);
            }
        }
        self.remote_error = None;
    }

    fn render_remote_command_palette(&mut self, ctx: &egui::Context, pal: ThemePalette) {
        if !self.remote_palette.open {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.close_remote_palette();
            return;
        }

        let mut close_clicked = false;
        let mut next_step: Option<RemotePaletteStep> = None;
        let mut connect_prof: Option<ConnectionProfile> = None;
        let mut browse_prof: Option<ConnectionProfile> = None;
        let mut edit_prof: Option<ConnectionProfile> = None;
        let mut delete_prof_id: Option<String> = None;
        let mut select_ssh_host: Option<(String, bool)> = None;
        let mut browse_request: Option<(ProfileKind, Option<String>)> = None;
        let mut save_action: Option<(ProfileKind, bool, bool)> = None;
        let mut open_action: Option<ProfileKind> = None;
        let mut clear_action: Option<ProfileKind> = None;
        let mut parse_ssh_cmd: Option<String> = None;
        let mut close_remote_clicked = false;
        let mut quick_paste_action: Option<String> = None;
        let mut reload_ssh_hosts = false;

        let step = self.remote_palette.step;
        let active_remote = self.current_active_remote_kind();

        // Subtle modal backdrop scrim so the palette pops crisply without background bleed
        let scrim_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("vscode_remote_scrim"),
        ));
        scrim_painter.rect_filled(ctx.screen_rect(), 0.0, Color32::from_black_alpha(45));

        let pal_w = (ctx.screen_rect().width() - 32.0).clamp(320.0, 640.0);
        egui::Area::new(egui::Id::new("vscode_remote_palette"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 38.0])
            .show(ctx, |ui| {
                egui::Frame::window(&ctx.style())
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.5_f32, Color32::from_rgb(0, 122, 204)))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 8.0),
                        blur: 24.0,
                        spread: 2.0,
                        color: Color32::from_black_alpha(60),
                    })
                    .inner_margin(egui::Margin::same(14.0))
                    .show(ui, |ui| {
                        ui.set_width(pal_w - 28.0);
                // Header bar
                ui.horizontal(|ui| {
                    if step != RemotePaletteStep::Connect && ui.small_button(crate::i18n::tr("< Back")).clicked() {
                        next_step = Some(RemotePaletteStep::Connect);
                    }
                    let title_text = match step {
                        RemotePaletteStep::Connect => tr("Remote Explorer — Connect to Remote"),
                        RemotePaletteStep::Configure(ProfileKind::Sftp) => tr("Configure SSH / SFTP Connection"),
                        RemotePaletteStep::Configure(ProfileKind::S3) => tr("Configure S3 / S3-Compatible Connection"),
                        RemotePaletteStep::Configure(ProfileKind::Gcs) => tr("Configure Google Cloud Storage (GCS)"),
                        RemotePaletteStep::Configure(ProfileKind::Http) => tr("Configure HTTP(S) Storage"),
                        RemotePaletteStep::BrowseFolder(k) => match k {
                            ProfileKind::Sftp => tr("Select Remote Folder (SSH / SFTP)"),
                            ProfileKind::S3 => tr("Select Remote Folder (S3)"),
                            ProfileKind::Gcs => tr("Select Remote Folder (GCS)"),
                            ProfileKind::Http => tr("Select Remote Folder (HTTP)"),
                        },
                    };
                    ui.label(RichText::new(title_text).strong().size(13.0).color(pal.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(crate::i18n::tr("Close")).clicked() {
                            close_clicked = true;
                        }
                    });
                });
                ui.separator();

                match step {
                    RemotePaletteStep::Connect => {
                        let search_resp = ui.add(
                            egui::TextEdit::singleline(&mut self.remote_palette.search)
                                .desired_width(f32::INFINITY)
                                .hint_text(crate::i18n::tr("Search saved connections, SSH hosts, or paste ssh user@host / sftp:// / s3:// / gs:// / https://")),
                        );
                        search_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::TextEdit,
                                ui.is_enabled(),
                                "Palette Search",
                            )
                        });
                        ui.add_space(6.0);

                        let q_raw = self.remote_palette.search.trim().to_string();
                        let q_low = q_raw.to_ascii_lowercase();
                        let is_quick_paste = q_low.starts_with("ssh ")
                            || q_low.starts_with("sftp://")
                            || q_low.starts_with("s3://")
                            || q_low.starts_with("s3a://")
                            || q_low.starts_with("gs://")
                            || q_low.starts_with("gcs://")
                            || q_low.starts_with("http://")
                            || q_low.starts_with("https://");
                        if is_quick_paste {
                            if ui
                                .button(i18n::tr_quick_connect(&q_raw))
                                .clicked()
                            {
                                quick_paste_action = Some(q_raw.clone());
                            }
                            ui.add_space(4.0);
                        }

                        egui::ScrollArea::vertical()
                            .id_salt("vscode_palette_connect_scroll")
                            .max_height(400.0)
                            .show(ui, |ui| {
                                if let Some(active_kind) = active_remote {
                                    ui.label(
                                        RichText::new(crate::i18n::tr("ACTIVE CONNECTION"))
                                            .size(10.5)
                                            .strong()
                                            .color(pal.text_muted),
                                    );
                                    ui.horizontal(|ui| {
                                        let badge = self.remote_indicator_label();
                                        let col = Self::protocol_badge_color(active_kind);
                                        let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                                        paint_icon(
                                            ui.painter(),
                                            ic_r,
                                            egui_phosphor::regular::PLUGS_CONNECTED,
                                            14.0,
                                            col,
                                        );
                                        ui.label(
                                            RichText::new(badge)
                                                .strong()
                                                .size(11.5)
                                                .color(col),
                                        );
                                        if ui.small_button(crate::i18n::tr("Browse Current Folder")).clicked() {
                                            if let Some(ref scfg) = self.watched_sftp_cfg {
                                                self.remote_sftp_cfg = scfg.clone();
                                            } else if let Some(ref rcfg) = self.watched_remote_cfg {
                                                match active_kind {
                                                    ProfileKind::S3 => self.remote_s3_cfg = rcfg.clone(),
                                                    ProfileKind::Gcs => self.remote_gcs_cfg = rcfg.clone(),
                                                    ProfileKind::Http => self.remote_http_cfg = rcfg.clone(),
                                                    ProfileKind::Sftp => {}
                                                }
                                            }
                                            let cur = self.watched_remote_uri.clone();
                                            browse_request = Some((active_kind, cur));
                                        }
                                        if ui.small_button(crate::i18n::tr("Close Remote Connection")).clicked() {
                                            close_remote_clicked = true;
                                        }
                                    });
                                    ui.separator();
                                }

                                let filtered_profiles: Vec<ConnectionProfile> = self
                                    .profile_store
                                    .profiles
                                    .iter()
                                    .filter(|p| {
                                        q_low.is_empty()
                                            || p.name.to_ascii_lowercase().contains(&q_low)
                                            || p.folder_uri().to_ascii_lowercase().contains(&q_low)
                                            || p.kind.label().to_ascii_lowercase().contains(&q_low)
                                    })
                                    .cloned()
                                    .collect();

                                ui.label(
                                    RichText::new(crate::i18n::tr("SAVED CONNECTIONS"))
                                        .size(10.5)
                                        .strong()
                                        .color(pal.text_muted),
                                );
                                if filtered_profiles.is_empty() {
                                    ui.label(
                                        RichText::new(crate::i18n::tr("No matching saved connections."))
                                            .size(11.0)
                                            .color(pal.text_muted),
                                    );
                                } else {
                                    let sel_id = ui.id().with("remote_palette_sel_idx");
                                    let mut sel_idx: usize = ui
                                        .ctx()
                                        .data(|d| d.get_temp(sel_id))
                                        .unwrap_or(0)
                                        .min(filtered_profiles.len() - 1);
                                    if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                                        sel_idx = (sel_idx + 1).min(filtered_profiles.len() - 1);
                                    }
                                    if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                                        sel_idx = sel_idx.saturating_sub(1);
                                    }
                                    ui.ctx().data_mut(|d| d.insert_temp(sel_id, sel_idx));
                                    if ctx.input(|i| i.key_pressed(Key::Enter)) {
                                        connect_prof = Some(filtered_profiles[sel_idx].clone());
                                    }
                                    for (pi, prof) in filtered_profiles.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("[{}]", Self::protocol_short_tag(prof.kind)))
                                                    .monospace()
                                                    .strong()
                                                    .size(10.5)
                                                    .color(Self::protocol_badge_color(prof.kind)),
                                            );
                                            let row_lbl_w = (pal_w - 285.0).max(120.0);
                                            let mut clicked_prof = false;
                                            ui.allocate_ui_with_layout(
                                                Vec2::new(row_lbl_w, 20.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.set_clip_rect(ui.max_rect());
                                                    let full_lbl = format!("{}  —  {}", prof.name, prof.folder_uri());
                                                    let resp = ui.add(
                                                        egui::Button::new(
                                                            RichText::new(&full_lbl).size(11.5),
                                                        )
                                                        .selected(pi == sel_idx)
                                                        .frame(pi == sel_idx)
                                                        .truncate(),
                                                    );
                                                    if resp.on_hover_text(format!("{full_lbl}\n{}", prof.auth_summary())).clicked() {
                                                        clicked_prof = true;
                                                    }
                                                },
                                            );
                                            if clicked_prof {
                                                connect_prof = Some(prof.clone());
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button(crate::i18n::tr("Delete")).clicked() {
                                                    delete_prof_id = Some(prof.id.clone());
                                                }
                                                if ui.small_button(crate::i18n::tr("Edit")).clicked() {
                                                    edit_prof = Some(prof.clone());
                                                }
                                                if prof.kind != ProfileKind::Http && ui.small_button(crate::i18n::tr("Browse")).clicked() {
                                                    browse_prof = Some(prof.clone());
                                                }
                                            });
                                        });
                                    }
                                }
                                ui.separator();

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(crate::i18n::tr("SSH CONFIG HOSTS"))
                                            .size(10.5)
                                            .strong()
                                            .color(pal.text_muted),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button(crate::i18n::tr("Reload")).clicked() {
                                            reload_ssh_hosts = true;
                                        }
                                        if !self.headless_mode && ui.small_button(crate::i18n::tr("Pick...")).clicked() {
                                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                                self.remote_sftp_cfg.ssh_config_path = p.to_string_lossy().to_string();
                                                reload_ssh_hosts = true;
                                            }
                                        }
                                        if ui
                                            .add(
                                                egui::TextEdit::singleline(&mut self.remote_sftp_cfg.ssh_config_path)
                                                    .desired_width(190.0)
                                                    .hint_text("~/.ssh/config"),
                                            )
                                            .changed()
                                        {
                                            reload_ssh_hosts = true;
                                        }
                                    });
                                });
                                let filtered_hosts: Vec<String> = self
                                    .ssh_config_hosts
                                    .iter()
                                    .filter(|h| q_low.is_empty() || h.to_ascii_lowercase().contains(&q_low))
                                    .cloned()
                                    .collect();
                                if filtered_hosts.is_empty() {
                                    ui.label(
                                        RichText::new(crate::i18n::tr("No SSH hosts parsed (set SSH config path above or add manually below)."))
                                            .size(11.0)
                                            .color(pal.text_muted),
                                    );
                                } else {
                                    for host in &filtered_hosts {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("[SSH]")
                                                    .monospace()
                                                    .strong()
                                                    .size(10.5)
                                                    .color(Self::protocol_badge_color(ProfileKind::Sftp)),
                                            );
                                            if ui.selectable_label(false, host).clicked() {
                                                select_ssh_host = Some((host.clone(), true));
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button(crate::i18n::tr("Configure")).clicked() {
                                                    select_ssh_host = Some((host.clone(), false));
                                                }
                                            });
                                        });
                                    }
                                }
                                ui.separator();

                                ui.label(
                                    RichText::new(crate::i18n::tr("ADD NEW CONNECTION"))
                                        .size(10.5)
                                        .strong()
                                        .color(pal.text_muted),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button(crate::i18n::tr("+ Add New SSH / SFTP Host...")).clicked() {
                                        next_step = Some(RemotePaletteStep::Configure(ProfileKind::Sftp));
                                    }
                                    if ui.button(crate::i18n::tr("+ Add New S3 / S3-Compatible...")).clicked() {
                                        next_step = Some(RemotePaletteStep::Configure(ProfileKind::S3));
                                    }
                                    if ui.button(crate::i18n::tr("+ Add New Google Cloud Storage (GCS)...")).clicked() {
                                        next_step = Some(RemotePaletteStep::Configure(ProfileKind::Gcs));
                                    }
                                    if ui.button(crate::i18n::tr("+ Add New HTTP(S) Storage...")).clicked() {
                                        next_step = Some(RemotePaletteStep::Configure(ProfileKind::Http));
                                    }
                                });
                            });
                    }
                    RemotePaletteStep::Configure(kind) => {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tr("Profile Name:"));
                            let r = ui.add(
                                egui::TextEdit::singleline(&mut self.profile_save_name)
                                    .desired_width(220.0)
                                    .hint_text("e.g. HPC Scratch / Yandex S3"),
                            );
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::TextEdit,
                                    ui.is_enabled(),
                                    "Profile Name",
                                )
                            });
                        });
                        ui.add_space(4.0);

                        if kind == ProfileKind::Sftp {
                            ui.horizontal(|ui| {
                                ui.label(crate::i18n::tr("SSH Command:"));
                                let r = ui.add(
                                    egui::TextEdit::singleline(&mut self.remote_palette.ssh_cmd_input)
                                        .desired_width(390.0)
                                        .hint_text("ssh user@host -p 2222 -J bastion -i ~/.ssh/id_ed25519"),
                                );
                                r.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::TextEdit,
                                        ui.is_enabled(),
                                        "SSH Command",
                                    )
                                });
                                if ui.small_button(crate::i18n::tr("Parse")).clicked() {
                                    parse_ssh_cmd = Some(self.remote_palette.ssh_cmd_input.clone());
                                }
                            });
                            ui.add_space(4.0);
                            egui::Grid::new("palette_sftp_grid")
                                .num_columns(2)
                                .spacing([8.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label(crate::i18n::tr("Host:"));
                                    let host_r = ui.add(
                                        egui::TextEdit::singleline(&mut self.remote_sftp_cfg.host)
                                            .desired_width(420.0)
                                            .hint_text(crate::i18n::tr("SSH alias from ~/.ssh/config or hostname")),
                                    );
                                    host_r.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::WidgetType::TextEdit,
                                            ui.is_enabled(),
                                            "SSH Host",
                                        )
                                    });
                                    ui.end_row();

                                    ui.label(crate::i18n::tr("Remote Path:"));
                                    ui.horizontal(|ui| {
                                        let rp_r = ui.add(
                                            egui::TextEdit::singleline(&mut self.remote_sftp_cfg.remote_path)
                                                .desired_width(335.0)
                                                .hint_text("/lustre/seismic/"),
                                        );
                                        rp_r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::TextEdit,
                                                ui.is_enabled(),
                                                "Remote Path",
                                            )
                                        });
                                        if ui.small_button(crate::i18n::tr("Browse Folders...")).clicked() {
                                            browse_request = Some((ProfileKind::Sftp, None));
                                        }
                                    });
                                    ui.end_row();

                                    ui.label(crate::i18n::tr("User:"));
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.remote_sftp_cfg.user)
                                            .desired_width(220.0)
                                            .hint_text(crate::i18n::tr("Optional (defaults to SSH config User)")),
                                    );
                                    ui.end_row();

                                    ui.label(crate::i18n::tr("Port:"));
                                    let mut port_str = self
                                        .remote_sftp_cfg
                                        .port
                                        .map(|p| p.to_string())
                                        .unwrap_or_default();
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(&mut port_str)
                                                .desired_width(100.0)
                                                .hint_text("22"),
                                        )
                                        .changed()
                                    {
                                        let trimmed = port_str.trim();
                                        if trimmed.is_empty() {
                                            self.remote_sftp_cfg.port = None;
                                        } else if let Ok(p) = trimmed.parse::<u16>() {
                                            self.remote_sftp_cfg.port = Some(p);
                                        }
                                    }
                                    ui.end_row();

                                    ui.label(crate::i18n::tr("ProxyJump:"));
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.remote_sftp_cfg.proxy_jump)
                                            .desired_width(335.0)
                                            .hint_text(crate::i18n::tr("Optional bastion host")),
                                    );
                                    ui.end_row();

                                    ui.label(crate::i18n::tr("Identity File:"));
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.remote_sftp_cfg.identity_file)
                                                .desired_width(335.0)
                                                .hint_text(crate::i18n::tr("Optional private key path")),
                                        );
                                        if !self.headless_mode && ui.small_button(crate::i18n::tr("Pick...")).clicked() {
                                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                                self.remote_sftp_cfg.identity_file = p.to_string_lossy().to_string();
                                            }
                                        }
                                    });
                                    ui.end_row();

                                    ui.label(crate::i18n::tr("SSH Config (-F):"));
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::TextEdit::singleline(&mut self.remote_sftp_cfg.ssh_config_path)
                                                    .desired_width(335.0)
                                                    .hint_text(crate::i18n::tr("Optional custom SSH config")),
                                            )
                                            .changed()
                                        {
                                            reload_ssh_hosts = true;
                                        }
                                        if !self.headless_mode && ui.small_button(crate::i18n::tr("Pick...")).clicked() {
                                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                                self.remote_sftp_cfg.ssh_config_path = p.to_string_lossy().to_string();
                                                reload_ssh_hosts = true;
                                            }
                                        }
                                    });
                                    ui.end_row();
                                });
                        } else {
                            let cfg = match kind {
                                ProfileKind::S3 => &mut self.remote_s3_cfg,
                                ProfileKind::Gcs => &mut self.remote_gcs_cfg,
                                ProfileKind::Http => &mut self.remote_http_cfg,
                                ProfileKind::Sftp => unreachable!(),
                            };
                            egui::Grid::new("palette_cloud_grid")
                                .num_columns(2)
                                .spacing([8.0, 6.0])
                                .show(ui, |ui| match kind {
                                    ProfileKind::S3 => {
                                        ui.label(crate::i18n::tr("Folder URI:"));
                                        ui.horizontal(|ui| {
                                            let r = ui.add(
                                                egui::TextEdit::singleline(&mut cfg.uri)
                                                    .desired_width(330.0)
                                                    .hint_text("s3://bucket/folder/"),
                                            );
                                            r.widget_info(|| {
                                                egui::WidgetInfo::labeled(
                                                    egui::WidgetType::TextEdit,
                                                    ui.is_enabled(),
                                                    "Folder URI",
                                                )
                                            });
                                            if ui.small_button(crate::i18n::tr("Browse Folders...")).clicked() {
                                                browse_request = Some((ProfileKind::S3, None));
                                            }
                                        });
                                        ui.end_row();

                                        ui.label(crate::i18n::tr("Endpoint URL:"));
                                        let ep_r = ui.add(
                                            egui::TextEdit::singleline(&mut cfg.endpoint)
                                                .desired_width(420.0)
                                                .hint_text(crate::i18n::tr("Optional (e.g. https://storage.yandexcloud.net or http://127.0.0.1:9000)")),
                                        );
                                        ep_r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::TextEdit,
                                                ui.is_enabled(),
                                                "Endpoint URL",
                                            )
                                        });
                                        ui.end_row();

                                        ui.label(crate::i18n::tr("Region:"));
                                        let reg_r = ui.add(
                                            egui::TextEdit::singleline(&mut cfg.region)
                                                .desired_width(240.0)
                                                .hint_text("e.g. us-east-1 / ru-central1"),
                                        );
                                        reg_r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::TextEdit,
                                                ui.is_enabled(),
                                                "Region",
                                            )
                                        });
                                        ui.end_row();

                                        ui.label(crate::i18n::tr("Access Key ID:"));
                                        let ak_r = ui.add(egui::TextEdit::singleline(&mut cfg.access_key_id).desired_width(300.0));
                                        ak_r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::TextEdit,
                                                ui.is_enabled(),
                                                "Access Key ID",
                                            )
                                        });
                                        if ak_r.changed() && !cfg.access_key_id.trim().is_empty() {
                                            cfg.skip_signature = false;
                                        }
                                        ui.end_row();

                                        ui.label(crate::i18n::tr("Secret Key:"));
                                        let sk_r = ui.add(
                                            egui::TextEdit::singleline(&mut cfg.secret_access_key)
                                                .password(true)
                                                .desired_width(300.0),
                                        );
                                        sk_r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::TextEdit,
                                                ui.is_enabled(),
                                                "Secret Key",
                                            )
                                        });
                                        if sk_r.changed() && !cfg.secret_access_key.trim().is_empty() {
                                            cfg.skip_signature = false;
                                        }
                                        ui.end_row();
                                    }
                                    ProfileKind::Gcs => {
                                        ui.label(crate::i18n::tr("Folder URI:"));
                                        ui.horizontal(|ui| {
                                            let r = ui.add(
                                                egui::TextEdit::singleline(&mut cfg.uri)
                                                    .desired_width(330.0)
                                                    .hint_text("gs://bucket/folder/"),
                                            );
                                            r.widget_info(|| {
                                                egui::WidgetInfo::labeled(
                                                    egui::WidgetType::TextEdit,
                                                    ui.is_enabled(),
                                                    "Folder URI",
                                                )
                                            });
                                            if ui.small_button(crate::i18n::tr("Browse Folders...")).clicked() {
                                                browse_request = Some((ProfileKind::Gcs, None));
                                            }
                                        });
                                        ui.end_row();

                                        ui.label(crate::i18n::tr("Endpoint URL:"));
                                        let ep_r = ui.add(
                                            egui::TextEdit::singleline(&mut cfg.endpoint)
                                                .desired_width(420.0)
                                                .hint_text(crate::i18n::tr("Optional custom/emulator host (e.g. http://127.0.0.1:4443)")),
                                        );
                                        ep_r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::TextEdit,
                                                ui.is_enabled(),
                                                "Endpoint URL",
                                            )
                                        });
                                        ui.end_row();

                                        ui.label(crate::i18n::tr("Service Account JSON:"));
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(&mut cfg.service_account_path)
                                                        .desired_width(320.0)
                                                        .hint_text(crate::i18n::tr("Optional Service Account JSON path")),
                                                )
                                                .changed()
                                                && !cfg.service_account_path.trim().is_empty()
                                            {
                                                cfg.skip_signature = false;
                                            }
                                            if !self.headless_mode && ui.small_button(crate::i18n::tr("Pick...")).clicked() {
                                                if let Some(p) = rfd::FileDialog::new()
                                                    .add_filter("JSON Key", &["json"])
                                                    .pick_file()
                                                {
                                                    cfg.service_account_path = p.to_string_lossy().to_string();
                                                    if !cfg.service_account_path.trim().is_empty() {
                                                        cfg.skip_signature = false;
                                                    }
                                                }
                                            }
                                        });
                                        ui.end_row();
                                    }
                                    ProfileKind::Http => {
                                        ui.label(crate::i18n::tr("Folder URL:"));
                                        ui.add(
                                            egui::TextEdit::singleline(&mut cfg.uri)
                                                .desired_width(420.0)
                                                .hint_text("https://host/path/dataset.mdio/"),
                                        );
                                        ui.end_row();
                                    }
                                    ProfileKind::Sftp => unreachable!(),
                                });

                            ui.horizontal_wrapped(|ui| {
                                if kind != ProfileKind::Http
                                    && ui
                                        .checkbox(&mut cfg.skip_signature, tr("Anonymous (skip signing)"))
                                        .changed()
                                    && cfg.skip_signature
                                {
                                    cfg.access_key_id.clear();
                                    cfg.secret_access_key.clear();
                                    cfg.service_account_path.clear();
                                }
                                ui.checkbox(&mut cfg.allow_http, crate::i18n::tr("Allow HTTP"));
                                if kind == ProfileKind::S3 {
                                    ui.checkbox(&mut cfg.virtual_hosted_style, crate::i18n::tr("Virtual-hosted S3"));
                                }
                            });
                        }

                        ui.separator();
                        let save_id = ui.id().with(("remote_save_prof_chk", kind));
                        let mut save_prof: bool = ui
                            .ctx()
                            .data(|d| d.get_temp(save_id))
                            .unwrap_or(true);
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut save_prof, crate::i18n::tr("Save profile"));
                            ui.ctx().data_mut(|d| d.insert_temp(save_id, save_prof));
                            if ui.button(crate::i18n::tr("Connect / Open Folder")).clicked() {
                                if save_prof {
                                    save_action = Some((kind, true, false));
                                } else {
                                    open_action = Some(kind);
                                }
                            }
                            if kind != ProfileKind::Http && ui.button(crate::i18n::tr("Browse Folders...")).clicked() {
                                if save_prof {
                                    save_action = Some((kind, false, true));
                                } else {
                                    browse_request = Some((kind, None));
                                }
                            }
                            if save_prof && ui.button(crate::i18n::tr("Save Profile")).clicked() {
                                save_action = Some((kind, false, false));
                            }
                            if ui.button(crate::i18n::tr("Clear")).clicked() {
                                clear_action = Some(kind);
                            }
                        });
                    }
                    RemotePaletteStep::BrowseFolder(kind) => {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("[{}]", Self::protocol_short_tag(kind)))
                                    .monospace()
                                    .strong()
                                    .color(Self::protocol_badge_color(kind)),
                            );
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut self.remote_browser_uri)
                                        .desired_width(380.0),
                                )
                                .lost_focus()
                                && ctx.input(|i| i.key_pressed(Key::Enter))
                            {
                                browse_request = Some((kind, Some(self.remote_browser_uri.clone())));
                            }
                            if ui.small_button(crate::i18n::tr("Go")).clicked() {
                                browse_request = Some((kind, Some(self.remote_browser_uri.clone())));
                            }
                            if ui.small_button(crate::i18n::tr("Refresh")).clicked() {
                                browse_request = Some((kind, Some(self.remote_browser_uri.clone())));
                            }
                            let parent_loc = if kind == ProfileKind::Sftp {
                                let t = self.remote_browser_uri.trim_end_matches('/');
                                if t.is_empty() || t == "/" {
                                    None
                                } else {
                                    Some(match t.rfind('/') {
                                        Some(0) | None => "/".to_string(),
                                        Some(pos) => t[..pos].to_string(),
                                    })
                                }
                            } else if let Ok(p) = parse_remote_uri(&self.remote_browser_uri) {
                                let rel = p.object_path.trim_matches('/');
                                if rel.is_empty() {
                                    None
                                } else {
                                    let parent_rel = rel.rfind('/').map(|pos| &rel[..pos]).unwrap_or("");
                                    let sch = match p.scheme {
                                        RemoteScheme::S3 => "s3",
                                        RemoteScheme::Gcs => "gs",
                                        RemoteScheme::Http => "http",
                                        RemoteScheme::Https => "https",
                                    };
                                    if p.scheme == RemoteScheme::Http || p.scheme == RemoteScheme::Https {
                                        Some(if parent_rel.is_empty() {
                                            format!("{}/", p.bucket_or_origin)
                                        } else {
                                            format!("{}/{parent_rel}/", p.bucket_or_origin)
                                        })
                                    } else {
                                        Some(if parent_rel.is_empty() {
                                            format!("{sch}://{}/", p.bucket_or_origin)
                                        } else {
                                            format!("{sch}://{}/{parent_rel}/", p.bucket_or_origin)
                                        })
                                    }
                                }
                            } else {
                                None
                            };
                            if let Some(parent_u) = parent_loc {
                                if ui.small_button(crate::i18n::tr("Up")).clicked() {
                                    browse_request = Some((kind, Some(parent_u)));
                                }
                            }
                        });
                        ui.add_space(4.0);

                        if self.remote_browser_loading {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(crate::i18n::tr("Listing remote directory..."));
                            });
                        } else if let Some(ref berr) = self.remote_browser_error {
                            ui.label(RichText::new(berr).color(Color32::from_rgb(190, 40, 40)).size(11.0));
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("remote_browser_scroll")
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    if self.remote_browser_entries.is_empty() {
                                        ui.label(
                                            RichText::new(crate::i18n::tr("No subdirectories or supported datasets found here."))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        );
                                    } else {
                                        for entry in &self.remote_browser_entries {
                                            ui.horizontal(|ui| {
                                                let tag = match (entry.is_dir, entry.format) {
                                                    (true, Some(RemoteFormatHint::ZarrMdio)) => "[Zarr/MDIO]",
                                                    (true, _) => "[DIR]",
                                                    (false, Some(RemoteFormatHint::Segy)) => "[SEG-Y]",
                                                    (false, _) => "[FILE]",
                                                };
                                                ui.label(RichText::new(tag).monospace().size(10.5).color(pal.text_muted));
                                                if entry.is_dir {
                                                    if ui.selectable_label(false, &entry.name).clicked() {
                                                        browse_request = Some((kind, Some(entry.uri.clone())));
                                                    }
                                                } else {
                                                    ui.label(&entry.name);
                                                }
                                                if let Some(sz) = entry.size_bytes {
                                                    let sz_str = if sz >= 1024 * 1024 * 1024 {
                                                        format!("{:.1} GiB", sz as f64 / (1024.0 * 1024.0 * 1024.0))
                                                    } else if sz >= 1024 * 1024 {
                                                        format!("{:.1} MiB", sz as f64 / (1024.0 * 1024.0))
                                                    } else {
                                                        format!("{:.0} KiB", (sz as f64 / 1024.0).max(1.0))
                                                    };
                                                    ui.label(RichText::new(sz_str).size(10.5).color(pal.text_muted));
                                                }
                                            });
                                        }
                                    }
                                });
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button(crate::i18n::tr("Open Folder")).clicked() {
                                match kind {
                                    ProfileKind::Sftp => {
                                        self.remote_sftp_cfg.remote_path = self.remote_browser_uri.clone();
                                    }
                                    ProfileKind::S3 => {
                                        self.remote_s3_cfg.uri = self.remote_browser_uri.clone();
                                    }
                                    ProfileKind::Gcs => {
                                        self.remote_gcs_cfg.uri = self.remote_browser_uri.clone();
                                    }
                                    ProfileKind::Http => {
                                        self.remote_http_cfg.uri = self.remote_browser_uri.clone();
                                    }
                                }
                                open_action = Some(kind);
                            }
                            if ui.button(crate::i18n::tr("Configure Connection...")).clicked() {
                                next_step = Some(RemotePaletteStep::Configure(kind));
                            }
                        });
                    }
                }

                if let Some(ref err) = self.remote_error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).color(Color32::from_rgb(190, 40, 40)).size(11.0));
                }

                let fg_open_jobs = self
                    .open_jobs
                    .iter()
                    .filter(|(_, replace_proj, _)| *replace_proj)
                    .count();
                if fg_open_jobs > 0 {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(i18n::tr_scanning_opening(fg_open_jobs));
                        if ui.small_button(crate::i18n::tr("Cancel Jobs")).clicked() {
                            for (_, replace_proj, j) in &self.open_jobs {
                                if *replace_proj {
                                    j.cancel.cancel();
                                }
                            }
                            self.open_jobs.retain(|(_, replace_proj, _)| !*replace_proj);
                            self.status_msg = tr("Cancelled remote folder scan.").to_string();
                        }
                    });
                }
                    });
            });

        if reload_ssh_hosts {
            self.refresh_ssh_config_hosts();
        }
        if let Some(cmd) = parse_ssh_cmd {
            let ssh_cfg = self.remote_sftp_cfg.ssh_config_path.clone();
            let mut parsed = parse_ssh_command_line(&cmd);
            if parsed.ssh_config_path.is_empty() {
                parsed.ssh_config_path = ssh_cfg;
            }
            self.remote_sftp_cfg = parsed;
            self.refresh_ssh_config_hosts();
        }
        if let Some(q) = quick_paste_action {
            let q_low = q.to_ascii_lowercase();
            if q_low.starts_with("ssh ") || q_low.starts_with("sftp://") {
                let ssh_cfg = self.remote_sftp_cfg.ssh_config_path.clone();
                let mut parsed = parse_ssh_command_line(&q);
                if parsed.ssh_config_path.is_empty() {
                    parsed.ssh_config_path = ssh_cfg;
                }
                self.remote_sftp_cfg = parsed;
                self.remote_palette.step = RemotePaletteStep::Configure(ProfileKind::Sftp);
            } else if q_low.starts_with("s3://") || q_low.starts_with("s3a://") {
                self.remote_s3_cfg.uri = q;
                self.remote_palette.step = RemotePaletteStep::Configure(ProfileKind::S3);
            } else if q_low.starts_with("gs://") || q_low.starts_with("gcs://") {
                self.remote_gcs_cfg.uri = q;
                self.remote_palette.step = RemotePaletteStep::Configure(ProfileKind::Gcs);
            } else {
                self.remote_http_cfg.uri = q;
                self.remote_palette.step = RemotePaletteStep::Configure(ProfileKind::Http);
            }
            self.remote_palette.search.clear();
        }
        if close_remote_clicked {
            self.close_remote_connection();
        }
        if let Some(id) = delete_prof_id {
            self.delete_secret(&id);
            self.profile_store.remove(&id);
            let _ = self.save_profiles_app();
        }
        if let Some(prof) = edit_prof {
            let k = prof.kind;
            self.load_profile_into_editor(&prof);
            self.remote_palette.step = RemotePaletteStep::Configure(k);
        }
        if let Some(prof) = browse_prof {
            let k = prof.kind;
            self.load_profile_into_editor(&prof);
            self.trigger_remote_browse(k, None);
        }
        if let Some(prof) = connect_prof {
            if prof.kind == ProfileKind::Sftp && prof.sftp_remote_path.trim().is_empty() {
                self.load_profile_into_editor(&prof);
                self.trigger_remote_browse(ProfileKind::Sftp, Some("/".to_string()));
            } else {
                self.connect_saved_profile(&prof);
            }
        }
        if let Some((host, browse_now)) = select_ssh_host {
            self.remote_sftp_cfg.host = host;
            if self.remote_sftp_cfg.remote_path.trim().is_empty() {
                self.remote_sftp_cfg.remote_path = "/".to_string();
            }
            if browse_now {
                let dir = self.remote_sftp_cfg.remote_path.clone();
                self.trigger_remote_browse(ProfileKind::Sftp, Some(dir));
            } else {
                self.remote_palette.step = RemotePaletteStep::Configure(ProfileKind::Sftp);
            }
        }
        if let Some(kind) = clear_action {
            match kind {
                ProfileKind::S3 => self.remote_s3_cfg = CloudAuthConfig::default(),
                ProfileKind::Gcs => self.remote_gcs_cfg = CloudAuthConfig::default(),
                ProfileKind::Http => self.remote_http_cfg = CloudAuthConfig::default(),
                ProfileKind::Sftp => self.remote_sftp_cfg = SftpAuthConfig::default(),
            }
            self.profile_save_name.clear();
            self.remote_palette.ssh_cmd_input.clear();
            self.remote_error = None;
        }
        if let Some((kind, do_open, do_browse)) = save_action {
            match self.save_remote_profile_for_kind(kind) {
                Ok(_) => {
                    if do_browse {
                        self.trigger_remote_browse(kind, None);
                    } else if do_open {
                        self.submit_remote_open(kind);
                    }
                }
                Err(e) => {
                    self.remote_error = Some(e);
                }
            }
        }
        if let Some((kind, target_opt)) = browse_request {
            self.trigger_remote_browse(kind, target_opt);
        }
        if let Some(kind) = open_action {
            self.submit_remote_open(kind);
        }
        if let Some(st) = next_step {
            if matches!(st, RemotePaletteStep::Configure(_)) && self.remote_palette.step == RemotePaletteStep::Connect {
                self.profile_save_name.clear();
            }
            self.remote_palette.step = st;
            self.remote_error = None;
        }
        if close_clicked {
            self.close_remote_palette();
        }
    }

    fn tick_automation(&mut self, ctx: &egui::Context) {
        let Some(mut runner) = self.automation.take() else {
            return;
        };
        let state = AutomationStateView {
            has_pending_jobs: self.has_pending_jobs(),
            volume_names: self.volume_names(),
            remote_connected: self.is_remote_connected(),
            waiting_screenshot: self.screenshot_path.is_some(),
        };
        let actions = runner.tick(&state);
        for act in actions {
            match act {
                AutomationAction::OpenLocalFolder(p) => {
                    self.open_local_folder(PathBuf::from(p));
                }
                AutomationAction::SwitchWorkspace(idx) => {
                    let wi = idx.min(14);
                    self.active_workspace = wi;
                    self.mode = WorkspaceMode::Workspace(wi);
                }
                AutomationAction::SetMode(mode) => {
                    if mode.eq_ignore_ascii_case("headers") {
                        self.mode = WorkspaceMode::Headers;
                    } else {
                        self.mode = WorkspaceMode::Workspace(self.active_workspace);
                    }
                }
                AutomationAction::AddWindow(view) => {
                    let render_3d = view.trim().eq_ignore_ascii_case("3d");
                    self.set_active_render_3d(render_3d);
                    let wid = self.active_win_id;
                    if !self.volumes.is_empty() {
                        if let Some(ws) = self.workspaces.get_mut(self.active_workspace) {
                            if let Some(w) = ws.windows.iter_mut().find(|w| w.id == wid) {
                                if w.items.is_empty() {
                                    w.add_volume(0);
                                }
                            }
                        }
                    }
                }
                AutomationAction::SetSliceAxis(ax) => {
                    let axis = match ax.to_ascii_lowercase().as_str() {
                        "crossline" | "xline" => SliceAxis::Crossline,
                        "time" | "timeslice" => SliceAxis::TimeSlice,
                        "cut" | "arbitrary" => SliceAxis::ArbitraryCut,
                        _ => SliceAxis::Inline,
                    };
                    self.set_slice_axis(axis);
                }
                AutomationAction::SetSliceIndex(idx) => {
                    self.set_slice_index(idx);
                }
                AutomationAction::SetColormap(name) => {
                    let cmap = match name.to_ascii_lowercase().as_str() {
                        "bwr" | "bluewhitered" => Colormap::BlueWhiteRed,
                        "gray" | "grayscale" => Colormap::Grayscale,
                        "classic" | "seismicclassic" => Colormap::SeismicClassic,
                        "turbo" => Colormap::Turbo,
                        "jet" => Colormap::Jet,
                        "viridis" => Colormap::Viridis,
                        "inferno" => Colormap::Inferno,
                        "plasma" => Colormap::Plasma,
                        _ => Colormap::RedWhiteBlue,
                    };
                    self.set_active_colormap(cmap);
                }
                AutomationAction::OpenRemotePalette => {
                    self.open_remote_palette(RemotePaletteStep::Connect);
                }
                AutomationAction::CloseRemotePalette => {
                    self.close_remote_palette();
                }
                AutomationAction::ConnectSftp {
                    host,
                    remote_path,
                    ssh_config_path,
                } => {
                    let scfg = SftpAuthConfig {
                        host,
                        remote_path,
                        ssh_config_path: ssh_config_path.unwrap_or_default(),
                        ..Default::default()
                    };
                    self.remote_sftp_cfg = scfg.clone();
                    self.start_sftp_folder_open(scfg, true);
                }
                AutomationAction::ConnectCloud {
                    uri,
                    endpoint,
                    region,
                    access_key,
                    secret_key,
                    anonymous,
                    allow_http,
                    virtual_hosted,
                } => {
                    let cfg = CloudAuthConfig {
                        uri,
                        endpoint: endpoint.unwrap_or_default(),
                        region: region.unwrap_or_default(),
                        access_key_id: access_key.unwrap_or_default(),
                        secret_access_key: secret_key.unwrap_or_default(),
                        skip_signature: anonymous.unwrap_or(false),
                        allow_http: allow_http.unwrap_or(false),
                        virtual_hosted_style: virtual_hosted.unwrap_or(false),
                        ..Default::default()
                    };
                    self.start_remote_folder_open(cfg, true);
                }
                AutomationAction::CloseRemote => {
                    self.close_remote_connection();
                }
                AutomationAction::Create4dSeries(name) => {
                    let _ = self.create_4d_series_from_all_volumes(&name);
                }
                AutomationAction::Set4dFrame(index) => {
                    for w in self.active_windows_mut() {
                        w.scrubber_4d.frame_idx = index;
                        w.scrubber_4d.playing = false;
                        w.cached_slices.clear();
                        w.state_2d.invalidate_texture();
                    }
                }
                AutomationAction::Set3dCutaway(enabled) => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_3d.cutaway_mode = enabled;
                    }
                }
                AutomationAction::Set3dCamera {
                    yaw_deg,
                    pitch_deg,
                    zoom,
                } => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_3d.yaw_deg = yaw_deg;
                        w.state_3d.pitch_deg = pitch_deg;
                        w.state_3d.zoom = zoom;
                    }
                }
                AutomationAction::Set3dSlices {
                    inline,
                    xline,
                    time,
                } => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.inline_idx = inline;
                        w.xline_idx = xline;
                        w.time_idx = time;
                        w.cached_slices.clear();
                        w.state_2d.invalidate_texture();
                    }
                }
                AutomationAction::SetShowSubpanel(visible) => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.show_subpanel = visible;
                    }
                }
                AutomationAction::SetShowSidebar(visible) => {
                    self.show_sidebar = visible;
                }
                AutomationAction::SetLayoutGrid { rows, cols } => {
                    let mut next_id = self.next_win_id;
                    if let Some(ws) = self.workspaces.get_mut(self.active_workspace) {
                        ws.rows = rows.max(1);
                        ws.cols = cols.max(1);
                        ws.ensure_grid(&mut next_id);
                    }
                    self.next_win_id = next_id;
                }
                AutomationAction::SelectWindow(index) => {
                    if let Some(w) = self.active_windows().get(index) {
                        self.active_win_id = w.id;
                    }
                }
                AutomationAction::SetLinked(linked) => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.linked = linked;
                    }
                }
                AutomationAction::SetBlendMode(mode) => {
                    let wid = self.active_win_id;
                    let bm = crate::project::str_to_blend_mode(&mode);
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_2d.blend_mode = bm;
                        w.state_2d.invalidate_texture();
                    }
                }
                AutomationAction::SetClipManual { min, max } => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        for it in &mut w.items {
                            it.clip_mode = crate::dsp::ClipMode::Manual;
                            it.clip_min = min;
                            it.clip_max = max;
                        }
                        w.state_2d.invalidate_texture();
                    }
                }
                AutomationAction::SetShowWiggle(enabled) => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_2d.show_wiggle = enabled;
                        for it in &mut w.items {
                            it.show_wiggle = enabled;
                        }
                        w.state_2d.invalidate_texture();
                    }
                }
                AutomationAction::SetAgc { enabled, window_ms } => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        for it in &mut w.items {
                            it.agc_enabled = enabled;
                            if let Some(ms) = window_ms {
                                it.agc_win_ms = ms.clamp(20.0, 1000.0);
                            }
                        }
                        w.state_2d.invalidate_texture();
                    }
                }
                AutomationAction::SetWindowTitle { title, comment } => {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.title = if title.trim().is_empty() {
                            None
                        } else {
                            Some(title)
                        };
                        w.comment = comment.filter(|s| !s.trim().is_empty());
                    }
                }
                AutomationAction::SaveScreenshot(path) => {
                    self.screenshot_path = Some(PathBuf::from(path));
                    self.screenshot_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::UserData::default(),
                    ));
                }
                AutomationAction::RequestExit(code) => {
                    self.automation_exit_code.store(code, Ordering::SeqCst);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        if !runner.is_finished() {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
        self.automation = Some(runner);
    }

    pub fn update_ui(&mut self, ctx: &egui::Context) {
        // Poll background indexing jobs & scheduler errors
        let errs = self.scheduler.drain_errors();
        if let Some(last_err) = errs.last() {
            self.status_msg = format!("Out-of-core I/O error: {last_err}");
        }
        let mut finished_index_ids = Vec::new();
        for (&vid, job) in &self.index_jobs {
            if let Some(res) = job.result.lock().unwrap().take() {
                finished_index_ids.push((vid, res));
            }
        }
        for (vid, res) in finished_index_ids {
            self.index_jobs.remove(&vid);
            match res {
                Ok(meta) => {
                    if let Some(vol) = self.volumes.iter_mut().find(|v| v.source.id() == vid) {
                        vol.refresh_metadata();
                    }
                    self.data_gen = self.data_gen.wrapping_add(1);
                    for ws in &mut self.workspaces {
                        for w in &mut ws.windows {
                            w.cached_slices.clear();
                            w.last_valid_slices.clear();
                            w.last_valid_3d_slices.clear();
                            w.state_2d.invalidate_texture();
                        }
                    }
                    self.status_msg = format!("Indexed {} ({}×{} grid)", meta.name, meta.nx, meta.ny);
                }
                Err(e) => {
                    self.status_msg = format!("Indexing stopped: {e}");
                }
            }
            ctx.request_repaint();
        }
        if !self.index_jobs.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        // Poll remote directory browser job
        if let Some(ref job) = self.remote_browser_job {
            let taken = job.lock().unwrap().take();
            if let Some(res) = taken {
                self.remote_browser_loading = false;
                self.remote_browser_job = None;
                match res {
                    Ok(entries) => {
                        self.remote_browser_entries = entries;
                        self.remote_browser_error = None;
                    }
                    Err(e) => {
                        self.remote_browser_error = Some(e);
                    }
                }
                ctx.request_repaint();
            } else if self.remote_browser_loading {
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            }
        }

        // Poll async remote folder open jobs
        let mut completed_opens: Vec<(usize, bool, Result<Vec<SeismicVolume>, String>)> = Vec::new();
        for (i, (_, replace_proj, job)) in self.open_jobs.iter().enumerate() {
            let taken = job.result.lock().unwrap().take();
            if let Some(res) = taken {
                completed_opens.push((i, *replace_proj, res));
            }
        }
        if !completed_opens.is_empty() {
            for (i, replace_proj, res) in completed_opens.into_iter().rev() {
                let (uri, _, _) = self.open_jobs.remove(i);
                match res {
                    Ok(vols) => {
                        let count = vols.len();
                        self.remote_error = None;
                        if replace_proj {
                            self.remote_palette.open = false;
                        }
                        if replace_proj {
                            self.watched_folder = None;
                            self.watched_remote_uri = Some(uri.clone());
                            self.reset_project_and_workspaces();
                            self.nd_filter_vol_idx = None;
                        }
                        for v in vols {
                            self.register_loaded_volume(v, None);
                        }
                        if replace_proj {
                            self.restore_folder_config_by_key(&uri, &uri);
                            self.status_msg = format!("Loaded {count} dataset(s) from {uri}");
                        } else if count > 0 {
                            self.status_msg = format!("Detected {count} new dataset(s) in {uri}");
                        }
                    }
                    Err(e) => {
                        self.status_msg = format!("Remote open failed ({uri}): {e}");
                        self.remote_error = Some(e);
                    }
                }
            }
            ctx.request_repaint();
        }
        if !self.open_jobs.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        // Handle --screenshot / --test-script automated frame capture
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
                    let _ = image::save_buffer_with_format(
                        shot_path,
                        &raw,
                        w,
                        h,
                        image::ColorType::Rgba8,
                        image::ImageFormat::Png,
                    );
                    self.screenshot_path = None;
                    self.screenshot_requested = false;
                    if self.automation.is_none() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        return;
                    }
                    ctx.request_repaint();
                }
            }
        }
        if self.screenshot_path.is_some() && self.automation.is_none() {
            self.frame_count += 1;
            if self.frame_count >= 120 && !self.screenshot_requested {
                self.screenshot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            ctx.request_repaint();
        }

        self.tick_automation(ctx);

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

        let has_live_4d = !self.series_4d.is_empty()
            && self
                .active_windows()
                .iter()
                .any(|w| w.scrubber_4d.live_follow);
        let scan_interval = if has_live_4d { 1.0 } else { 2.0 };
        if self.watched_folder.is_some() {
            if self.last_folder_scan.elapsed().as_secs_f32() >= scan_interval {
                self.refresh_watched_folder();
            }
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(scan_interval));
        } else if (self.watched_remote_cfg.is_some() || self.watched_sftp_cfg.is_some()) && has_live_4d {
            if self.open_jobs.is_empty() && self.last_remote_scan.elapsed().as_secs_f32() >= 5.0 {
                self.last_remote_scan = std::time::Instant::now();
                if let Some(rcfg) = self.watched_remote_cfg.clone() {
                    self.start_remote_folder_open(rcfg, false);
                } else if let Some(scfg) = self.watched_sftp_cfg.clone() {
                    self.start_sftp_folder_open(scfg, false);
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_secs(5));
        }

        let pal = ThemePalette::light();

        if self.last_config_save.elapsed().as_secs_f32() >= 2.5 {
            self.save_current_folder_config();
        }

        #[cfg(target_os = "macos")]
        if let Some(mut mac_menu) = self.mac_menu.take() {
            if !mac_menu.initialized {
                mac_menu.menu.init_for_nsapp();
                mac_menu.initialized = true;
            }
            while let Ok(ev) = muda::MenuEvent::receiver().try_recv() {
                if ev.id == mac_menu.open_folder_id {
                    self.open_folder_dialog();
                } else if ev.id == mac_menu.connect_remote_id {
                    self.open_remote_palette(RemotePaletteStep::Connect);
                } else if ev.id == mac_menu.close_remote_id {
                    self.close_remote_connection();
                } else if ev.id == mac_menu.anim_4d_id {
                    self.anim_builder_editing = None;
                    self.anim_builder_name = format!("Anim_{}", self.series_4d.len() + 1);
                    self.anim_builder_frames.clear();
                    self.anim_builder_search.clear();
                    self.show_anim_builder = true;
                } else if ev.id == mac_menu.diff_id {
                    self.show_diff_window = true;
                } else if ev.id == mac_menu.cache_id {
                    self.show_cache_window = true;
                } else if ev.id == mac_menu.help_id {
                    ctx.open_url(egui::OpenUrl::new_tab(self.docs_url()));
                } else if let Some(&(_, lang)) = mac_menu.lang_ids.iter().find(|(id, _)| *id == ev.id) {
                    self.set_language(lang);
                } else if ev.id == mac_menu.reset_config_id {
                    self.confirm_reset_config = true;
                } else if ev.id == mac_menu.cmap_rwb_id {
                    self.set_active_colormap(Colormap::RedWhiteBlue);
                } else if ev.id == mac_menu.cmap_bwr_id {
                    self.set_active_colormap(Colormap::BlueWhiteRed);
                } else if ev.id == mac_menu.cmap_gray_id {
                    self.set_active_colormap(Colormap::Grayscale);
                } else if ev.id == mac_menu.cmap_classic_id {
                    self.set_active_colormap(Colormap::SeismicClassic);
                } else if ev.id == mac_menu.cmap_turbo_id {
                    self.set_active_colormap(Colormap::Turbo);
                } else if ev.id == mac_menu.cmap_jet_id {
                    self.set_active_colormap(Colormap::Jet);
                } else if ev.id == mac_menu.cmap_viridis_id {
                    self.set_active_colormap(Colormap::Viridis);
                } else if ev.id == mac_menu.cmap_inferno_id {
                    self.set_active_colormap(Colormap::Inferno);
                } else if ev.id == mac_menu.cmap_plasma_id {
                    self.set_active_colormap(Colormap::Plasma);
                } else if ev.id == mac_menu.op_hdr_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_2d.show_header_plot = !w.state_2d.show_header_plot;
                    }
                } else if ev.id == mac_menu.op_wiggle_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                            item.show_wiggle = !item.show_wiggle;
                            w.state_2d.invalidate_texture();
                        }
                    }
                } else if ev.id == mac_menu.op_color_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                            item.show_color = !item.show_color;
                            w.state_2d.invalidate_texture();
                        }
                    }
                } else if ev.id == mac_menu.op_timelines_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_2d.show_timelines = !w.state_2d.show_timelines;
                    }
                } else if ev.id == mac_menu.op_polarity_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                            item.reversed_polarity = !item.reversed_polarity;
                            w.state_2d.invalidate_texture();
                        }
                    }
                } else if ev.id == mac_menu.op_cube_box_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_3d.show_box = !w.state_3d.show_box;
                    }
                } else if ev.id == mac_menu.op_cutaway_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_3d.cutaway_mode = !w.state_3d.cutaway_mode;
                    }
                } else if ev.id == mac_menu.op_cut_plane_id {
                    let wid = self.active_win_id;
                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                        w.state_3d.show_cut = !w.state_3d.show_cut;
                    }
                }
            }
            if mac_menu.language != self.language {
                let mut rebuilt = MacMenuBar::new(self.language);
                rebuilt.menu.init_for_nsapp();
                rebuilt.initialized = true;
                mac_menu = rebuilt;
                ctx.request_repaint();
            }
            self.mac_menu = Some(mac_menu);
        }

        if cfg!(not(target_os = "macos")) || self.headless_mode {
            egui::TopBottomPanel::top("top_menu_bar")
                .exact_height(24.0)
                .show(ctx, |ui| {
                    egui::menu::bar(ui, |ui| {
                        ui.menu_button(crate::i18n::tr("File"), |ui| {
                            if ui.button(crate::i18n::tr("Open Local Folder... (Ctrl+O)")).clicked() {
                                if !self.headless_mode {
                                    self.open_folder_dialog();
                                }
                                ui.close_menu();
                            }
                            if ui.button(crate::i18n::tr("Connect to Remote... (Ctrl+Shift+O)")).clicked() {
                                self.open_remote_palette(RemotePaletteStep::Connect);
                                ui.close_menu();
                            }
                            if self.is_remote_connected()
                                && ui.button(crate::i18n::tr("Close Remote Connection")).clicked()
                            {
                                self.close_remote_connection();
                                ui.close_menu();
                            }
                        });
                        ui.menu_button(crate::i18n::tr("View"), |ui| {
                            ui.menu_button(crate::i18n::tr("Operations"), |ui| {
                                for (lbl, cm) in [
                                    ("Colormap: Red-White-Blue", Colormap::RedWhiteBlue),
                                    ("Colormap: Blue-White-Red", Colormap::BlueWhiteRed),
                                    ("Colormap: Grayscale", Colormap::Grayscale),
                                    ("Colormap: Seismic Classic", Colormap::SeismicClassic),
                                    ("Colormap: Turbo", Colormap::Turbo),
                                    ("Colormap: Jet", Colormap::Jet),
                                    ("Colormap: Viridis", Colormap::Viridis),
                                    ("Colormap: Inferno", Colormap::Inferno),
                                    ("Colormap: Plasma", Colormap::Plasma),
                                ] {
                                    if ui.button(tr(lbl)).clicked() {
                                        self.set_active_colormap(cm);
                                        ui.close_menu();
                                    }
                                }
                                ui.separator();
                                if ui.button(crate::i18n::tr("Toggle Header Plot")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        w.state_2d.show_header_plot = !w.state_2d.show_header_plot;
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(crate::i18n::tr("Toggle Wiggle (W)")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                                            item.show_wiggle = !item.show_wiggle;
                                            w.state_2d.invalidate_texture();
                                        }
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(crate::i18n::tr("Toggle Color")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                                            item.show_color = !item.show_color;
                                            w.state_2d.invalidate_texture();
                                        }
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(crate::i18n::tr("Toggle Z-Lines")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        w.state_2d.show_timelines = !w.state_2d.show_timelines;
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(crate::i18n::tr("Toggle Reversed Polarity")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        if let Some(item) = w.items.iter_mut().find(|it| it.visible) {
                                            item.reversed_polarity = !item.reversed_polarity;
                                            w.state_2d.invalidate_texture();
                                        }
                                    }
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button(crate::i18n::tr("Toggle 3D Cube Box")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        w.state_3d.show_box = !w.state_3d.show_box;
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(crate::i18n::tr("Toggle 3D Cutaway")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        w.state_3d.cutaway_mode = !w.state_3d.cutaway_mode;
                                    }
                                    ui.close_menu();
                                }
                                if ui.button(crate::i18n::tr("Toggle 3D Cut Plane")).clicked() {
                                    let wid = self.active_win_id;
                                    if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                        w.state_3d.show_cut = !w.state_3d.show_cut;
                                    }
                                    ui.close_menu();
                                }
                            });
                            ui.separator();
                            ui.menu_button(tr("Language"), |ui| {
                                for lang in Language::ALL {
                                    let selected = self.language == lang;
                                    if ui.selectable_label(selected, lang.native_name()).clicked() {
                                        self.set_language(lang);
                                        ui.close_menu();
                                    }
                                }
                            });
                            ui.separator();
                            if ui.button(tr("Toggle Project Objects")).clicked() {
                                self.show_sidebar = !self.show_sidebar;
                                ui.close_menu();
                            }
                            if ui.button(tr("Reset Saved Layout...")).clicked() {
                                self.confirm_reset_config = true;
                                ui.close_menu();
                            }
                        });
                        ui.menu_button(tr("Tools"), |ui| {
                            if ui.button(tr("4D Animation...")).clicked() {
                                self.anim_builder_editing = None;
                                self.anim_builder_name = format!("Anim_{}", self.series_4d.len() + 1);
                                self.anim_builder_frames.clear();
                                self.anim_builder_search.clear();
                                self.show_anim_builder = true;
                                ui.close_menu();
                            }
                            if ui.button(tr("Difference / Norm...")).clicked() {
                                self.show_diff_window = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(tr("Cache & Storage...")).clicked() {
                                self.show_cache_window = true;
                                ui.close_menu();
                            }
                        });
                        ui.menu_button(tr("Help"), |ui| {
                            if ui.button(tr("Documentation")).clicked() {
                                ctx.open_url(egui::OpenUrl::new_tab(self.docs_url()));
                                ui.close_menu();
                            }
                            if ui.button(tr("About Simple Seismic Viewer")).clicked() {
                                self.show_about = true;
                                ui.close_menu();
                            }
                        });
                    });
                });
        }

        // Left Icon Rail: 10 colored-dot Workspaces (1..10), Headers table icon, Gear toggle
        egui::SidePanel::left("icon_rail")
            .exact_width(56.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(pal.rail_bg)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(egui::Margin::symmetric(4.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let ws_scroll_h = (ui.available_height() - 84.0).max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("ws_rail_scroll")
                        .max_height(ws_scroll_h)
                        .show(ui, |ui| {
                            for wi in 0..15 {
                                let active = self.mode == WorkspaceMode::Workspace(wi);
                                let (r, resp) = ui.allocate_exact_size(Vec2::new(46.0, 24.0), egui::Sense::click());
                                let fill = if active {
                                    pal.active_bg
                                } else if resp.hovered() {
                                    pal.btn_bg
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let tc = if active { pal.active_fg } else { pal.text_primary };
                                ui.painter().rect_filled(r, 4.0, fill);
                                ui.painter().circle_filled(
                                    Pos2::new(r.left() + 9.0, r.center().y),
                                    3.2,
                                    WORKSPACE_DOT_COLORS[wi],
                                );
                                let tab_text = self
                                    .workspaces
                                    .get(wi)
                                    .and_then(|w| w.name.as_deref())
                                    .filter(|s| !s.trim().is_empty())
                                    .map(|s| s.to_string())
                                    .unwrap_or_else(|| format!("{}", wi + 1));
                                ui.painter().text(
                                    Pos2::new(r.left() + 17.0, r.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &tab_text,
                                    FontId::proportional(11.0),
                                    tc,
                                );
                                let ws_lbl = self
                                    .workspaces
                                    .get(wi)
                                    .and_then(|w| w.name.as_deref())
                                    .filter(|s| !s.trim().is_empty())
                                    .map(|s| s.to_string())
                                    .unwrap_or_else(|| i18n::tr_workspace(wi + 1));
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        ui.is_enabled(),
                                        ws_lbl.clone(),
                                    )
                                });
                                if resp.on_hover_text(ws_lbl).clicked() {
                                    self.active_workspace = wi;
                                    self.mode = WorkspaceMode::Workspace(wi);
                                    if let Some(first) = self.active_windows().first() {
                                        self.active_win_id = first.id;
                                    }
                                }
                                ui.add_space(2.0);
                            }
                        });

                    ui.separator();

                    // Headers icon button (table/binary icon)
                    let hdr_active = self.mode == WorkspaceMode::Headers;
                    let (hdr_r, hdr_resp) = ui.allocate_exact_size(Vec2::new(46.0, 30.0), egui::Sense::click());
                    let hdr_fill = if hdr_active {
                        pal.active_bg
                    } else if hdr_resp.hovered() {
                        pal.btn_bg
                    } else {
                        Color32::TRANSPARENT
                    };
                    let hdr_fg = if hdr_active { pal.active_fg } else { pal.text_primary };
                    ui.painter().rect_filled(hdr_r, 4.0, hdr_fill);
                    paint_icon(
                        ui.painter(),
                        hdr_r,
                        egui_phosphor::regular::TABLE,
                        18.0,
                        hdr_fg,
                    );
                    let hdr_hover = tr(match self
                        .selected_proj_vol
                        .and_then(|vi| self.volumes.get(vi))
                        .or_else(|| self.volumes.first())
                        .map(|v| v.source.dataset_kind())
                    {
                        Some(DatasetKind::Segy) | None => {
                            "SEG-Y EBCDIC, Binary & Trace Headers (Cmd+4)"
                        }
                        Some(DatasetKind::Mdio) => {
                            "MDIO Structure, Attributes, Codecs & Coordinates (Cmd+4)"
                        }
                        Some(DatasetKind::Zarr) => {
                            "Zarr Schema, Structure, Codecs & Coordinates (Cmd+4)"
                        }
                        Some(DatasetKind::Derived) => {
                            "Derived Volume Structure & Trace Values (Cmd+4)"
                        }
                    });
                    hdr_resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            ui.is_enabled(),
                            "Headers",
                        )
                    });
                    if hdr_resp.on_hover_text(hdr_hover).clicked() {
                        self.mode = WorkspaceMode::Headers;
                    }

                    ui.add_space(4.0);
                    let (sb_r, sb_resp) = ui.allocate_exact_size(Vec2::new(46.0, 30.0), egui::Sense::click());
                    let sb_fill = if self.show_sidebar {
                        pal.active_bg
                    } else if sb_resp.hovered() {
                        pal.btn_bg
                    } else {
                        Color32::TRANSPARENT
                    };
                    let sb_fg = if self.show_sidebar { pal.active_fg } else { pal.text_primary };
                    ui.painter().rect_filled(sb_r, 4.0, sb_fill);
                    paint_icon(
                        ui.painter(),
                        sb_r,
                        egui_phosphor::regular::SIDEBAR_SIMPLE,
                        18.0,
                        sb_fg,
                    );
                    sb_resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            ui.is_enabled(),
                            "Toggle Sidebar",
                        )
                    });
                    if sb_resp
                        .on_hover_text(crate::i18n::tr("Toggle Project Objects (Cmd+\\ / Shift+F11)"))
                        .clicked()
                    {
                        self.show_sidebar = !self.show_sidebar;
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        let (gear_r, gear_resp) =
                            ui.allocate_exact_size(Vec2::new(46.0, 30.0), egui::Sense::click());
                        let gear_fill = if self.show_cache_window {
                            pal.active_bg
                        } else if gear_resp.hovered() {
                            pal.btn_bg
                        } else {
                            Color32::TRANSPARENT
                        };
                        let gear_fg = if self.show_cache_window {
                            pal.active_fg
                        } else {
                            pal.text_primary
                        };
                        ui.painter().rect_filled(gear_r, 4.0, gear_fill);
                        paint_icon(
                            ui.painter(),
                            gear_r,
                            egui_phosphor::regular::GEAR,
                            18.0,
                            gear_fg,
                        );
                        gear_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                ui.is_enabled(),
                                "Settings",
                            )
                        });
                        if gear_resp
                            .on_hover_text(crate::i18n::tr("Cache & Storage / Settings"))
                            .clicked()
                        {
                            self.show_cache_window = !self.show_cache_window;
                        }
                    });
                });
            });

        // Collapsible & Resizable Left Project Tree with horizontal + vertical scroll
        if self.show_sidebar {
            egui::SidePanel::left("objects_panel")
                .default_width(self.sidebar_width)
                .width_range(100.0..=10_000.0)
                .resizable(true)
                .frame(
                    egui::Frame::none()
                        .fill(pal.sidebar_bg)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .inner_margin(egui::Margin::same(8.0)),
                )
                .show(ctx, |ui| {
                    self.sidebar_width = (ui.available_width() + 16.0).max(100.0);
                    egui::Frame::none()
                        .fill(pal.canvas_bg)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(4.0)
                        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                        .show(ui, |ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.search_query).frame(false).hint_text(crate::i18n::tr("Search...")));
                        });
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                        ui.painter().rect_filled(badge_rect, 2.5, Color32::from_rgb(242, 169, 44));
                        ui.label(RichText::new(crate::i18n::tr("Project Objects")).strong().size(12.0).color(pal.text_primary));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.watched_folder.is_some()
                                || self.watched_remote_cfg.is_some()
                                || self.watched_sftp_cfg.is_some()
                            {
                                if icon_btn(
                                    ui,
                                    Vec2::splat(20.0),
                                    egui_phosphor::regular::ARROWS_CLOCKWISE,
                                    13.0,
                                    Color32::TRANSPARENT,
                                    pal.btn_bg,
                                    pal.text_primary,
                                    tr("Re-scan opened local or remote folder for new datasets"),
                                )
                                .clicked()
                                {
                                    if self.watched_folder.is_some() {
                                        self.refresh_watched_folder();
                                    }
                                    if let Some(rcfg) = self.watched_remote_cfg.clone() {
                                        self.start_remote_folder_open(rcfg, false);
                                    }
                                    if let Some(scfg) = self.watched_sftp_cfg.clone() {
                                        self.start_sftp_folder_open(scfg, false);
                                    }
                                }
                            }
                        });
                    });
                    ui.separator();

                    egui::ScrollArea::both().id_salt("proj_objs_scroll").show(ui, |ui| {
                    if self.volumes.is_empty() {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(egui_phosphor::regular::FOLDER_OPEN)
                                    .size(28.0)
                                    .color(pal.text_muted),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(crate::i18n::tr("No folder opened"))
                                    .strong()
                                    .size(12.0)
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                RichText::new(crate::i18n::tr("Open a local or remote folder, or drop a folder onto the window."))
                                    .size(10.5)
                                    .color(pal.text_muted),
                            );
                            ui.add_space(8.0);
                            if ui
                                .button(format!(
                                    "{} {}",
                                    egui_phosphor::regular::FOLDER_OPEN,
                                    tr("Open Local Folder...")
                                ))
                                .clicked()
                                && !self.headless_mode
                            {
                                self.open_folder_dialog();
                            }
                            if ui
                                .button(format!(
                                    "{} {}",
                                    egui_phosphor::regular::PLUGS_CONNECTED,
                                    tr("Connect to Remote...")
                                ))
                                .clicked()
                            {
                                self.open_remote_palette(RemotePaletteStep::Connect);
                            }
                        });
                    } else {
                        let draw_section_divider = |ui: &mut egui::Ui, label: &str| {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                let line_y = ui.available_rect_before_wrap().center().y;
                                let p0 = ui.cursor().min;
                                ui.painter().line_segment(
                                    [Pos2::new(p0.x, line_y), Pos2::new(p0.x + 12.0, line_y)],
                                    Stroke::new(1.0_f32, pal.border),
                                );
                                ui.add_space(16.0);
                                ui.label(RichText::new(label).size(10.0).strong().color(pal.text_muted));
                                let rem = ui.available_rect_before_wrap();
                                if rem.width() > 6.0 {
                                    ui.painter().line_segment(
                                        [Pos2::new(rem.left(), rem.center().y), Pos2::new(rem.right(), rem.center().y)],
                                        Stroke::new(1.0_f32, pal.border),
                                    );
                                }
                            });
                            ui.add_space(2.0);
                        };

                        if !self.series_4d.is_empty() {
                            draw_section_divider(ui, &i18n::tr_4d_animations_header(self.series_4d.len()));
                            let series_snapshot = self.series_4d.clone();
                            let mut add_series_to_active: Option<Series4D> = None;
                            let mut edit_series_req: Option<Series4D> = None;
                            for s in &series_snapshot {
                                let q = self.search_query.to_lowercase();
                                if !q.is_empty() && !s.name.to_lowercase().contains(&q) {
                                    continue;
                                }
                                let row_frame = egui::Frame::none()
                                    .fill(Color32::from_rgb(241, 236, 250))
                                    .rounding(3.0)
                                    .inner_margin(egui::Margin::symmetric(4.0, 2.0));
                                row_frame.show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        if icon_btn(
                                            ui,
                                            Vec2::splat(18.0),
                                            egui_phosphor::regular::PLUS,
                                            11.0,
                                            pal.btn_bg,
                                            pal.active_bg,
                                            pal.text_primary,
                                            tr("Open 4D animation in active window"),
                                        )
                                        .clicked()
                                        {
                                            add_series_to_active = Some(s.clone());
                                        }

                                        ui.label(
                                            RichText::new("4D")
                                                .strong()
                                                .size(10.0)
                                                .color(Color32::from_rgb(130, 60, 200)),
                                        );
                                        let lbl = format!("{} ({} frames)", s.name, s.frames.len());
                                        let drag_resp = ui.add(
                                            egui::Label::new(RichText::new(lbl).size(11.0).strong().color(pal.text_primary))
                                                .sense(egui::Sense::click_and_drag()),
                                        );
                                        if drag_resp.clicked() {
                                            if let Some(&vi) = s.frames.first() {
                                                self.selected_proj_vol = Some(vi);
                                            }
                                        }
                                        if drag_resp.drag_started() || drag_resp.dragged() {
                                            ctx.memory_mut(|m| m.data.insert_temp(egui::Id::new("drag_series_name"), s.name.clone()));
                                        }
                                        if drag_resp.hovered() {
                                            ctx.set_cursor_icon(egui::CursorIcon::Grab);
                                        }
                                        drag_resp.on_hover_text(crate::i18n::tr("Drag 4D animation onto any viewport window"));

                                        if icon_btn(
                                            ui,
                                            Vec2::splat(18.0),
                                            egui_phosphor::regular::GEAR,
                                            11.0,
                                            pal.btn_bg,
                                            pal.active_bg,
                                            pal.text_primary,
                                            tr("Edit 4D animation"),
                                        )
                                        .clicked()
                                        {
                                            edit_series_req = Some(s.clone());
                                        }
                                    });
                                });
                                ui.indent(("series_frames_list", &s.name), |ui| {
                                    egui::CollapsingHeader::new(
                                        RichText::new(i18n::tr_n_frames(s.frames.len())).size(10.0).color(pal.text_muted),
                                    )
                                    .id_salt(("series_collapse", &s.name))
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        let idx_digits = s.frames.len().to_string().len().max(2);
                                        let idx_w = 10.0 + (idx_digits as f32) * 7.0;
                                        for (fi, &vidx) in s.frames.iter().enumerate() {
                                            if let Some(v) = self.volumes.get(vidx) {
                                                ui.horizontal(|ui| {
                                                    let (num_r, _) = ui.allocate_exact_size(Vec2::new(idx_w, 16.0), egui::Sense::hover());
                                                    ui.painter().text(
                                                        num_r.left_center(),
                                                        egui::Align2::LEFT_CENTER,
                                                        format!("#{}", fi + 1),
                                                        FontId::monospace(10.0),
                                                        pal.text_muted,
                                                    );
                                                    if ui.selectable_label(self.selected_proj_vol == Some(vidx), RichText::new(&v.name).size(10.5)).clicked() {
                                                        self.selected_proj_vol = Some(vidx);
                                                        self.headers_selected_trace = None;
                                                    }
                                                });
                                            }
                                        }
                                    });
                                });
                            }
                            if let Some(es) = edit_series_req {
                                self.anim_builder_name = es.name.clone();
                                self.anim_builder_frames = es.frame_names.clone();
                                self.anim_builder_editing = Some(es.name);
                                self.anim_builder_search.clear();
                                self.show_anim_builder = true;
                            }
                            if let Some(s) = add_series_to_active {
                                let v0 = s.frames.first().and_then(|&vi| self.volumes.get(vi)).map(|v| (v.nx, v.ny, v.nz));
                                let wid = self.active_win_id;
                                let vols_ref = &self.volumes;
                                if let Some(ws) = self.workspaces.get_mut(self.active_workspace) {
                                    if let Some(w) = ws.windows.iter_mut().find(|w| w.id == wid) {
                                        w.add_series(&s, vols_ref);
                                        if let Some((nx, ny, nz)) = v0 {
                                            w.inline_idx = nx / 2;
                                            w.xline_idx = ny / 2;
                                            w.time_idx = nz / 2;
                                        }
                                    }
                                }
                            }
                        }

                        let q_lower = self.search_query.to_lowercase();
                        for kind in DatasetKind::ALL {
                            let group_indices: Vec<usize> = (0..self.volumes.len())
                                .filter(|&idx| {
                                    let vol = &self.volumes[idx];
                                    vol.source.dataset_kind() == kind
                                        && (q_lower.is_empty()
                                            || vol.name.to_lowercase().contains(&q_lower))
                                })
                                .collect();
                            if group_indices.is_empty() {
                                continue;
                            }
                            draw_section_divider(ui, &format!("{} ({})", kind.label(), group_indices.len()));
                            for idx in group_indices {
                                let (accent, is_3d, name_str, is_link, link_target) = {
                                    let vol = &self.volumes[idx];
                                    let is_lnk = vol
                                        .file_path
                                        .as_deref()
                                        .map(is_symlink_path)
                                        .unwrap_or(false);
                                    let target = if is_lnk {
                                        vol.file_path
                                            .as_deref()
                                            .and_then(|p| std::fs::canonicalize(p).ok())
                                            .map(|c| c.display().to_string())
                                    } else {
                                        None
                                    };
                                    (vol.accent_color, vol.is_3d, vol.name.clone(), is_lnk, target)
                                };
                                let is_selected = self.selected_proj_vol == Some(idx);
                                let row_frame = if is_selected {
                                    egui::Frame::none().fill(pal.active_bg).rounding(3.0).inner_margin(egui::Margin::symmetric(4.0, 2.0))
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
                                                    .color(if is_selected { pal.active_fg } else { pal.text_primary }),
                                            )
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
                                        drag_resp.on_hover_text(crate::i18n::tr("Click to inspect Headers/Structure, or drag onto any window"));

                                        if is_link {
                                            let sym_lbl = ui.label(
                                                RichText::new(egui_phosphor::regular::ARROW_SQUARE_OUT)
                                                    .size(11.5)
                                                    .color(Color32::from_rgb(45, 115, 190)),
                                            );
                                            if let Some(ref tgt) = link_target {
                                                sym_lbl.on_hover_text(format!("Symlink -> {tgt}"));
                                            }
                                        }
                                        if let Some((s, endian, _)) = self.volumes[idx].source.segy_read_settings() {
                                            let custom_map = !s.mapping.is_standard();
                                            let is_le = endian == Endian::Little;
                                            if custom_map || is_le {
                                                let mut badge_parts = Vec::new();
                                                let mut tip_parts = Vec::new();
                                                if custom_map {
                                                    badge_parts.push(format!(
                                                        "{}/{}",
                                                        s.mapping.inline.byte_1based,
                                                        s.mapping.crossline.byte_1based
                                                    ));
                                                    tip_parts.push(format!(
                                                        "Custom header bytes {}/{}",
                                                        s.mapping.inline.byte_1based,
                                                        s.mapping.crossline.byte_1based
                                                    ));
                                                }
                                                if is_le {
                                                    badge_parts.push("LE".to_string());
                                                    tip_parts.push("Little-endian".to_string());
                                                }
                                                ui.label(
                                                    RichText::new(badge_parts.join("·"))
                                                        .size(9.5)
                                                        .color(Color32::from_rgb(0, 82, 164)),
                                                )
                                                .on_hover_text(tip_parts.join(" · "));
                                            } else if self.volumes[idx].geometry_status()
                                                == GeometryStatus::IrregularUnindexed
                                            {
                                                ui.label(
                                                    RichText::new(egui_phosphor::regular::WARNING)
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(190, 110, 0)),
                                                )
                                                .on_hover_text(
                                                    crate::i18n::tr("Geometry not recognized — open Headers / Structure to check header bytes"),
                                                );
                                            }
                                        }
                                    });
                                });
                            }
                        }
                    }
                    });
                });
        }

        // Floating Tools -> Difference / Norm window
        if self.show_diff_window {
            let mut open = self.show_diff_window;
            egui::Window::new(crate::i18n::tr("Tools — Difference / Per-Trace Norm"))
                .fade_out(false)
                .open(&mut open)
                .resizable(true)
                .show(ctx, |ui| {
                    if self.volumes.len() < 2 {
                        ui.label(crate::i18n::tr("Load at least 2 datasets to compute a difference or norm."));
                    } else {
                        let idx_a = self.diff_a.min(self.volumes.len() - 1);
                        let idx_b = self.diff_b.min(self.volumes.len() - 1);
                        egui::Grid::new("diff_norm_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                            ui.label(crate::i18n::tr("Mode:"));
                            egui::ComboBox::from_id_salt("diff_metric_win_combo")
                                .selected_text(self.diff_metric.label())
                                .width(180.0)
                                .show_ui(ui, |ui| {
                                    for m in DiffMetric::ALL {
                                        ui.selectable_value(&mut self.diff_metric, m, m.label());
                                    }
                                });
                            ui.end_row();

                            ui.label(crate::i18n::tr("Object A:"));
                            egui::ComboBox::from_id_salt("diff_a_win_combo")
                                .selected_text(&self.volumes[idx_a].name)
                                .width(180.0)
                                .show_ui(ui, |ui| {
                                    for (i, v) in self.volumes.iter().enumerate() {
                                        ui.selectable_value(&mut self.diff_a, i, &v.name);
                                    }
                                });
                            ui.end_row();

                            ui.label(crate::i18n::tr("Object B:"));
                            egui::ComboBox::from_id_salt("diff_b_win_combo")
                                .selected_text(&self.volumes[idx_b].name)
                                .width(180.0)
                                .show_ui(ui, |ui| {
                                    for (i, v) in self.volumes.iter().enumerate() {
                                        ui.selectable_value(&mut self.diff_b, i, &v.name);
                                    }
                                });
                            ui.end_row();

                            ui.label(crate::i18n::tr("Name:"));
                            ui.add(egui::TextEdit::singleline(&mut self.diff_name).desired_width(180.0).hint_text("Diff_1"));
                            ui.end_row();
                        });

                        let va = &self.volumes[idx_a];
                        let vb = &self.volumes[idx_b];
                        let same_vol = idx_a == idx_b;
                        let dim_mismatch = (va.nx, va.ny, va.nz) != (vb.nx, vb.ny, vb.nz);
                        ui.add_space(4.0);
                        if same_vol {
                            ui.label(
                                RichText::new(crate::i18n::tr("Select two different datasets for Object A and Object B."))
                                    .size(11.0)
                                    .color(Color32::from_rgb(190, 75, 20)),
                            );
                        } else if dim_mismatch {
                            ui.label(
                                RichText::new(format!(
                                    "Dimension mismatch: A is {}x{}x{}, B is {}x{}x{}.",
                                    va.nx, va.ny, va.nz, vb.nx, vb.ny, vb.nz
                                ))
                                .size(11.0)
                                .color(Color32::from_rgb(190, 75, 20)),
                            );
                        }
                        ui.add_space(6.0);
                        if ui
                            .add_enabled(
                                !same_vol && !dim_mismatch,
                                egui::Button::new(crate::i18n::tr("Create Temporary Diff Object")),
                            )
                            .clicked()
                        {
                            self.create_diff_object();
                        }
                    }
                });
            self.show_diff_window = open;
        }

        // Floating Tools -> Cache & Storage window
        if self.show_cache_window {
            let mut open = self.show_cache_window;
            let mut next_lang: Option<Language> = None;
            egui::Window::new(tr("Tools — Cache & Storage"))
                .fade_out(false)
                .open(&mut open)
                .default_size([520.0, 440.0])
                .resizable(true)
                .show(ctx, |ui| {
                    let stats = self.cache_manager.stats();
                    let active_io = self.scheduler.active_requests();

                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("Interface Language")).strong().size(12.5));
                        let mut cur_lang = self.language;
                        egui::ComboBox::from_id_salt("settings_lang_combo")
                            .selected_text(cur_lang.native_name())
                            .show_ui(ui, |ui| {
                                for lang in Language::ALL {
                                    if ui.selectable_value(&mut cur_lang, lang, lang.native_name()).changed() {
                                        next_lang = Some(lang);
                                    }
                                }
                            });
                    });
                    ui.separator();

                    ui.label(RichText::new(tr("Local I/O Backend (for newly opened files)")).strong().size(12.5));
                    ui.horizontal(|ui| {
                        for mode in LocalIoMode::ALL {
                            ui.radio_value(&mut self.local_io_mode, mode, mode.label());
                        }
                    });
                    ui.separator();

                    ui.label(RichText::new(crate::i18n::tr("Two-Tier LRU Cache")).strong().size(12.5));
                    let ram_used_mb = stats.ram_used_bytes as f32 / (1024.0 * 1024.0);
                    let ram_budget_f = (stats.ram_budget_bytes as f32 / (1024.0 * 1024.0)).max(1.0);
                    ui.horizontal(|ui| {
                        ui.label(i18n::tr_ram_lru(ram_used_mb, ram_budget_f, stats.ram_entries, stats.ram_hit_ratio()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(crate::i18n::tr("Clear RAM")).clicked() {
                                self.cache_manager.clear_ram();
                                for ws in &mut self.workspaces {
                                    for w in &mut ws.windows {
                                        w.cached_slices.clear();
                                        w.state_2d.invalidate_texture();
                                    }
                                }
                            }
                        });
                    });
                    ui.add(egui::ProgressBar::new((ram_used_mb / ram_budget_f).clamp(0.0, 1.0)));
                    if ui
                        .add(egui::Slider::new(&mut self.ram_budget_mb, 64..=8192).suffix(" MB").text(crate::i18n::tr("RAM Budget")))
                        .changed()
                    {
                        self.cache_manager.set_ram_budget_mb(self.ram_budget_mb);
                    }

                    ui.add_space(4.0);
                    let disk_used_mb = stats.disk_used_bytes as f32 / (1024.0 * 1024.0);
                    let disk_budget_f = (stats.disk_budget_bytes as f32 / (1024.0 * 1024.0)).max(1.0);
                    ui.horizontal(|ui| {
                        ui.label(i18n::tr_disk_lru(disk_used_mb, disk_budget_f, stats.disk_entries));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(crate::i18n::tr("Clear All")).clicked() {
                                self.cache_manager.clear_all();
                                for ws in &mut self.workspaces {
                                    for w in &mut ws.windows {
                                        w.cached_slices.clear();
                                        w.state_2d.invalidate_texture();
                                    }
                                }
                            }
                            if ui.small_button(crate::i18n::tr("Clear Disk")).clicked() {
                                self.cache_manager.clear_disk();
                            }
                        });
                    });
                    ui.add(egui::ProgressBar::new((disk_used_mb / disk_budget_f).clamp(0.0, 1.0)));
                    if ui
                        .add(egui::Slider::new(&mut self.disk_budget_mb, 256..=102_400).suffix(" MB").text(crate::i18n::tr("Disk Budget")))
                        .changed()
                    {
                        self.cache_manager.set_disk_budget_mb(self.disk_budget_mb);
                    }
                    let cache_dir_str = i18n::tr_cache_dir(self.cache_manager.disk_cache_dir());
                    ui.add(
                        egui::Label::new(
                            RichText::new(&cache_dir_str)
                                .size(10.5)
                                .color(pal.text_muted),
                        )
                        .truncate(),
                    )
                    .on_hover_text(cache_dir_str);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "RAM hits/misses/evict: {}/{}/{}  |  Disk hits/misses/evict: {}/{}/{}  |  Active I/O: {}",
                                stats.ram_hits,
                                stats.ram_misses,
                                stats.ram_evictions,
                                stats.disk_hits,
                                stats.disk_misses,
                                stats.disk_evictions,
                                active_io
                            ))
                            .size(10.5),
                        );
                        if active_io > 0 && ui.small_button(crate::i18n::tr("Cancel All I/O")).clicked() {
                            self.scheduler.cancel_all();
                        }
                    });

                    ui.separator();
                    ui.label(RichText::new(crate::i18n::tr("Network & Remote I/O")).strong().size(12.5));
                    let net = self.network_telemetry.snapshot();
                    let net_mb = net.bytes_downloaded as f32 / (1024.0 * 1024.0);
                    let rate_mb = net.bytes_per_sec as f32 / (1024.0 * 1024.0);
                    ui.horizontal(|ui| {
                        ui.label(i18n::tr_net_stats(
                            net_mb,
                            rate_mb,
                            net.requests_total,
                            net.requests_active,
                        ));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(crate::i18n::tr("Reset Net Stats")).clicked() {
                                self.network_telemetry.reset();
                            }
                            if (active_io > 0 || !self.open_jobs.is_empty())
                                && ui.small_button(crate::i18n::tr("Cancel In-Flight")).clicked()
                            {
                                self.scheduler.cancel_all();
                                for (_, _, j) in &self.open_jobs {
                                    j.cancel.cancel();
                                }
                                self.open_jobs.clear();
                            }
                        });
                    });

                    ui.separator();
                    ui.heading(crate::i18n::tr("Loaded Volumes & Geometry Index"));
                    egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                        egui::Grid::new("cache_vols_grid").striped(true).num_columns(4).show(ui, |ui| {
                            ui.strong(crate::i18n::tr("Volume"));
                            ui.strong(crate::i18n::tr("Backend"));
                            ui.strong(crate::i18n::tr("Geometry"));
                            ui.strong(crate::i18n::tr("Index"));
                            ui.end_row();
                            let mut start_idx_for: Option<usize> = None;
                            let mut cancel_idx_for: Option<u64> = None;
                            for (vi, vol) in self.volumes.iter().enumerate() {
                                let vid = vol.source.id();
                                ui.label(&vol.name);
                                ui.label(vol.backend_label());
                                if let Some(job) = self.index_jobs.get(&vid) {
                                    let p = job.progress_permille.load(Ordering::Relaxed) as f32 / 1000.0;
                                    ui.add(egui::ProgressBar::new(p).desired_width(110.0).text(format!("{:.0}%", p * 100.0)));
                                    if ui.small_button(crate::i18n::tr("Cancel")).clicked() {
                                        cancel_idx_for = Some(vid);
                                    }
                                } else {
                                    ui.label(vol.geometry_status().label());
                                    if vol.source.supports_full_index()
                                        && vol.geometry_status() != GeometryStatus::IndexedExact
                                    {
                                        if ui.small_button(crate::i18n::tr("Build .idx")).clicked() {
                                            start_idx_for = Some(vi);
                                        }
                                    } else {
                                        ui.label("—");
                                    }
                                }
                                ui.end_row();
                            }
                            if let Some(vid) = cancel_idx_for {
                                if let Some(job) = self.index_jobs.get(&vid) {
                                    job.cancel.cancel();
                                }
                            }
                            if let Some(vi) = start_idx_for {
                                let src = self.volumes[vi].source.clone();
                                let vid = src.id();
                                let handle = self.scheduler.spawn_index_job(src, Some(ctx.clone()));
                                self.index_jobs.insert(vid, handle);
                            }
                        });
                    });
                });
            self.show_cache_window = open;
            if let Some(lang) = next_lang {
                self.set_language(lang);
            }
        }

        // VS Code Remote-SSH style Command Palette & Remote Folder Browser
        self.render_remote_command_palette(ctx, pal);

        // Floating SEG-Y Header Filters window
        if let Some(vi) = self.nd_filter_vol_idx {
            if vi < self.volumes.len() {
                let mut open = true;
                let title = i18n::tr_header_filters_title(&self.volumes[vi].name);
                let mut changed = false;
                egui::Window::new(title)
                    .fade_out(false)
                    .open(&mut open)
                    .default_size([560.0, 320.0])
                    .resizable(true)
                    .show(ctx, |ui| {
                        changed = views::render_segy_filter_panel(
                            ui,
                            &mut self.volumes[vi],
                            &mut self.status_msg,
                        );
                    });
                if changed {
                    self.on_volume_filter_changed(vi);
                }
                if !open {
                    self.nd_filter_vol_idx = None;
                }
            } else {
                self.nd_filter_vol_idx = None;
            }
        }

        // Floating Tools -> New / Edit 4D Animation window (Option 1: cleanly separated modes)
        if self.show_anim_builder {
            let mut open = self.show_anim_builder;
            let mut close_now = false;
            let win_title = match &self.anim_builder_editing {
                Some(orig) => i18n::tr_edit_4d_title(orig),
                None => tr("New 4D Animation").to_string(),
            };
            egui::Window::new(win_title)
                .id(egui::Id::new("anim_4d_editor_window"))
                .fade_out(false)
                .open(&mut open)
                .default_size([620.0, 440.0])
                .min_size([380.0, 260.0])
                .resizable(true)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::tr("Animation Name:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.anim_builder_name)
                                .desired_width(240.0)
                                .hint_text("Anim_1"),
                        );
                    });
                    ui.separator();

                    if self.volumes.is_empty() {
                        ui.label(crate::i18n::tr("No open SEG-Y files. Open or drop SEG-Y files first."));
                        ui.add_space(8.0);
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            close_now = true;
                        }
                    } else {
                        let col_h = (ui.available_height() - 62.0).max(120.0);
                        let q = self.anim_builder_search.trim().to_lowercase();
                        let matching_vols: Vec<(usize, String, bool, [u8; 3])> = self
                            .volumes
                            .iter()
                            .enumerate()
                            .filter(|(_, v)| q.is_empty() || v.name.to_lowercase().contains(&q))
                            .map(|(i, v)| (i, v.name.clone(), v.is_3d, v.accent_color))
                            .collect();

                        ui.columns(2, |cols| {
                            cols[0].horizontal_wrapped(|ui| {
                                ui.strong(i18n::tr_open_files(matching_vols.len(), self.volumes.len()));
                                if ui.small_button(crate::i18n::tr("Add All")).on_hover_text(crate::i18n::tr("Append matching open files in current list order")).clicked() {
                                    for (_, name, _, _) in &matching_vols {
                                        self.anim_builder_frames.push(name.clone());
                                    }
                                }
                                if ui.small_button(crate::i18n::tr("Add Sorted (A-Z)")).on_hover_text(crate::i18n::tr("Append matching open files sorted naturally")).clicked() {
                                    let mut names: Vec<String> = matching_vols.iter().map(|(_, n, _, _)| n.clone()).collect();
                                    names.sort_by(|a, b| Series4D::natural_cmp(a, b));
                                    self.anim_builder_frames.extend(names);
                                }
                            });
                            cols[0].add(
                                egui::TextEdit::singleline(&mut self.anim_builder_search)
                                    .desired_width(f32::INFINITY)
                                    .hint_text(crate::i18n::tr("Filter files...")),
                            );
                            cols[0].separator();
                            let left_h = (col_h - 24.0).max(96.0);
                            egui::ScrollArea::both()
                                .id_salt("anim_builder_open_files")
                                .auto_shrink([false, false])
                                .min_scrolled_height(left_h)
                                .max_height(left_h)
                                .show(&mut cols[0], |ui| {
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                    if matching_vols.is_empty() {
                                        ui.label(RichText::new(crate::i18n::tr("No files match filter.")).size(10.5).color(pal.text_muted));
                                    } else {
                                        for (_, vname, is_3d, accent) in &matching_vols {
                                            ui.horizontal(|ui| {
                                                if icon_btn(
                                                    ui,
                                                    Vec2::splat(18.0),
                                                    egui_phosphor::regular::PLUS,
                                                    11.0,
                                                    pal.btn_bg,
                                                    pal.active_bg,
                                                    pal.text_primary,
                                                    tr("Append as next frame"),
                                                )
                                                .clicked()
                                                {
                                                    self.anim_builder_frames.push(vname.clone());
                                                }
                                                let tag = if *is_3d { "3D" } else { "2D" };
                                                let c = Color32::from_rgb(accent[0], accent[1], accent[2]);
                                                ui.label(RichText::new(tag).size(10.0).strong().color(c));
                                                ui.label(RichText::new(vname).size(11.0));
                                            });
                                        }
                                    }
                                });

                            cols[1].horizontal_wrapped(|ui| {
                                ui.strong(i18n::tr_frames(self.anim_builder_frames.len()));
                                if !self.anim_builder_frames.is_empty() {
                                    if ui.small_button(crate::i18n::tr("Sort A-Z")).on_hover_text(crate::i18n::tr("Sort selected frames naturally")).clicked() {
                                        self.anim_builder_frames.sort_by(|a, b| Series4D::natural_cmp(a, b));
                                    }
                                    if ui.small_button(crate::i18n::tr("Reverse")).clicked() {
                                        self.anim_builder_frames.reverse();
                                    }
                                    if ui.small_button(crate::i18n::tr("Clear")).clicked() {
                                        self.anim_builder_frames.clear();
                                    }
                                }
                            });
                            cols[1].separator();
                            egui::ScrollArea::both()
                                .id_salt("anim_builder_frames")
                                .auto_shrink([false, false])
                                .min_scrolled_height(col_h)
                                .max_height(col_h)
                                .show(&mut cols[1], |ui| {
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                    if self.anim_builder_frames.is_empty() {
                                        ui.label(RichText::new(crate::i18n::tr("Click + on open files to assemble frames in order.")).size(10.5).color(pal.text_muted));
                                    } else {
                                        let mut move_up: Option<usize> = None;
                                        let mut move_dn: Option<usize> = None;
                                        let mut rem: Option<usize> = None;
                                        let total_f = self.anim_builder_frames.len();
                                        let idx_digits = total_f.to_string().len().max(2);
                                        let idx_w = 10.0 + (idx_digits as f32) * 7.0;
                                        let disabled_fg = Color32::from_rgb(185, 192, 204);
                                        for (fi, fname) in self.anim_builder_frames.iter().enumerate() {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 3.0;
                                                let (num_r, _) = ui.allocate_exact_size(Vec2::new(idx_w, 16.0), egui::Sense::hover());
                                                ui.painter().text(
                                                    num_r.left_center(),
                                                    egui::Align2::LEFT_CENTER,
                                                    format!("#{}", fi + 1),
                                                    FontId::monospace(10.0),
                                                    pal.text_muted,
                                                );

                                                let can_up = fi > 0;
                                                if icon_btn(
                                                    ui,
                                                    Vec2::splat(18.0),
                                                    egui_phosphor::regular::CARET_UP,
                                                    11.0,
                                                    pal.btn_bg,
                                                    if can_up { pal.active_bg } else { pal.btn_bg },
                                                    if can_up { pal.text_primary } else { disabled_fg },
                                                    tr("Move frame up"),
                                                )
                                                .clicked()
                                                    && can_up
                                                {
                                                    move_up = Some(fi);
                                                }

                                                let can_dn = fi + 1 < total_f;
                                                if icon_btn(
                                                    ui,
                                                    Vec2::splat(18.0),
                                                    egui_phosphor::regular::CARET_DOWN,
                                                    11.0,
                                                    pal.btn_bg,
                                                    if can_dn { pal.active_bg } else { pal.btn_bg },
                                                    if can_dn { pal.text_primary } else { disabled_fg },
                                                    tr("Move frame down"),
                                                )
                                                .clicked()
                                                    && can_dn
                                                {
                                                    move_dn = Some(fi);
                                                }

                                                if icon_btn(
                                                    ui,
                                                    Vec2::splat(18.0),
                                                    egui_phosphor::regular::X,
                                                    11.0,
                                                    pal.btn_bg,
                                                    Color32::from_rgb(248, 224, 224),
                                                    pal.text_primary,
                                                    tr("Remove frame from animation"),
                                                )
                                                .clicked()
                                                {
                                                    rem = Some(fi);
                                                }

                                                ui.label(RichText::new(fname).size(11.0));
                                            });
                                        }
                                        if let Some(i) = move_up {
                                            self.anim_builder_frames.swap(i, i - 1);
                                        } else if let Some(i) = move_dn {
                                            self.anim_builder_frames.swap(i, i + 1);
                                        } else if let Some(i) = rem {
                                            self.anim_builder_frames.remove(i);
                                        }
                                    }
                                });
                        });

                        ui.separator();
                        ui.horizontal(|ui| {
                            let is_editing = self.anim_builder_editing.is_some();
                            let can_save = self.anim_builder_frames.len() >= 2;
                            let btn_lbl = if is_editing { tr("Save") } else { tr("Create") };
                            if ui.add_enabled(can_save, egui::Button::new(btn_lbl)).clicked() {
                                let raw_name = self.anim_builder_name.trim();
                                let final_name = if raw_name.is_empty() {
                                    format!("Anim_{}", self.series_4d.len() + 1)
                                } else {
                                    raw_name.to_string()
                                };
                                let mut s = Series4D::new(final_name.clone(), self.anim_builder_frames.clone());
                                let vnames: Vec<String> = self.volumes.iter().map(|v| v.name.clone()).collect();
                                let vrefs: Vec<&str> = vnames.iter().map(|x| x.as_str()).collect();
                                s.resolve(&vrefs);

                                if let Some(old_name) = self.anim_builder_editing.take() {
                                    if old_name != final_name {
                                        self.series_4d.retain(|x| x.name != final_name);
                                        for ws in &mut self.workspaces {
                                            for w in &mut ws.windows {
                                                for it in &mut w.items {
                                                    if it.series_name.as_deref() == Some(old_name.as_str()) {
                                                        it.series_name = Some(final_name.clone());
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if let Some(pos) = self.series_4d.iter().position(|x| x.name == old_name || x.name == final_name) {
                                        self.series_4d[pos] = s.clone();
                                    } else {
                                        self.series_4d.push(s.clone());
                                    }
                                } else if let Some(pos) = self.series_4d.iter().position(|x| x.name == final_name) {
                                    self.series_4d[pos] = s.clone();
                                } else {
                                    self.series_4d.push(s.clone());
                                }

                                self.resolve_series_4d();
                                for ws in &mut self.workspaces {
                                    for w in &mut ws.windows {
                                        if w.items.iter().any(|it| it.series_name.as_deref() == Some(final_name.as_str())) {
                                            w.state_2d.invalidate_texture();
                                        }
                                    }
                                }
                                self.save_current_folder_config();
                                self.anim_builder_frames.clear();
                                self.anim_builder_search.clear();
                                self.anim_builder_name = format!("Anim_{}", self.series_4d.len() + 1);
                                self.status_msg = format!(
                                    "Saved 4D animation '{}' ({} frames) — drag it from Project Objects to any window",
                                    s.name,
                                    s.frames.len()
                                );
                                close_now = true;
                            }
                            if ui.button(crate::i18n::tr("Cancel")).clicked() {
                                close_now = true;
                            }
                            if !can_save {
                                ui.label(RichText::new(crate::i18n::tr("Add at least 2 frames")).size(10.5).color(pal.text_muted));
                            }
                            if let Some(ref orig_name) = self.anim_builder_editing.clone() {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let del_btn = egui::Button::new(
                                        RichText::new(crate::i18n::tr("Delete")).color(Color32::from_rgb(175, 35, 35)),
                                    );
                                    if ui.add(del_btn).on_hover_text(crate::i18n::tr("Delete this 4D animation (keeps SEG-Y files)")).clicked() {
                                        self.series_4d.retain(|x| x.name != *orig_name);
                                        for ws in &mut self.workspaces {
                                            for w in &mut ws.windows {
                                                w.items.retain(|it| it.series_name.as_deref() != Some(orig_name.as_str()));
                                                w.state_2d.invalidate_texture();
                                            }
                                        }
                                        self.save_current_folder_config();
                                        self.status_msg = format!("Deleted 4D animation '{orig_name}'");
                                        close_now = true;
                                    }
                                });
                            }
                        });
                    }
                });
            if close_now || !open {
                self.show_anim_builder = false;
                self.anim_builder_editing = None;
            } else {
                self.show_anim_builder = open;
            }
        }

        // Configuration Integrity Warning Dialog
        if let Some(warn_text) = self.config_warning.clone() {
            let mut dismiss = false;
            egui::Window::new(crate::i18n::tr("Config Integrity Warning"))
                .fade_out(false)
                .collapsible(false)
                .resizable(true)
                .default_width(440.0)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (wr, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                        let wcol = Color32::from_rgb(190, 75, 20);
                        paint_icon(ui.painter(), wr, egui_phosphor::regular::WARNING, 16.0, wcol);
                        ui.label(
                            RichText::new(crate::i18n::tr("Workspace config check failed"))
                                .strong()
                                .size(13.0)
                                .color(wcol),
                        );
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(&warn_text).size(11.5).color(pal.text_primary));
                    ui.add_space(10.0);
                    if ui.button(crate::i18n::tr("OK (Use Fresh Workspace)")).clicked() {
                        dismiss = true;
                    }
                });
            if dismiss {
                self.config_warning = None;
                self.save_current_folder_config();
            }
        }

        // Reset Saved Layout confirmation dialog
        if self.confirm_reset_config {
            let mut do_reset = false;
            let mut cancel = false;
            egui::Window::new(crate::i18n::tr("Reset Saved Layout?"))
                .fade_out(false)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(crate::i18n::tr("Reset all saved workspaces, window layouts, and display settings to defaults?"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Reset")).clicked() {
                            do_reset = true;
                        }
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if do_reset {
                self.confirm_reset_config = false;
                self.reset_all_settings(ctx);
            } else if cancel {
                self.confirm_reset_config = false;
            }
        }

        // About Simple Seismic Viewer (non-macOS / headless)
        if self.show_about {
            egui::Window::new(crate::i18n::tr("About Simple Seismic Viewer"))
                .fade_out(false)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(RichText::new(crate::i18n::tr("Simple Seismic Viewer")).strong().size(15.0));
                    ui.label(i18n::tr_version(env!("CARGO_PKG_VERSION")));
                    ui.add_space(4.0);
                    ui.label(crate::i18n::tr("Cross-platform 2D/3D/4D seismic data viewer (SEG-Y, Zarr, MDIO)."));
                    ui.add_space(8.0);
                    if ui.button(crate::i18n::tr("Close")).clicked() {
                        self.show_about = false;
                    }
                });
        }

        // Bottom Status Bar (with VS Code Remote-SSH style bottom-left indicator)
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.subpanel_bg)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(egui::Margin::symmetric(6.0, 2.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let remote_lbl = self.remote_indicator_label();
                    let pill_fill = if self.watched_sftp_cfg.is_some() {
                        Color32::from_rgb(0, 122, 204)
                    } else if let Some(ref rcfg) = self.watched_remote_cfg {
                        match parse_remote_uri(&rcfg.uri).map(|p| p.scheme) {
                            Ok(RemoteScheme::S3) => Color32::from_rgb(200, 105, 18),
                            Ok(RemoteScheme::Gcs) => Color32::from_rgb(38, 114, 210),
                            _ => Color32::from_rgb(108, 72, 178),
                        }
                    } else {
                        Color32::from_rgb(22, 130, 124)
                    };
                    let font_id = FontId::proportional(10.5);
                    let galley = ui.painter().layout_no_wrap(
                        remote_lbl.clone(),
                        font_id,
                        Color32::WHITE,
                    );
                    let icon_sz = 14.0;
                    let pad_x = 7.0;
                    let gap = 4.0;
                    let pill_w = (pad_x * 2.0 + icon_sz + gap + galley.size().x).max(74.0);
                    let (pill_r, pill_resp) =
                        ui.allocate_exact_size(egui::vec2(pill_w, 19.0), egui::Sense::click());
                    let bg = if pill_resp.hovered() {
                        Color32::from_rgb(
                            pill_fill.r().saturating_add(18),
                            pill_fill.g().saturating_add(18),
                            pill_fill.b().saturating_add(18),
                        )
                    } else {
                        pill_fill
                    };
                    ui.painter().rect_filled(pill_r, 3.0, bg);
                    let icon_rect = Rect::from_center_size(
                        Pos2::new(pill_r.left() + pad_x + icon_sz * 0.5, pill_r.center().y),
                        Vec2::splat(icon_sz),
                    );
                    paint_icon(
                        ui.painter(),
                        icon_rect,
                        egui_phosphor::regular::PLUGS_CONNECTED,
                        13.0,
                        Color32::WHITE,
                    );
                    ui.painter().galley(
                        Pos2::new(
                            icon_rect.right() + gap,
                            pill_r.center().y - galley.size().y * 0.5,
                        ),
                        galley,
                        Color32::WHITE,
                    );
                    pill_resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            ui.is_enabled(),
                            remote_lbl.clone(),
                        )
                    });
                    if pill_resp
                        .on_hover_text(crate::i18n::tr("Connect to Remote / Switch Connection (Cmd+Shift+O)"))
                        .clicked()
                    {
                        if self.remote_palette.open {
                            self.close_remote_palette();
                        } else {
                            self.open_remote_palette(RemotePaletteStep::Connect);
                        }
                    }
                    ui.add_space(6.0);
                    let status_w = (ui.available_width() - 320.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(status_w, 18.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&self.status_msg)
                                        .size(11.0)
                                        .color(pal.text_primary),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&self.status_msg);
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut chosen_lang: Option<Language> = None;
                        ui.menu_button(
                            RichText::new(format!(
                                "{} {}",
                                egui_phosphor::regular::GLOBE,
                                self.language.short_code()
                            ))
                            .size(10.5)
                            .color(pal.text_muted),
                            |ui| {
                                for lang in Language::ALL {
                                    let selected = self.language == lang;
                                    if ui.selectable_label(selected, lang.native_name()).clicked() {
                                        chosen_lang = Some(lang);
                                        ui.close_menu();
                                    }
                                }
                            },
                        )
                        .response
                        .on_hover_text(tr("Interface Language"));
                        if let Some(lang) = chosen_lang {
                            self.set_language(lang);
                        }
                        ui.separator();
                        let stats = self.cache_manager.stats();
                        let net = self.network_telemetry.snapshot();
                        let active_io = self.scheduler.active_requests();
                        let ram_mb = stats.ram_used_bytes as f32 / (1024.0 * 1024.0);
                        let disk_mb = stats.disk_used_bytes as f32 / (1024.0 * 1024.0);
                        if active_io > 0 && ui.small_button(crate::i18n::tr("Stop")).on_hover_text(crate::i18n::tr("Cancel in-flight slice & remote I/O")).clicked() {
                            self.scheduler.cancel_all();
                        }
                        let mut parts = Vec::new();
                        if net.bytes_downloaded > 0 || net.requests_active > 0 {
                            let rate_mb = net.bytes_per_sec as f32 / (1024.0 * 1024.0);
                            let tot_mb = net.bytes_downloaded as f32 / (1024.0 * 1024.0);
                            parts.push(format!("{}: {rate_mb:.1} MB/s ({tot_mb:.1} MB)", tr("Net")));
                        }
                        if active_io > 0 {
                            parts.push(format!("I/O: {active_io}"));
                        }
                        parts.push(format!("RAM: {ram_mb:.0}/{} MB", self.ram_budget_mb));
                        parts.push(format!("{}: {disk_mb:.0} MB", tr("Disk")));
                        parts.push(format!("{}: {:.0}%", tr("Hit"), stats.ram_hit_ratio()));
                        let cache_lbl = parts.join("  ·  ");
                        if ui
                            .add(
                                egui::Button::new(RichText::new(cache_lbl).size(10.5).color(pal.text_muted))
                                    .frame(false),
                            )
                            .on_hover_text(crate::i18n::tr("Open Cache & Storage / Network I/O settings"))
                            .clicked()
                        {
                            self.show_cache_window = !self.show_cache_window;
                        }
                    });
                });
            });

        // Central Workspace
        let mut trace_windows: Vec<(usize, String, Slice2D)> = Vec::new();
        let mut sync_2d_src: Option<(f32, f32, Vec2)> = None;
        let mut sync_3d_src: Option<(f32, f32, f32, Vec2)> = None;
        let mut link_slice_src: Option<(SliceAxis, usize, usize, usize, usize, Cube3DState)> = None;
        let mut link_4d_src: Option<usize> = None;
        let mut nd_filter_req: Option<usize> = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(pal.workspace_bg))
            .show(ctx, |ui| {
                match self.mode {
                    WorkspaceMode::Headers => {
                        let hdr_vi = self
                            .selected_proj_vol
                            .filter(|&i| i < self.volumes.len())
                            .or_else(|| {
                                self.active_windows()
                                    .iter()
                                    .find(|w| w.id == self.active_win_id)
                                    .and_then(|w| w.first_visible_vol())
                            })
                            .or_else(|| if self.volumes.is_empty() { None } else { Some(0) });
                        if let Some(vi) = hdr_vi {
                            let outcome = views::render_headers_view(
                                ui,
                                &mut self.volumes[vi],
                                &mut self.headers_selected_trace,
                                &mut self.headers_page,
                                &mut self.headers_cached_trace,
                                &mut self.segy_editor_state,
                                &mut self.status_msg,
                            );
                            if outcome.filter_changed {
                                self.on_volume_filter_changed(vi);
                            }
                            if let Some((settings, apply_to_folder)) = outcome.apply_segy_settings {
                                self.apply_segy_settings_to_volume(vi, settings, apply_to_folder);
                            } else if outcome.reset_segy_settings {
                                self.reset_segy_settings_for_volume(vi);
                            }
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(48.0);
                                    ui.label(
                                        RichText::new(egui_phosphor::regular::TABLE)
                                            .size(34.0)
                                            .color(pal.text_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(crate::i18n::tr("No dataset loaded"))
                                            .strong()
                                            .size(13.5)
                                            .color(pal.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(crate::i18n::tr("Open a local or remote folder to inspect headers and structure."))
                                            .size(11.5)
                                            .color(pal.text_muted),
                                    );
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        if ui
                                            .button(format!("{} {}", egui_phosphor::regular::FOLDER_OPEN, tr("Open Local Folder...")))
                                            .clicked()
                                            && !self.headless_mode
                                        {
                                            self.open_folder_dialog();
                                        }
                                        if ui
                                            .button(format!("{} {}", egui_phosphor::regular::PLUGS_CONNECTED, tr("Connect to Remote...")))
                                            .clicked()
                                        {
                                            self.open_remote_palette(RemotePaletteStep::Connect);
                                        }
                                    });
                                });
                            });
                        }
                    }
                    WorkspaceMode::Workspace(ws_idx) => {
                        let ws_idx = ws_idx.min(self.workspaces.len() - 1);
                        let mut next_win_id = self.next_win_id;
                        let mut banner_apply: Option<(usize, SegyReadSettings)> = None;
                        {
                            let ws = &mut self.workspaces[ws_idx];
                            ws.ensure_grid(&mut next_win_id);

                            let full_avail = ui.available_rect_before_wrap();
                            let rows = ws.rows.max(1);
                            let cols = ws.cols.max(1);
                            let gap = 6.0_f32;
                            let avail_w = full_avail.width();
                            let avail_h = (full_avail.height() - 26.0).max(160.0);
                            let base_col_w = ((avail_w - gap * cols as f32) / cols as f32).max(200.0);
                            let base_row_h = ((avail_h - gap * rows as f32) / rows as f32).max(160.0);
                            let active_wi = ws.windows.iter().position(|w| w.id == self.active_win_id).unwrap_or(0);
                            let active_r = (active_wi / cols).min(rows - 1);
                            let active_c = (active_wi % cols).min(cols - 1);

                            // Workspace N x M layout bar
                            let top_bar_r = Rect::from_min_size(
                                full_avail.min,
                                Vec2::new(full_avail.width(), 26.0),
                            );
                            ui.painter().rect_filled(top_bar_r, 0.0, pal.win_hdr_bg);
                            ui.painter().line_segment(
                                [Pos2::new(top_bar_r.left(), top_bar_r.bottom()), Pos2::new(top_bar_r.right(), top_bar_r.bottom())],
                                Stroke::new(1.0_f32, pal.border),
                            );
                            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(top_bar_r.shrink2(Vec2::new(8.0, 2.0))), |ui| {
                                ui.horizontal_centered(|ui| {
                                    let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                                    ui.painter().circle_filled(dot_r.center(), 4.0, WORKSPACE_DOT_COLORS[ws_idx]);
                                    ui.label(RichText::new(i18n::tr_workspace(ws_idx + 1)).strong().size(11.5).color(pal.text_primary));
                                    ui.separator();
                                    ui.label(RichText::new(crate::i18n::tr("Layout:")).size(11.0).color(pal.text_muted));
                                    if ui.add(egui::DragValue::new(&mut ws.rows).range(1..=20).speed(0.1)).on_hover_text(crate::i18n::tr("Rows (N)")).changed() {
                                        ws.ensure_grid(&mut next_win_id);
                                    }
                                    ui.label(RichText::new("×").size(11.0).color(pal.text_muted));
                                    if ui.add(egui::DragValue::new(&mut ws.cols).range(1..=20).speed(0.1)).on_hover_text(crate::i18n::tr("Columns (M)")).changed() {
                                        ws.ensure_grid(&mut next_win_id);
                                    }

                                    let cur_c = active_c.min(ws.col_weights.len().saturating_sub(1));
                                    let cur_r = active_r.min(ws.row_weights.len().saturating_sub(1));
                                    let mut cur_w_px = (base_col_w * ws.col_weights[cur_c]).max(80.0);
                                    let mut cur_h_px = (base_row_h * ws.row_weights[cur_r]).max(80.0);
                                    ui.separator();
                                    ui.label(RichText::new(crate::i18n::tr("Win:")).size(11.0).color(pal.text_muted));
                                    if ui
                                        .add(egui::DragValue::new(&mut cur_w_px).speed(6.0).range(80.0..=f32::INFINITY).suffix(" px"))
                                        .on_hover_text(crate::i18n::tr("Active window column width (unbounded)"))
                                        .changed()
                                    {
                                        ws.col_weights[cur_c] = (cur_w_px / base_col_w).max(80.0 / base_col_w);
                                    }
                                    ui.label(RichText::new("×").size(11.0).color(pal.text_muted));
                                    if ui
                                        .add(egui::DragValue::new(&mut cur_h_px).speed(6.0).range(80.0..=f32::INFINITY).suffix(" px"))
                                        .on_hover_text(crate::i18n::tr("Active window row height (unbounded)"))
                                        .changed()
                                    {
                                        ws.row_weights[cur_r] = (cur_h_px / base_row_h).max(80.0 / base_row_h);
                                    }
                                    if ui.small_button(crate::i18n::tr("Fit")).on_hover_text(crate::i18n::tr("Reset all window sizes to fit workspace")).clicked() {
                                        ws.col_weights.fill(1.0);
                                        ws.row_weights.fill(1.0);
                                    }
                                });
                            });
                            ui.advance_cursor_after_rect(top_bar_r);

                            // Auto-detected non-standard SEG-Y geometry banner (one-click apply)
                            let mut banner_dismiss: Option<u64> = None;
                            let mut banner_details: Option<usize> = None;
                            let banner_target = ws
                                .windows
                                .iter()
                                .flat_map(|w| w.items.iter().map(|it| it.vol_idx))
                                .chain(self.selected_proj_vol.into_iter())
                                .find_map(|vi| {
                                    let v = self.volumes.get(vi)?;
                                    let vid = v.source.id();
                                    if self.dismissed_detect_banners.contains(&vid) {
                                        return None;
                                    }
                                    let cand = v.source.segy_detected_candidate()?;
                                    let (cur_s, _, _) = v.source.segy_read_settings()?;
                                    Some((vi, vid, v.name.clone(), cand, cur_s))
                                });
                            if let Some((b_vi, b_vid, b_name, cand, cur_s)) = banner_target {
                                egui::Frame::none()
                                    .fill(Color32::from_rgb(235, 244, 255))
                                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(175, 206, 242)))
                                    .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(egui_phosphor::regular::INFO)
                                                    .color(Color32::from_rgb(0, 82, 164)),
                                            );
                                            ui.label(
                                                RichText::new(i18n::tr_detect_banner(&b_name, cand.inline.byte_1based, cand.crossline.byte_1based, cand.est_nx, cand.est_ny))
                                                .size(11.5)
                                                .color(Color32::from_rgb(20, 45, 78)),
                                            );
                                            if ui.small_button(crate::i18n::tr("Use these")).clicked() {
                                                let mut next_s = cur_s;
                                                next_s.mapping = cand.apply_to(next_s.mapping);
                                                banner_apply = Some((b_vi, next_s));
                                            }
                                            if ui.small_button(crate::i18n::tr("Details...")).clicked() {
                                                banner_details = Some(b_vi);
                                            }
                                            if ui.small_button(crate::i18n::tr("Keep as is")).clicked() {
                                                banner_dismiss = Some(b_vid);
                                            }
                                        });
                                    });
                            }
                            if let Some(b_vid) = banner_dismiss {
                                self.dismissed_detect_banners.insert(b_vid);
                            }
                            if let Some(b_vi) = banner_details {
                                self.selected_proj_vol = Some(b_vi);
                                self.mode = WorkspaceMode::Headers;
                            }

                            let col_ws: Vec<f32> = ws.col_weights.iter().map(|&w| (base_col_w * w).max(80.0)).collect();
                            let row_hs: Vec<f32> = ws.row_weights.iter().map(|&h| (base_row_h * h).max(80.0)).collect();
                            let total_w: f32 = col_ws.iter().sum::<f32>() + cols as f32 * gap;
                            let total_h: f32 = row_hs.iter().sum::<f32>() + rows as f32 * gap;

                            egui::ScrollArea::both()
                                .id_salt(("ws_grid_scroll", ws_idx))
                                .show(ui, |ui| {
                                    let (grid_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, total_h), egui::Sense::hover());

                                    // Compute column x-offsets and row y-offsets
                                    let mut col_xs = Vec::with_capacity(cols);
                                    let mut cx = grid_rect.left();
                                    for c_idx in 0..cols {
                                        col_xs.push(cx);
                                        cx += col_ws[c_idx] + gap;
                                    }
                                    let mut row_ys = Vec::with_capacity(rows);
                                    let mut ry = grid_rect.top();
                                    for r_idx in 0..rows {
                                        row_ys.push(ry);
                                        ry += row_hs[r_idx] + gap;
                                    }

                                    // Render windows in N x M grid
                                    for r_idx in 0..rows {
                                        for c_idx in 0..cols {
                                            let wi = r_idx * cols + c_idx;
                                            if wi >= ws.windows.len() {
                                                continue;
                                            }
                                            let cell_r = Rect::from_min_size(
                                                Pos2::new(col_xs[c_idx], row_ys[r_idx]),
                                                Vec2::new(col_ws[c_idx], row_hs[r_idx]),
                                            );
                                            let mut dummy_close = false;
                                            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(cell_r), |ui| {
                                                Self::render_viewport_window(
                                                    ui,
                                                    &mut ws.windows[wi],
                                                    &self.volumes,
                                                    &self.series_4d,
                                                    &self.cache_manager,
                                                    &self.scheduler,
                                                    self.bp_enabled,
                                                    self.bp_freqs,
                                                    self.data_gen,
                                                    &mut self.active_win_id,
                                                    self.cmap,
                                                    self.clip_pct,
                                                    pal,
                                                    false,
                                                    &mut dummy_close,
                                                    &mut trace_windows,
                                                    &mut sync_2d_src,
                                                    &mut sync_3d_src,
                                                    &mut link_slice_src,
                                                    &mut link_4d_src,
                                                    &mut self.confirm_remove_win_obj,
                                                    &mut nd_filter_req,
                                                    &dropped_os_files,
                                                    &mut os_drop_target_win,
                                                );
                                            });
                                        }
                                    }

                                    // Draggable vertical resize handles for all columns (including 1x1 and rightmost edge)
                                    let min_col_factor = 80.0 / base_col_w;
                                    for c_idx in 0..cols {
                                        let sx = col_xs[c_idx] + col_ws[c_idx];
                                        let s_rect = Rect::from_min_size(Pos2::new(sx, grid_rect.top()), Vec2::new(gap, total_h));
                                        let s_resp = ui.interact(s_rect, ui.id().with(("ws_col_div", ws_idx, c_idx)), egui::Sense::drag());
                                        if s_resp.hovered() || s_resp.dragged() {
                                            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                        }
                                        if s_resp.dragged() {
                                            let dx = s_resp.drag_delta().x;
                                            ws.col_weights[c_idx] = (ws.col_weights[c_idx] + dx / base_col_w).max(min_col_factor);
                                        }
                                        ui.painter().rect_filled(
                                            s_rect,
                                            0.0,
                                            if s_resp.hovered() || s_resp.dragged() { pal.active_bg } else { pal.border },
                                        );
                                    }

                                    // Draggable horizontal resize handles for all rows (including 1x1 and bottom edge)
                                    let min_row_factor = 80.0 / base_row_h;
                                    for r_idx in 0..rows {
                                        let sy = row_ys[r_idx] + row_hs[r_idx];
                                        let s_rect = Rect::from_min_size(Pos2::new(grid_rect.left(), sy), Vec2::new(total_w, gap));
                                        let s_resp = ui.interact(s_rect, ui.id().with(("ws_row_div", ws_idx, r_idx)), egui::Sense::drag());
                                        if s_resp.hovered() || s_resp.dragged() {
                                            ctx.set_cursor_icon(egui::CursorIcon::ResizeVertical);
                                        }
                                        if s_resp.dragged() {
                                            let dy = s_resp.drag_delta().y;
                                            ws.row_weights[r_idx] = (ws.row_weights[r_idx] + dy / base_row_h).max(min_row_factor);
                                        }
                                        ui.painter().rect_filled(
                                            s_rect,
                                            0.0,
                                            if s_resp.hovered() || s_resp.dragged() { pal.active_bg } else { pal.border },
                                        );
                                    }

                                    // Draggable bottom-right corner grip on every cell (unbounded W & H resize)
                                    for r_idx in 0..rows {
                                        for c_idx in 0..cols {
                                            let gx = col_xs[c_idx] + col_ws[c_idx] - 4.0;
                                            let gy = row_ys[r_idx] + row_hs[r_idx] - 4.0;
                                            let g_rect = Rect::from_min_size(Pos2::new(gx, gy), Vec2::splat(12.0));
                                            let g_resp = ui.interact(
                                                g_rect,
                                                ui.id().with(("ws_corner_div", ws_idx, r_idx, c_idx)),
                                                egui::Sense::drag(),
                                            );
                                            if g_resp.hovered() || g_resp.dragged() {
                                                ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                                            }
                                            if g_resp.dragged() {
                                                let d = g_resp.drag_delta();
                                                ws.col_weights[c_idx] =
                                                    (ws.col_weights[c_idx] + d.x / base_col_w).max(min_col_factor);
                                                ws.row_weights[r_idx] =
                                                    (ws.row_weights[r_idx] + d.y / base_row_h).max(min_row_factor);
                                            }
                                            let grip_col = if g_resp.hovered() || g_resp.dragged() {
                                                pal.active_fg
                                            } else {
                                                pal.text_muted
                                            };
                                            let br = Pos2::new(col_xs[c_idx] + col_ws[c_idx], row_ys[r_idx] + row_hs[r_idx]);
                                            ui.painter().line_segment(
                                                [Pos2::new(br.x - 7.0, br.y - 1.0), Pos2::new(br.x - 1.0, br.y - 7.0)],
                                                Stroke::new(1.2_f32, grip_col),
                                            );
                                            ui.painter().line_segment(
                                                [Pos2::new(br.x - 4.0, br.y - 1.0), Pos2::new(br.x - 1.0, br.y - 4.0)],
                                                Stroke::new(1.2_f32, grip_col),
                                            );
                                        }
                                    }
                                });
                        }
                        self.next_win_id = next_win_id;
                        if let Some((b_vi, next_s)) = banner_apply {
                            self.apply_segy_settings_to_volume(b_vi, next_s, false);
                        }
                    }
                }
            });

        if let Some(vi) = nd_filter_req {
            self.nd_filter_vol_idx = Some(vi);
        }

        // Open OS-dropped local project / Zarr / MDIO folders (ignore bare files)
        let _ = os_drop_target_win;
        if let Some(dir) = dropped_os_files.iter().find(|p| p.is_dir()).cloned() {
            self.switch_to_folder(dir);
        } else if !dropped_os_files.is_empty() {
            self.status_msg = "Open a local or remote folder (symlinks to SEG-Y/Zarr inside folders are supported).".to_string();
        }

        // Apply Linked Windows Sync (zoom, camera, and slice) across active workspace
        if let Some((zx, zy, pan)) = sync_2d_src {
            for w in self.active_windows_mut() {
                if w.linked {
                    w.state_2d.zoom_x = zx;
                    w.state_2d.zoom_y = zy;
                    w.state_2d.pan = pan;
                    w.state_3d.zoom = (zx * 1.15).clamp(0.1, 50.0);
                }
            }
        }
        if let Some((yaw, pitch, zoom, pan)) = sync_3d_src {
            for w in self.active_windows_mut() {
                if w.linked {
                    w.state_3d.yaw_deg = yaw;
                    w.state_3d.pitch_deg = pitch;
                    w.state_3d.zoom = zoom;
                    w.state_3d.pan = pan;
                    let z = (zoom / 1.15).clamp(0.05, 1000.0);
                    w.state_2d.zoom_x = z;
                    w.state_2d.zoom_y = z;
                }
            }
        }
        if let Some((ax, il, xl, tm, st, c3d)) = link_slice_src {
            for w in self.active_windows_mut() {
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
        if let Some(fidx) = link_4d_src {
            let series_list = self.series_4d.clone();
            for w in self.active_windows_mut() {
                if w.linked {
                    w.scrubber_4d.frame_idx = fidx;
                    for it in &mut w.items {
                        if let Some(ref sn) = it.series_name {
                            if let Some(s) = series_list.iter().find(|s| &s.name == sn && !s.frames.is_empty()) {
                                let fi = fidx.min(s.frames.len() - 1);
                                it.vol_idx = s.frames[fi];
                            }
                        }
                    }
                    w.state_2d.invalidate_texture();
                }
            }
        }

        // Confirmation dialog for removing an object from Window Objects
        if let Some((wid, item_idx, obj_name)) = self.confirm_remove_win_obj.clone() {
            let mut keep_open = true;
            egui::Window::new(crate::i18n::tr("Confirm Remove"))
                .fade_out(false)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut keep_open)
                .show(ctx, |ui| {
                    ui.label(i18n::tr_remove_from_win_confirm(&obj_name, wid));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Remove")).clicked() {
                            if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
                                if item_idx < w.items.len() {
                                    w.items.remove(item_idx);
                                    w.state_2d.invalidate_texture();
                                }
                            }
                            self.confirm_remove_win_obj = None;
                        }
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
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
            if let Some(w) = self.active_windows_mut().iter_mut().find(|w| w.id == wid) {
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
        // Draw drag ghost & clear drag state AFTER all viewports had a chance to handle drop
        if let Some(drag_series) = ctx.memory(|m| m.data.get_temp::<String>(egui::Id::new("drag_series_name"))) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()).or(i.pointer.latest_pos())) {
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("drag_ghost_4d")));
                let g = painter.layout_no_wrap(format!("4D: {drag_series}"), FontId::proportional(11.5), Color32::WHITE);
                let r = Rect::from_min_size(pos + Vec2::new(12.0, 12.0), g.size() + Vec2::new(12.0, 6.0));
                painter.rect_filled(r, 4.0, Color32::from_rgb(130, 60, 200));
                painter.galley(r.min + Vec2::new(6.0, 3.0), g, Color32::WHITE);
            }
            if ctx.input(|i| i.pointer.any_released()) {
                ctx.memory_mut(|m| m.data.remove::<String>(egui::Id::new("drag_series_name")));
            }
        }
        if let Some(drag_idx) = ctx.memory(|m| m.data.get_temp::<usize>(egui::Id::new("drag_vol_idx"))) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()).or(i.pointer.latest_pos())) {
                if let Some(v) = self.volumes.get(drag_idx) {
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

pub fn run_native_app() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot_path: Option<PathBuf> = None;
    let mut test_script_path: Option<PathBuf> = None;
    let mut config_dir_override: Option<PathBuf> = None;
    let mut open_folder_path: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--export-demo" && i + 1 < args.len() {
            let demo = SeismicVolume::generate_demo_cube();
            if let Err(e) = demo.save_to_file(std::path::Path::new(&args[i + 1])) {
                eprintln!("Failed to export demo SEG-Y: {e}");
                std::process::exit(1);
            }
            return Ok(());
        } else if args[i] == "--export-demo-4d" && i + 1 < args.len() {
            let out_dir = std::path::Path::new(&args[i + 1]);
            let count = args
                .get(i + 2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(12)
                .clamp(2, 100);
            if let Err(e) = std::fs::create_dir_all(out_dir) {
                eprintln!("Failed to create directory {}: {e}", out_dir.display());
                std::process::exit(1);
            }
            for iter in 0..count {
                let demo = SeismicVolume::generate_demo_4d_fwi_iteration(iter, count);
                let p = out_dir.join(format!("vp_iter_{iter:03}.sgy"));
                if let Err(e) = demo.save_to_file(&p) {
                    eprintln!("Failed to export {}: {e}", p.display());
                    std::process::exit(1);
                }
            }
            return Ok(());
        } else if args[i] == "--export-showcase-3d" && i + 1 < args.len() {
            if let Err(e) = SeismicVolume::export_showcase_3d_segy(std::path::Path::new(&args[i + 1])) {
                eprintln!("Failed to export showcase 3D SEG-Y: {e}");
                std::process::exit(1);
            }
            return Ok(());
        } else if args[i] == "--export-showcase-4d" && i + 1 < args.len() {
            let out_dir = std::path::Path::new(&args[i + 1]);
            let count = args
                .get(i + 2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(60)
                .clamp(2, 120);
            if let Err(e) = SeismicVolume::export_showcase_4d_series(out_dir, count) {
                eprintln!("Failed to export showcase 4D series: {e}");
                std::process::exit(1);
            }
            return Ok(());
        } else if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if (args[i] == "--test-script" || args[i] == "--automation") && i + 1 < args.len() {
            test_script_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--open" && i + 1 < args.len() {
            open_folder_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--config-dir" && i + 1 < args.len() {
            config_dir_override = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }

    let automation = match test_script_path {
        Some(ref p) => match AutomationRunner::from_file(p) {
            Ok(r) => Some(r),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        None => None,
    };
    let has_automation = automation.is_some();
    let exit_code_cell = Arc::new(AtomicI32::new(0));
    let exit_code_for_app = exit_code_cell.clone();

    let is_shot = screenshot_path.is_some() || has_automation;
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 900.0])
        .with_resizable(true)
        .with_min_inner_size([320.0, 240.0])
        .with_drag_and_drop(true)
        .with_title("Simple Seismic Viewer");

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

    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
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

    #[cfg(target_os = "macos")]
    if let Some(mtm) = objc2_foundation::MainThreadMarker::new() {
        objc2_app_kit::NSWindow::setAllowsAutomaticWindowTabbing(false, mtm);
    }

    let res = eframe::run_native(
        "Simple Seismic Viewer",
        options,
        Box::new(move |cc| {
            let mut app = GViewerApp::new(
                cc,
                screenshot_path,
                config_dir_override,
                automation,
                exit_code_for_app,
            );
            if let Some(dir) = open_folder_path {
                app.open_local_folder(dir);
            }
            Ok(Box::new(app))
        }),
    );

    if has_automation {
        let code = exit_code_cell.load(Ordering::SeqCst);
        if code != 0 {
            std::process::exit(code);
        }
    }
    res
}

#[cfg(all(test, unix))]
mod folder_symlink_tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn local_folder_discovery_follows_segy_and_zarr_symlinks() {
        let dir = std::env::temp_dir().join(format!("vp_folder_sym_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let proj_dir = dir.join("project");
        let ext_dir = dir.join("external");
        std::fs::create_dir_all(&proj_dir).unwrap();
        std::fs::create_dir_all(ext_dir.join("real_cube.zarr")).unwrap();
        std::fs::write(ext_dir.join("real_cube.zarr/zarr.json"), b"{}").unwrap();
        std::fs::write(ext_dir.join("real_data.sgy"), b"fake").unwrap();

        let segy_link = proj_dir.join("alias.sgy");
        let segy_noext_link = proj_dir.join("alias_noext");
        let zarr_link = proj_dir.join("linked_cube.zarr");
        symlink(ext_dir.join("real_data.sgy"), &segy_link).unwrap();
        symlink(ext_dir.join("real_data.sgy"), &segy_noext_link).unwrap();
        symlink(ext_dir.join("real_cube.zarr"), &zarr_link).unwrap();

        assert!(is_symlink_path(&segy_link));
        assert!(is_segy_file_or_link(&segy_link));
        assert!(is_segy_file_or_link(&segy_noext_link));
        assert!(!is_segy_file_or_link(&zarr_link));

        assert!(is_symlink_path(&zarr_link));
        assert!(is_zarr_or_mdio_dir(&zarr_link));
        assert!(!is_zarr_or_mdio_dir(&segy_link));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
