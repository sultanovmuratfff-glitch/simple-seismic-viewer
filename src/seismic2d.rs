use crate::dsp::{
    compute_clip_range, effective_display_range, map_amplitude_to_rgb, normalize_range, BlendMode, ClipMode,
    Colormap,
};
use crate::segy::{HeaderPlotField, Slice2D};
use eframe::egui::{self, Color32, ColorImage, FontId, Pos2, Rect, Stroke, TextureHandle, TextureOptions, Vec2};

#[derive(Clone, Copy)]
struct ChartTheme {
    canvas_bg: Color32,
    empty_rgb: [u8; 3],
    panel_bg: Color32,
    header_bg: Color32,
    border: Color32,
    tick: Color32,
    text: Color32,
    text_muted: Color32,
    grid: Color32,
    crosshair: Color32,
    pill_bg: Color32,
    pill_border: Color32,
    hdr_curve: Color32,
    wiggle_on_bg_stroke: Color32,
    wiggle_on_bg_fill: Color32,
}

impl ChartTheme {
    fn light() -> Self {
        Self {
            canvas_bg: Color32::WHITE,
            empty_rgb: [255, 255, 255],
            panel_bg: Color32::from_rgb(252, 252, 254),
            header_bg: Color32::from_rgb(250, 251, 253),
            border: Color32::from_rgb(205, 210, 220),
            tick: Color32::from_rgb(90, 96, 108),
            text: Color32::from_rgb(50, 56, 66),
            text_muted: Color32::from_rgb(110, 118, 130),
            grid: Color32::from_rgba_unmultiplied(180, 190, 205, 110),
            crosshair: Color32::from_rgba_unmultiplied(45, 50, 60, 175),
            pill_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 232),
            pill_border: Color32::from_rgb(214, 220, 230),
            hdr_curve: Color32::from_rgb(0, 76, 151),
            wiggle_on_bg_stroke: Color32::from_rgb(28, 32, 40),
            wiggle_on_bg_fill: Color32::from_rgba_unmultiplied(30, 35, 45, 150),
        }
    }
}

fn short_layer_title(name: &str, prefix: Option<&str>) -> String {
    let trimmed: String = name.chars().take(if prefix.is_some() { 8 } else { 10 }).collect();
    let body = if trimmed.is_empty() { "Amp".to_string() } else { trimmed };
    match prefix {
        Some(p) => format!("{p}: {body}"),
        None => body,
    }
}

#[derive(Clone, Copy)]
pub struct LayerRenderInput<'a> {
    pub name: &'a str,
    pub slice: &'a Slice2D,
    pub cmap: Colormap,
    pub show_color: bool,
    pub show_wiggle: bool,
    pub reversed_polarity: bool,
    pub gain: f32,
    pub clip_mode: ClipMode,
    pub clip_percentile: f32,
    pub clip_min: f32,
    pub clip_max: f32,
    pub layer_key: u64,
}

fn format_cb_val(v: f32) -> String {
    let av = v.abs();
    if av < 1e-12 {
        "0".to_string()
    } else if av >= 100_000.0 || av < 0.001 {
        format!("{v:.2e}")
    } else if av >= 100.0 {
        format!("{v:.0}")
    } else if av >= 1.0 {
        format!("{v:.2}")
    } else {
        format!("{v:.3}")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WiggleFill {
    None,
    Positive,
    Negative,
}

#[derive(Clone)]
pub struct Trace1DState {
    pub show_fft: bool,
    pub agc: bool,
    pub gagc: bool,
    pub agc_win_ms: f32,
    pub bandpass: bool,
    pub bp_freqs: [f32; 4],
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub spec_zoom_x: f32,
    pub spec_zoom_y: f32,
    pub spec_pan_x: f32,
    pub spec_pan_y: f32,
}

impl Default for Trace1DState {
    fn default() -> Self {
        Self {
            show_fft: true,
            agc: false,
            gagc: true,
            agc_win_ms: 200.0,
            bandpass: false,
            bp_freqs: [8.0, 15.0, 60.0, 80.0],
            zoom_x: 1.0,
            zoom_y: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            spec_zoom_x: 1.0,
            spec_zoom_y: 1.0,
            spec_pan_x: 0.0,
            spec_pan_y: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct Seismic2DState {
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub pan: Vec2,
    pub true_aspect_ratio: bool,
    pub show_colorbar: bool,
    pub eff_range: (f32, f32),
    pub show_color: bool,
    pub show_wiggle: bool,
    pub show_timelines: bool,
    pub wiggle_fill: WiggleFill,
    pub reversed_polarity: bool,
    pub header_plot_field: HeaderPlotField,
    pub show_header_plot: bool,
    pub ruler_active: bool,
    pub ruler_start: Option<(f32, f32)>, // (col_f, row_f)
    pub ruler_end: Option<(f32, f32)>,
    pub selected_col: Option<usize>,
    pub trace_1d: Trace1DState,
    pub blend_mode: BlendMode,
    pub blend_alpha: f32,
    pub blend_swipe_pos: f32,
    pub blend_swipe_vertical: bool,
    pub blend_checker_cells: usize,
    pub blend_interleave_traces: usize,
    pub blend_invert: bool,
    pub layer_eff_ranges: Vec<(f32, f32)>,
    pub tex: Option<TextureHandle>,
    pub tex_key: u64,
    pub overlay_tex: Option<TextureHandle>,
    pub overlay_tex_key: u64,
}

impl Default for Seismic2DState {
    fn default() -> Self {
        Self {
            zoom_x: 1.0,
            zoom_y: 1.0,
            pan: Vec2::ZERO,
            true_aspect_ratio: false,
            show_colorbar: true,
            eff_range: (-1.0, 1.0),
            show_color: true,
            show_wiggle: false,
            show_timelines: false,
            wiggle_fill: WiggleFill::Positive,
            reversed_polarity: false,
            header_plot_field: HeaderPlotField::Offset,
            show_header_plot: false,
            ruler_active: false,
            ruler_start: None,
            ruler_end: None,
            selected_col: None,
            trace_1d: Trace1DState::default(),
            blend_mode: BlendMode::Alpha,
            blend_alpha: 0.5,
            blend_swipe_pos: 0.5,
            blend_swipe_vertical: true,
            blend_checker_cells: 8,
            blend_interleave_traces: 10,
            blend_invert: false,
            layer_eff_ranges: Vec::new(),
            tex: None,
            tex_key: 0,
            overlay_tex: None,
            overlay_tex_key: 0,
        }
    }
}

impl Seismic2DState {
    pub fn reset_view(&mut self) {
        self.zoom_x = 1.0;
        self.zoom_y = 1.0;
        self.pan = Vec2::ZERO;
    }

    pub fn invalidate_texture(&mut self) {
        self.tex_key = self.tex_key.wrapping_add(1);
        self.overlay_tex_key = self.overlay_tex_key.wrapping_add(1);
    }
}

pub fn map_grid_index(idx: usize, src_len: usize, dst_len: usize) -> usize {
    if dst_len <= 1 {
        return 0;
    }
    if src_len == dst_len {
        return idx.min(dst_len - 1);
    }
    ((idx * dst_len) / src_len.max(1)).min(dst_len - 1)
}

pub fn blend_rgb_alpha(base: [u8; 3], over: [u8; 3], alpha: f32) -> [u8; 3] {
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    [
        ((base[0] as f32) * inv + (over[0] as f32) * a).round().clamp(0.0, 255.0) as u8,
        ((base[1] as f32) * inv + (over[1] as f32) * a).round().clamp(0.0, 255.0) as u8,
        ((base[2] as f32) * inv + (over[2] as f32) * a).round().clamp(0.0, 255.0) as u8,
    ]
}

pub fn checker_selects_overlay(
    c: usize,
    r: usize,
    cols: usize,
    rows: usize,
    cells: usize,
    invert: bool,
) -> bool {
    let n = cells.max(1);
    let cx = (c * n) / cols.max(1);
    let cy = (r * n) / rows.max(1);
    ((cx + cy) % 2 == 1) ^ invert
}

pub fn interleaved_selects_overlay(c: usize, block_traces: usize, invert: bool) -> bool {
    let blk = block_traces.max(1);
    ((c / blk) % 2 == 1) ^ invert
}

#[inline]
fn sample_layer_rgb(layer: &LayerRenderInput<'_>, c: usize, r: usize, lo: f32, hi: f32) -> [u8; 3] {
    let pol = if layer.reversed_polarity { -1.0 } else { 1.0 };
    let amp = layer
        .slice
        .data
        .get(c * layer.slice.rows + r)
        .copied()
        .unwrap_or(0.0);
    let norm = normalize_range(amp, lo, hi, layer.gain) * pol;
    map_amplitude_to_rgb(norm, layer.cmap)
}

fn build_layer_image(layer: &LayerRenderInput<'_>, lo: f32, hi: f32) -> ColorImage {
    let w = layer.slice.cols.max(1);
    let h = layer.slice.rows.max(1);
    let mut pixels = vec![Color32::WHITE; w * h];
    for c in 0..layer.slice.cols {
        for r in 0..layer.slice.rows {
            let rgb = sample_layer_rgb(layer, c, r, lo, hi);
            pixels[r * w + c] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        }
    }
    ColorImage { size: [w, h], pixels }
}

pub fn push_wiggle_fill_segment(
    mesh: &mut egui::Mesh,
    cx: f32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    positive: bool,
    color: Color32,
) {
    let d0 = if positive { x0 - cx } else { cx - x0 };
    let d1 = if positive { x1 - cx } else { cx - x1 };
    let eps = 0.05_f32;
    if d0 <= eps && d1 <= eps {
        return;
    }
    let vtx = |pos: Pos2| egui::epaint::Vertex {
        pos,
        uv: egui::epaint::WHITE_UV,
        color,
    };
    let base = mesh.vertices.len() as u32;
    if d0 > 0.0 && d1 > 0.0 {
        mesh.vertices.push(vtx(Pos2::new(cx, y0)));
        mesh.vertices.push(vtx(Pos2::new(x0, y0)));
        mesh.vertices.push(vtx(Pos2::new(x1, y1)));
        mesh.vertices.push(vtx(Pos2::new(cx, y1)));
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else if d0 <= 0.0 && d1 > eps {
        let denom = (x1 - x0).abs().max(1e-6);
        let t = ((cx - x0).abs() / denom).clamp(0.0, 1.0);
        let yz = y0 + t * (y1 - y0);
        mesh.vertices.push(vtx(Pos2::new(cx, yz)));
        mesh.vertices.push(vtx(Pos2::new(x1, y1)));
        mesh.vertices.push(vtx(Pos2::new(cx, y1)));
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
    } else if d0 > eps && d1 <= 0.0 {
        let denom = (x1 - x0).abs().max(1e-6);
        let t = ((x0 - cx).abs() / denom).clamp(0.0, 1.0);
        let yz = y0 + t * (y1 - y0);
        mesh.vertices.push(vtx(Pos2::new(cx, y0)));
        mesh.vertices.push(vtx(Pos2::new(x0, y0)));
        mesh.vertices.push(vtx(Pos2::new(cx, yz)));
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_wiggle_layer(
    painter: &egui::Painter,
    plot_rect: Rect,
    content_rect: Rect,
    layer: &LayerRenderInput<'_>,
    eff_range: (f32, f32),
    wiggle_fill: WiggleFill,
    stroke_color: Color32,
    fill_color: Color32,
    col_filter: Option<&dyn Fn(usize) -> bool>,
) {
    let slice = layer.slice;
    let n_rows = slice.rows;
    if slice.cols == 0 || n_rows <= 1 {
        return;
    }
    let trace_w = content_rect.width() / (slice.cols as f32);
    let step_col = if trace_w < 5.0 {
        ((5.0 / trace_w).ceil() as usize).max(1)
    } else {
        1
    };

    let total_h = content_rect.height().max(1.0);
    let r_start = (((plot_rect.top() - content_rect.top()) / total_h) * (n_rows - 1) as f32)
        .floor()
        .clamp(0.0, (n_rows - 1) as f32) as usize;
    let r_start = r_start.saturating_sub(1);
    let r_end = (((plot_rect.bottom() - content_rect.top()) / total_h) * (n_rows - 1) as f32)
        .ceil()
        .clamp(0.0, (n_rows - 1) as f32) as usize;
    let r_end = (r_end + 1).min(n_rows - 1);
    if r_end <= r_start {
        return;
    }

    let vis_rows = r_end - r_start + 1;
    let vis_top = plot_rect.top().max(content_rect.top());
    let vis_bot = plot_rect.bottom().min(content_rect.bottom());
    let vis_px_h = (vis_bot - vis_top).max(1.0);
    let step_row = ((vis_rows as f32) / (vis_px_h * 0.75)).floor().max(1.0) as usize;

    let pol = if layer.reversed_polarity { -1.0 } else { 1.0 };
    let amp_px = (trace_w * step_col as f32 * 0.85).min(24.0);
    let wiggle_stroke = Stroke::new(1.0_f32, stroke_color);
    let (eff_lo, eff_hi) = eff_range;
    let fill_pos = wiggle_fill == WiggleFill::Positive;
    let do_fill = wiggle_fill != WiggleFill::None;
    let mut fill_mesh = egui::Mesh::default();
    let row_denom = (n_rows - 1) as f32;

    for c in (0..slice.cols).step_by(step_col) {
        if let Some(pred) = col_filter {
            if !pred(c) {
                continue;
            }
        }
        let cx = content_rect.left() + ((c as f32 + 0.5) / slice.cols as f32) * content_rect.width();
        if cx < plot_rect.left() - 24.0 || cx > plot_rect.right() + 24.0 {
            continue;
        }
        let col_off = c * n_rows;
        let mut pts = Vec::with_capacity(vis_rows / step_row + 2);
        let mut prev_pt: Option<Pos2> = None;
        let mut r = r_start;
        loop {
            let pick_r = if step_row > 1 {
                let block_end = (r + step_row).min(r_end + 1);
                let mut best_r = r;
                let mut best_abs = -1.0_f32;
                for ri in r..block_end {
                    let av = slice.data[col_off + ri].abs();
                    if av > best_abs {
                        best_abs = av;
                        best_r = ri;
                    }
                }
                best_r
            } else {
                r
            };
            let y = content_rect.top() + (pick_r as f32 / row_denom) * total_h;
            let norm = normalize_range(slice.data[col_off + pick_r], eff_lo, eff_hi, layer.gain) * pol;
            let x = cx + norm.clamp(-1.5, 1.5) * amp_px;
            let cur = Pos2::new(x, y);
            pts.push(cur);
            if do_fill {
                if let Some(p0) = prev_pt {
                    push_wiggle_fill_segment(&mut fill_mesh, cx, p0.x, p0.y, cur.x, cur.y, fill_pos, fill_color);
                }
                prev_pt = Some(cur);
            }
            if r == r_end {
                break;
            }
            r = (r + step_row).min(r_end);
        }
        if pts.len() >= 2 {
            painter.add(egui::Shape::line(pts, wiggle_stroke));
        }
    }
    if !fill_mesh.indices.is_empty() {
        painter.add(egui::Shape::mesh(fill_mesh));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_single_colorbar_panel(
    ui: &mut egui::Ui,
    panel_rect: Rect,
    vol_name: &str,
    cmap: Colormap,
    reversed_polarity: bool,
    eff_range: (f32, f32),
    gain: f32,
) {
    let ct = ChartTheme::light();
    let cp = ui.painter_at(panel_rect);
    cp.rect_filled(panel_rect, 0.0, ct.header_bg);
    cp.line_segment(
        [
            Pos2::new(panel_rect.left(), panel_rect.top()),
            Pos2::new(panel_rect.left(), panel_rect.bottom()),
        ],
        Stroke::new(1.0_f32, ct.border),
    );
    let inner_cb = Rect::from_min_max(
        Pos2::new(panel_rect.left(), panel_rect.top() + 4.0),
        Pos2::new(panel_rect.right(), (panel_rect.bottom() - 4.0).max(panel_rect.top() + 40.0)),
    );
    let title = short_layer_title(vol_name, None);
    draw_colorbar_segment(&cp, inner_cb, &title, cmap, reversed_polarity, eff_range, gain, 64, 5, &ct);
}

#[allow(clippy::too_many_arguments)]
fn draw_colorbar_segment(
    cp: &egui::Painter,
    seg_rect: Rect,
    title: &str,
    cmap: Colormap,
    reversed_polarity: bool,
    eff_range: (f32, f32),
    gain: f32,
    steps: usize,
    tick_count: usize,
    ct: &ChartTheme,
) {
    cp.text(
        Pos2::new(seg_rect.center().x, seg_rect.top() + 8.0),
        egui::Align2::CENTER_CENTER,
        title,
        FontId::proportional(9.5),
        ct.text,
    );

    let bar_top = (seg_rect.top() + 18.0).min(seg_rect.bottom() - 20.0);
    let bar_bot = (seg_rect.bottom() - 8.0).max(bar_top + 14.0);
    let bar_rect = Rect::from_min_max(
        Pos2::new(seg_rect.left() + 7.0, bar_top),
        Pos2::new(seg_rect.left() + 20.0, bar_bot),
    );

    let pol = if reversed_polarity { -1.0 } else { 1.0 };
    let band_h = bar_rect.height() / steps.max(1) as f32;
    for si in 0..steps.max(1) {
        let f0 = si as f32 / steps.max(1) as f32;
        let f1 = (si + 1) as f32 / steps.max(1) as f32;
        let fm = 0.5 * (f0 + f1);
        let t_norm = (1.0 - 2.0 * fm) * pol;
        let rgb = map_amplitude_to_rgb(t_norm, cmap);
        let band_r = Rect::from_min_max(
            Pos2::new(bar_rect.left(), bar_rect.top() + si as f32 * band_h),
            Pos2::new(bar_rect.right(), bar_rect.top() + (si + 1) as f32 * band_h + 0.5),
        );
        cp.rect_filled(band_r, 0.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
    }
    cp.rect_stroke(bar_rect, 0.0, Stroke::new(1.0_f32, ct.tick));

    let (disp_lo, disp_hi) = effective_display_range(eff_range.0, eff_range.1, gain);
    let n_ticks = tick_count.max(2);
    for ti in 0..n_ticks {
        let frac = ti as f32 / (n_ticks - 1) as f32;
        let y = bar_rect.top() + frac * bar_rect.height();
        let val = disp_hi + (disp_lo - disp_hi) * frac;
        cp.line_segment(
            [Pos2::new(bar_rect.right(), y), Pos2::new(bar_rect.right() + 4.0, y)],
            Stroke::new(1.0_f32, ct.tick),
        );
        cp.text(
            Pos2::new(bar_rect.right() + 6.0, y.clamp(bar_rect.top() + 5.0, bar_rect.bottom() - 5.0)),
            egui::Align2::LEFT_CENTER,
            format_cb_val(val),
            FontId::monospace(9.0),
            ct.text,
        );
    }
}

/// Compute un-zoomed base offset and size inside `plot_rect`.
/// When `true_aspect_ratio` is enabled, fits `cols / rows` centered inside `plot_rect`.
pub fn compute_content_base_rect(
    plot_rect: Rect,
    cols: usize,
    rows: usize,
    true_aspect_ratio: bool,
) -> (Vec2, Vec2) {
    let avail_w = plot_rect.width().max(1.0);
    let avail_h = plot_rect.height().max(1.0);
    if !true_aspect_ratio {
        return (Vec2::ZERO, Vec2::new(avail_w, avail_h));
    }
    let aspect = ((cols.max(1) as f32) / (rows.max(1) as f32)).clamp(0.01, 100.0);
    let plot_aspect = avail_w / avail_h;
    let (w, h) = if plot_aspect > aspect {
        (avail_h * aspect, avail_h)
    } else {
        (avail_w, avail_w / aspect)
    };
    let off = Vec2::new(0.5 * (avail_w - w), 0.5 * (avail_h - h));
    (off, Vec2::new(w, h))
}

#[allow(clippy::too_many_arguments)]
pub fn render_seismic_2d(
    ui: &mut egui::Ui,
    pane_id: usize,
    rect: Rect,
    layers: &[LayerRenderInput<'_>],
    state: &mut Seismic2DState,
    composite_key: u64,
) -> bool {
    let ct = ChartTheme::light();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, ct.canvas_bg);
    if layers.is_empty() {
        return false;
    }

    let base = &layers[0];
    let slice = base.slice;
    let multi = layers.len() >= 2;

    let header_h = if state.show_header_plot { 32.0 } else { 0.0 };
    let top_axis_h = 22.0;
    let left_axis_w = 42.0;
    let colorbar_w = if state.show_colorbar && rect.width() > 240.0 { 74.0 } else { 0.0 };
    let plot_right = (rect.right() - colorbar_w).max(rect.left() + left_axis_w + 20.0);

    let plot_rect = Rect::from_min_max(
        Pos2::new(rect.left() + left_axis_w, rect.top() + header_h + top_axis_h),
        Pos2::new(plot_right, rect.bottom()),
    );
    let hdr_rect = Rect::from_min_max(
        Pos2::new(rect.left() + left_axis_w, rect.top()),
        Pos2::new(plot_right, rect.top() + header_h),
    );
    let top_axis_rect = Rect::from_min_max(
        Pos2::new(rect.left() + left_axis_w, rect.top() + header_h),
        Pos2::new(plot_right, rect.top() + header_h + top_axis_h),
    );
    let left_axis_rect = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + header_h + top_axis_h),
        Pos2::new(rect.left() + left_axis_w, rect.bottom()),
    );

    // Build/update texture(s) & cached percentile/manual clip ranges
    if multi && state.blend_mode == BlendMode::SwipeCurtain {
        let l0 = &layers[0];
        let l1 = &layers[1];
        if state.layer_eff_ranges.len() < 2 {
            state.layer_eff_ranges.resize(2, (-1.0, 1.0));
        }
        if state.tex.is_none() || state.tex_key != l0.layer_key {
            let (lo0, hi0) = compute_clip_range(&l0.slice.data, l0.clip_mode, l0.clip_percentile, l0.clip_min, l0.clip_max);
            state.layer_eff_ranges[0] = (lo0, hi0);
            state.eff_range = (lo0, hi0);
            let img0 = build_layer_image(l0, lo0, hi0);
            let tex0 = ui.ctx().load_texture(format!("seismic_2d_slice_{pane_id}"), img0, TextureOptions::LINEAR);
            state.tex = Some(tex0);
            state.tex_key = l0.layer_key;
        }
        if state.overlay_tex.is_none() || state.overlay_tex_key != l1.layer_key {
            let (lo1, hi1) = compute_clip_range(&l1.slice.data, l1.clip_mode, l1.clip_percentile, l1.clip_min, l1.clip_max);
            state.layer_eff_ranges[1] = (lo1, hi1);
            let img1 = build_layer_image(l1, lo1, hi1);
            let tex1 = ui.ctx().load_texture(format!("seismic_2d_overlay_{pane_id}"), img1, TextureOptions::LINEAR);
            state.overlay_tex = Some(tex1);
            state.overlay_tex_key = l1.layer_key;
        }
    } else if state.tex.is_none() || state.tex_key != composite_key {
        let mut ranges = Vec::with_capacity(layers.len());
        for layer in layers {
            ranges.push(compute_clip_range(
                &layer.slice.data,
                layer.clip_mode,
                layer.clip_percentile,
                layer.clip_min,
                layer.clip_max,
            ));
        }
        state.eff_range = ranges[0];
        state.layer_eff_ranges = ranges;

        let w = slice.cols.max(1);
        let h = slice.rows.max(1);
        let mut pixels = vec![ct.canvas_bg; w * h];
        let (lo0, hi0) = state.layer_eff_ranges[0];

        if !multi || state.blend_mode == BlendMode::WiggleOverColor {
            for c in 0..slice.cols {
                for r in 0..slice.rows {
                    let rgb = if base.show_color {
                        sample_layer_rgb(base, c, r, lo0, hi0)
                    } else {
                        ct.empty_rgb
                    };
                    pixels[r * w + c] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                }
            }
        } else {
            let l1 = &layers[1];
            let (lo1, hi1) = state.layer_eff_ranges[1];
            match state.blend_mode {
                BlendMode::Alpha => {
                    for c in 0..slice.cols {
                        for r in 0..slice.rows {
                            let mut px = if base.show_color {
                                sample_layer_rgb(base, c, r, lo0, hi0)
                            } else {
                                ct.empty_rgb
                            };
                            for (k, lk) in layers.iter().enumerate().skip(1) {
                                if !lk.show_color {
                                    continue;
                                }
                                let ck = map_grid_index(c, w, lk.slice.cols);
                                let rk = map_grid_index(r, h, lk.slice.rows);
                                let (lok, hik) = state.layer_eff_ranges[k];
                                let rgb_k = sample_layer_rgb(lk, ck, rk, lok, hik);
                                px = blend_rgb_alpha(px, rgb_k, state.blend_alpha);
                            }
                            pixels[r * w + c] = Color32::from_rgb(px[0], px[1], px[2]);
                        }
                    }
                }
                BlendMode::Checkerboard => {
                    for c in 0..slice.cols {
                        for r in 0..slice.rows {
                            let use_over = checker_selects_overlay(
                                c,
                                r,
                                w,
                                h,
                                state.blend_checker_cells,
                                state.blend_invert,
                            );
                            let rgb = if use_over {
                                if l1.show_color {
                                    let c1 = map_grid_index(c, w, l1.slice.cols);
                                    let r1 = map_grid_index(r, h, l1.slice.rows);
                                    sample_layer_rgb(l1, c1, r1, lo1, hi1)
                                } else {
                                    ct.empty_rgb
                                }
                            } else if base.show_color {
                                sample_layer_rgb(base, c, r, lo0, hi0)
                            } else {
                                ct.empty_rgb
                            };
                            pixels[r * w + c] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        }
                    }
                }
                BlendMode::Interleaved => {
                    for c in 0..slice.cols {
                        let use_over = interleaved_selects_overlay(
                            c,
                            state.blend_interleave_traces,
                            state.blend_invert,
                        );
                        if use_over {
                            let c1 = map_grid_index(c, w, l1.slice.cols);
                            for r in 0..slice.rows {
                                let rgb = if l1.show_color {
                                    let r1 = map_grid_index(r, h, l1.slice.rows);
                                    sample_layer_rgb(l1, c1, r1, lo1, hi1)
                                } else {
                                    ct.empty_rgb
                                };
                                pixels[r * w + c] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            }
                        } else {
                            for r in 0..slice.rows {
                                let rgb = if base.show_color {
                                    sample_layer_rgb(base, c, r, lo0, hi0)
                                } else {
                                    ct.empty_rgb
                                };
                                pixels[r * w + c] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            }
                        }
                    }
                }
                BlendMode::WiggleOverColor | BlendMode::SwipeCurtain => unreachable!(),
            }
        }
        let img = ColorImage { size: [w, h], pixels };
        let tex = ui.ctx().load_texture(format!("seismic_2d_slice_{pane_id}"), img, TextureOptions::LINEAR);
        state.tex = Some(tex);
        state.tex_key = composite_key;
    }

    let (base_offset, base_size) = compute_content_base_rect(
        plot_rect,
        slice.cols,
        slice.rows,
        state.true_aspect_ratio,
    );
    if state.true_aspect_ratio && (state.zoom_x - state.zoom_y).abs() > 1e-4 {
        state.zoom_y = state.zoom_x;
    }

    // Handle interaction (zoom, pan, ruler, trace selection, swipe curtain drag)
    let mut view_changed = false;
    let resp = ui.interact(plot_rect, ui.id().with(("seismic_2d_plot", pane_id)), egui::Sense::click_and_drag());

    let curtain_pos = state.blend_swipe_pos.clamp(0.02, 0.98);
    let mut curtain_active = false;
    let mut curtain_hovered = false;
    if multi && state.blend_mode == BlendMode::SwipeCurtain {
        let hit_rect = if state.blend_swipe_vertical {
            let sx = plot_rect.left() + curtain_pos * plot_rect.width();
            Rect::from_min_max(Pos2::new(sx - 8.0, plot_rect.top()), Pos2::new(sx + 8.0, plot_rect.bottom()))
        } else {
            let sy = plot_rect.top() + curtain_pos * plot_rect.height();
            Rect::from_min_max(Pos2::new(plot_rect.left(), sy - 8.0), Pos2::new(plot_rect.right(), sy + 8.0))
        };
        let curtain_resp = ui.interact(
            hit_rect,
            ui.id().with(("seismic_2d_curtain", pane_id)),
            egui::Sense::drag(),
        );
        curtain_hovered = curtain_resp.hovered() || curtain_resp.dragged();
        if curtain_hovered {
            ui.ctx().set_cursor_icon(if state.blend_swipe_vertical {
                egui::CursorIcon::ResizeHorizontal
            } else {
                egui::CursorIcon::ResizeVertical
            });
        }
        if curtain_resp.dragged() {
            curtain_active = true;
            if let Some(pos) = curtain_resp.interact_pointer_pos() {
                state.blend_swipe_pos = if state.blend_swipe_vertical {
                    ((pos.x - plot_rect.left()) / plot_rect.width().max(1.0)).clamp(0.02, 0.98)
                } else {
                    ((pos.y - plot_rect.top()) / plot_rect.height().max(1.0)).clamp(0.02, 0.98)
                };
            }
        }
    }

    if !curtain_active {
        if state.ruler_active {
            if resp.drag_started() || resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let org = plot_rect.min + base_offset + state.pan;
                    let u = ((pos.x - org.x) / (base_size.x * state.zoom_x).max(1.0)).clamp(0.0, 1.0);
                    let v = ((pos.y - org.y) / (base_size.y * state.zoom_y).max(1.0)).clamp(0.0, 1.0);
                    let pt = (u * slice.cols.saturating_sub(1) as f32, v * slice.rows.saturating_sub(1) as f32);
                    state.ruler_start = Some(pt);
                    state.ruler_end = Some(pt);
                }
            } else if resp.dragged() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let org = plot_rect.min + base_offset + state.pan;
                    let u = ((pos.x - org.x) / (base_size.x * state.zoom_x).max(1.0)).clamp(0.0, 1.0);
                    let v = ((pos.y - org.y) / (base_size.y * state.zoom_y).max(1.0)).clamp(0.0, 1.0);
                    state.ruler_end = Some((u * slice.cols.saturating_sub(1) as f32, v * slice.rows.saturating_sub(1) as f32));
                }
            }
        } else {
            if resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let org = plot_rect.min + base_offset + state.pan;
                    let u = ((pos.x - org.x) / (base_size.x * state.zoom_x).max(1.0)).clamp(0.0, 1.0);
                    let col = ((u * slice.cols.saturating_sub(1) as f32).round() as usize).min(slice.cols.saturating_sub(1));
                    if state.selected_col == Some(col) {
                        state.selected_col = None;
                    } else {
                        state.selected_col = Some(col);
                    }
                }
            }
            if resp.dragged() {
                state.pan += resp.drag_delta();
                view_changed = true;
            }
        }
    }

    if resp.hovered() {
        let (scroll, zoom_d, mods) = ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.modifiers));
        if (zoom_d - 1.0).abs() > 0.001 {
            if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                let rel = pointer - (plot_rect.min + base_offset) - state.pan;
                let old_zx = state.zoom_x;
                let old_zy = state.zoom_y;
                state.zoom_x = (state.zoom_x * zoom_d).clamp(0.05, 1000.0);
                state.zoom_y = if state.true_aspect_ratio {
                    state.zoom_x
                } else {
                    (state.zoom_y * zoom_d).clamp(0.05, 1000.0)
                };
                state.pan.x -= rel.x * (state.zoom_x / old_zx - 1.0);
                state.pan.y -= rel.y * (state.zoom_y / old_zy - 1.0);
                view_changed = true;
            }
        }
        if scroll != Vec2::ZERO {
            if mods.shift {
                let d = scroll.y + scroll.x;
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let rel = pointer - (plot_rect.min + base_offset) - state.pan;
                    let old_zx = state.zoom_x;
                    let old_zy = state.zoom_y;
                    state.zoom_x = (state.zoom_x * (1.0 + d * 0.003)).clamp(0.05, 1000.0);
                    state.pan.x -= rel.x * (state.zoom_x / old_zx - 1.0);
                    if state.true_aspect_ratio {
                        state.zoom_y = state.zoom_x;
                        state.pan.y -= rel.y * (state.zoom_y / old_zy - 1.0);
                    }
                    view_changed = true;
                }
            } else if mods.alt || mods.command {
                let d = scroll.y + scroll.x;
                if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                    let rel = pointer - (plot_rect.min + base_offset) - state.pan;
                    let old_zx = state.zoom_x;
                    let old_zy = state.zoom_y;
                    state.zoom_y = (state.zoom_y * (1.0 + d * 0.003)).clamp(0.05, 1000.0);
                    state.pan.y -= rel.y * (state.zoom_y / old_zy - 1.0);
                    if state.true_aspect_ratio {
                        state.zoom_x = state.zoom_y;
                        state.pan.x -= rel.x * (state.zoom_x / old_zx - 1.0);
                    }
                    view_changed = true;
                }
            } else {
                state.pan += scroll;
                view_changed = true;
            }
        }
    }

    // Dragging on top trace axis stretches horizontally (width); dragging on left time axis stretches vertically (length)
    let top_axis_resp = ui.interact(top_axis_rect, ui.id().with(("seismic_2d_top_ax", pane_id)), egui::Sense::drag());
    if top_axis_resp.hovered() || top_axis_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if top_axis_resp.dragged() {
        let dx = top_axis_resp.drag_delta().x;
        if dx.abs() > 0.0 {
            state.zoom_x = (state.zoom_x * (1.0 + dx * 0.006)).clamp(0.05, 1000.0);
            if state.true_aspect_ratio {
                state.zoom_y = state.zoom_x;
            }
            view_changed = true;
        }
    }
    let left_axis_resp = ui.interact(left_axis_rect, ui.id().with(("seismic_2d_left_ax", pane_id)), egui::Sense::drag());
    if left_axis_resp.hovered() || left_axis_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if left_axis_resp.dragged() {
        let dy = left_axis_resp.drag_delta().y;
        if dy.abs() > 0.0 {
            state.zoom_y = (state.zoom_y * (1.0 + dy * 0.006)).clamp(0.05, 1000.0);
            if state.true_aspect_ratio {
                state.zoom_x = state.zoom_y;
            }
            view_changed = true;
        }
    }

    let content_rect = Rect::from_min_size(
        plot_rect.min + base_offset + state.pan,
        Vec2::new(base_size.x * state.zoom_x, base_size.y * state.zoom_y),
    );

    // Draw seismic color image & wiggle overlays
    let plot_painter = ui.painter_at(plot_rect);
    let any_color = layers.iter().any(|l| l.show_color);
    let range0 = state.layer_eff_ranges.first().copied().unwrap_or(state.eff_range);
    let range1 = state.layer_eff_ranges.get(1).copied().unwrap_or(range0);

    if multi && state.blend_mode == BlendMode::SwipeCurtain {
        let (rect_a, rect_b) = if state.blend_swipe_vertical {
            let sx = plot_rect.left() + curtain_pos * plot_rect.width();
            (
                Rect::from_min_max(plot_rect.min, Pos2::new(sx, plot_rect.bottom())),
                Rect::from_min_max(Pos2::new(sx, plot_rect.top()), plot_rect.max),
            )
        } else {
            let sy = plot_rect.top() + curtain_pos * plot_rect.height();
            (
                Rect::from_min_max(plot_rect.min, Pos2::new(plot_rect.right(), sy)),
                Rect::from_min_max(Pos2::new(plot_rect.left(), sy), plot_rect.max),
            )
        };
        let (layer_a, tex_a, r_a, tag_a, layer_b, tex_b, r_b, tag_b) = if state.blend_invert {
            (&layers[1], &state.overlay_tex, range1, "B", &layers[0], &state.tex, range0, "A")
        } else {
            (&layers[0], &state.tex, range0, "A", &layers[1], &state.overlay_tex, range1, "B")
        };

        let pa = ui.painter_at(rect_a);
        if layer_a.show_color {
            if let Some(tex) = tex_a {
                pa.image(tex.id(), content_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
        } else {
            pa.rect_filled(rect_a, 0.0, ct.canvas_bg);
        }
        if layer_a.show_wiggle {
            let (ws, wf) = if layer_a.show_color {
                (Color32::from_rgb(20, 24, 32), Color32::from_rgba_unmultiplied(20, 24, 32, 150))
            } else {
                (ct.wiggle_on_bg_stroke, ct.wiggle_on_bg_fill)
            };
            draw_wiggle_layer(&pa, rect_a, content_rect, layer_a, r_a, state.wiggle_fill, ws, wf, None);
        }

        let pb = ui.painter_at(rect_b);
        if layer_b.show_color {
            if let Some(tex) = tex_b {
                pb.image(tex.id(), content_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
        } else {
            pb.rect_filled(rect_b, 0.0, ct.canvas_bg);
        }
        if layer_b.show_wiggle {
            let (ws, wf) = if layer_b.show_color {
                (Color32::from_rgb(20, 24, 32), Color32::from_rgba_unmultiplied(20, 24, 32, 150))
            } else {
                (ct.wiggle_on_bg_stroke, ct.wiggle_on_bg_fill)
            };
            draw_wiggle_layer(&pb, rect_b, content_rect, layer_b, r_b, state.wiggle_fill, ws, wf, None);
        }

        // Swipe curtain divider line, vector handle pill & side labels
        let line_pts = if state.blend_swipe_vertical {
            let sx = rect_a.right();
            [Pos2::new(sx, plot_rect.top()), Pos2::new(sx, plot_rect.bottom())]
        } else {
            let sy = rect_a.bottom();
            [Pos2::new(plot_rect.left(), sy), Pos2::new(plot_rect.right(), sy)]
        };
        plot_painter.line_segment(line_pts, Stroke::new(3.5_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 210)));
        plot_painter.line_segment(
            line_pts,
            Stroke::new(
                1.75_f32,
                if curtain_hovered {
                    Color32::from_rgb(0, 102, 204)
                } else {
                    Color32::from_rgb(25, 30, 38)
                },
            ),
        );
        let mid = Pos2::new(0.5 * (line_pts[0].x + line_pts[1].x), 0.5 * (line_pts[0].y + line_pts[1].y));
        let pill_sz = if state.blend_swipe_vertical { Vec2::new(18.0, 26.0) } else { Vec2::new(26.0, 18.0) };
        let handle_r = Rect::from_center_size(mid, pill_sz);
        plot_painter.rect(
            handle_r,
            4.0,
            if curtain_hovered {
                Color32::from_rgb(0, 102, 204)
            } else {
                Color32::from_rgb(35, 42, 54)
            },
            Stroke::new(1.0_f32, Color32::WHITE),
        );
        let hc = handle_r.center();
        if state.blend_swipe_vertical {
            plot_painter.add(egui::Shape::convex_polygon(
                vec![hc + Vec2::new(-5.5, 0.0), hc + Vec2::new(-1.5, -3.5), hc + Vec2::new(-1.5, 3.5)],
                Color32::WHITE,
                Stroke::NONE,
            ));
            plot_painter.add(egui::Shape::convex_polygon(
                vec![hc + Vec2::new(5.5, 0.0), hc + Vec2::new(1.5, -3.5), hc + Vec2::new(1.5, 3.5)],
                Color32::WHITE,
                Stroke::NONE,
            ));
        } else {
            plot_painter.add(egui::Shape::convex_polygon(
                vec![hc + Vec2::new(0.0, -5.5), hc + Vec2::new(-3.5, -1.5), hc + Vec2::new(3.5, -1.5)],
                Color32::WHITE,
                Stroke::NONE,
            ));
            plot_painter.add(egui::Shape::convex_polygon(
                vec![hc + Vec2::new(0.0, 5.5), hc + Vec2::new(-3.5, 1.5), hc + Vec2::new(3.5, 1.5)],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }

        let tag_a_pos = rect_a.min + Vec2::new(8.0, 6.0);
        if rect_a.width() > 60.0 && rect_a.height() > 28.0 {
            let g_a = plot_painter.layout_no_wrap(
                format!("{tag_a}: {}", layer_a.name),
                FontId::proportional(10.0),
                Color32::WHITE,
            );
            let bg_a = Rect::from_min_size(tag_a_pos, g_a.size() + Vec2::new(8.0, 4.0));
            plot_painter.rect_filled(bg_a, 3.0, Color32::from_rgba_unmultiplied(20, 24, 32, 185));
            plot_painter.galley(bg_a.min + Vec2::new(4.0, 2.0), g_a, Color32::WHITE);
        }
        let tag_b_text = format!("{tag_b}: {}", layer_b.name);
        if rect_b.width() > 60.0 && rect_b.height() > 28.0 {
            let g_b = plot_painter.layout_no_wrap(tag_b_text, FontId::proportional(10.0), Color32::WHITE);
            let bg_b = Rect::from_min_size(
                Pos2::new(rect_b.right() - g_b.size().x - 16.0, rect_b.top() + 6.0),
                g_b.size() + Vec2::new(8.0, 4.0),
            );
            plot_painter.rect_filled(bg_b, 3.0, Color32::from_rgba_unmultiplied(20, 24, 32, 185));
            plot_painter.galley(bg_b.min + Vec2::new(4.0, 2.0), g_b, Color32::WHITE);
        }
    } else if multi && state.blend_mode == BlendMode::WiggleOverColor {
        if base.show_color {
            if let Some(tex) = &state.tex {
                plot_painter.image(
                    tex.id(),
                    content_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        } else {
            plot_painter.rect_filled(plot_rect, 0.0, ct.canvas_bg);
        }
        if base.show_wiggle {
            draw_wiggle_layer(
                &plot_painter,
                plot_rect,
                content_rect,
                base,
                range0,
                state.wiggle_fill,
                Color32::from_rgb(90, 96, 108),
                Color32::from_rgba_unmultiplied(90, 96, 108, 95),
                None,
            );
        }
        let (over_ws, over_wf) = if base.show_color {
            (Color32::from_rgb(18, 22, 30), Color32::from_rgba_unmultiplied(20, 25, 35, 165))
        } else {
            (ct.wiggle_on_bg_stroke, ct.wiggle_on_bg_fill)
        };
        for (k, lk) in layers.iter().enumerate().skip(1) {
            let rk = state.layer_eff_ranges.get(k).copied().unwrap_or(range1);
            draw_wiggle_layer(
                &plot_painter,
                plot_rect,
                content_rect,
                lk,
                rk,
                state.wiggle_fill,
                over_ws,
                over_wf,
                None,
            );
        }
    } else {
        if any_color {
            if let Some(tex) = &state.tex {
                plot_painter.image(
                    tex.id(),
                    content_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        } else {
            plot_painter.rect_filled(plot_rect, 0.0, ct.canvas_bg);
        }

        if multi && state.blend_mode == BlendMode::Interleaved {
            let blk = state.blend_interleave_traces;
            let inv = state.blend_invert;
            if base.show_wiggle {
                let (ws, wf) = if base.show_color {
                    (Color32::from_rgb(20, 24, 32), Color32::from_rgba_unmultiplied(20, 24, 32, 150))
                } else {
                    (ct.wiggle_on_bg_stroke, ct.wiggle_on_bg_fill)
                };
                let pred = |c: usize| !interleaved_selects_overlay(c, blk, inv);
                draw_wiggle_layer(&plot_painter, plot_rect, content_rect, base, range0, state.wiggle_fill, ws, wf, Some(&pred));
            }
            let l1 = &layers[1];
            if l1.show_wiggle {
                let dst_cols = l1.slice.cols;
                let src_cols = base.slice.cols;
                let pred = |c1: usize| {
                    let c_base = map_grid_index(c1, dst_cols, src_cols);
                    interleaved_selects_overlay(c_base, blk, inv)
                };
                draw_wiggle_layer(
                    &plot_painter,
                    plot_rect,
                    content_rect,
                    l1,
                    range1,
                    state.wiggle_fill,
                    Color32::from_rgb(15, 70, 160),
                    Color32::from_rgba_unmultiplied(15, 70, 160, 140),
                    Some(&pred),
                );
            }
        } else {
            for (k, lk) in layers.iter().enumerate() {
                if !lk.show_wiggle {
                    continue;
                }
                let rk = state.layer_eff_ranges.get(k).copied().unwrap_or(range0);
                let (sc, fc) = if k == 0 {
                    if any_color {
                        (Color32::from_rgb(20, 24, 32), Color32::from_rgba_unmultiplied(20, 24, 32, 150))
                    } else {
                        (ct.wiggle_on_bg_stroke, ct.wiggle_on_bg_fill)
                    }
                } else {
                    (Color32::from_rgb(15, 70, 160), Color32::from_rgba_unmultiplied(15, 70, 160, 130))
                };
                draw_wiggle_layer(&plot_painter, plot_rect, content_rect, lk, rk, state.wiggle_fill, sc, fc, None);
            }
        }
    }

    // Optional horizontal timelines
    if state.show_timelines && slice.rows > 1 {
        let grid_stroke = Stroke::new(1.0_f32, ct.grid);
        let total_ms = (slice.rows - 1) as f32 * slice.row_step_ms;
        let step_ms = if total_ms > 400.0 { 50.0 } else { 25.0 };
        let mut t = 0.0f32;
        while t <= total_ms {
            let v = t / total_ms.max(1.0);
            let y = content_rect.top() + v * content_rect.height();
            if y >= plot_rect.top() && y <= plot_rect.bottom() {
                plot_painter.line_segment([Pos2::new(plot_rect.left(), y), Pos2::new(plot_rect.right(), y)], grid_stroke);
            }
            t += step_ms;
        }
    }

    // Draw Trace Header Plot above the seismic section
    if state.show_header_plot && !slice.headers.is_empty() {
        let hp = ui.painter_at(hdr_rect);
        hp.rect_filled(hdr_rect, 0.0, ct.header_bg);
        hp.line_segment(
            [Pos2::new(hdr_rect.left(), hdr_rect.bottom()), Pos2::new(hdr_rect.right(), hdr_rect.bottom())],
            Stroke::new(1.0_f32, ct.border),
        );

        let vals: Vec<f32> = slice
            .headers
            .iter()
            .map(|h| match state.header_plot_field {
                HeaderPlotField::Offset => h.offset as f32,
                HeaderPlotField::CdpX => h.cdp_x as f32,
                HeaderPlotField::Elevation => h.receiver_elev as f32,
                HeaderPlotField::InlineOrXline => {
                    if slice.col_axis_title == "Inline" {
                        h.inline_no as f32
                    } else {
                        h.crossline_no as f32
                    }
                }
                HeaderPlotField::TraceId => h.trace_seq_line as f32,
            })
            .collect();

        let mn = vals.iter().copied().fold(f32::INFINITY, f32::min);
        let mx = vals.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span = (mx - mn).abs().max(1e-5);

        let mut line_pts = Vec::with_capacity(vals.len());
        for (c, &v) in vals.iter().enumerate() {
            let x = content_rect.left() + ((c as f32 + 0.5) / slice.cols.max(1) as f32) * content_rect.width();
            let norm = (v - mn) / span;
            let y = hdr_rect.bottom() - 5.0 - norm * (hdr_rect.height() - 20.0);
            line_pts.push(Pos2::new(x, y));
        }
        if line_pts.len() >= 2 {
            hp.add(egui::Shape::line(line_pts, Stroke::new(1.4_f32, ct.hdr_curve)));
        }
        hp.text(
            Pos2::new(hdr_rect.left() + 6.0, hdr_rect.top() + 2.0),
            egui::Align2::LEFT_TOP,
            format!("{} [{:.0}..{:.0}]", state.header_plot_field.label(), mn, mx),
            FontId::proportional(10.0),
            ct.text_muted,
        );
    }

    // Top trace axis
    {
        let ap = ui.painter_at(top_axis_rect);
        ap.rect_filled(top_axis_rect, 0.0, ct.panel_bg);
        ap.line_segment(
            [Pos2::new(top_axis_rect.left(), top_axis_rect.bottom()), Pos2::new(top_axis_rect.right(), top_axis_rect.bottom())],
            Stroke::new(1.0_f32, ct.border),
        );
        let px_per_col = content_rect.width() / slice.cols.max(1) as f32;
        let min_step_cols = (48.0 / px_per_col.max(1e-4)).ceil() as usize;
        let nice_col_steps = [1usize, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 5000];
        let tick_step = nice_col_steps
            .iter()
            .copied()
            .find(|&s| s >= min_step_cols)
            .unwrap_or(min_step_cols.max(1));
        for c in (0..slice.cols).step_by(tick_step) {
            let x = content_rect.left() + ((c as f32 + 0.5) / slice.cols.max(1) as f32) * content_rect.width();
            if x >= top_axis_rect.left() && x <= top_axis_rect.right() {
                ap.line_segment(
                    [Pos2::new(x, top_axis_rect.bottom() - 6.0), Pos2::new(x, top_axis_rect.bottom())],
                    Stroke::new(1.0_f32, ct.tick),
                );
                let lbl = slice.col_labels.get(c).copied().unwrap_or(c as i32 + 1);
                ap.text(
                    Pos2::new(x + 3.0, top_axis_rect.bottom() - 16.0),
                    egui::Align2::LEFT_TOP,
                    format!("{lbl}"),
                    FontId::proportional(10.5),
                    ct.text,
                );
            }
        }
        let corner_rect = Rect::from_min_size(
            Pos2::new(rect.left(), top_axis_rect.top()),
            Vec2::new(left_axis_w, top_axis_h),
        );
        painter.rect_filled(corner_rect, 0.0, ct.panel_bg);
        painter.text(
            corner_rect.center(),
            egui::Align2::CENTER_CENTER,
            &slice.col_axis_title,
            FontId::proportional(9.5),
            ct.text_muted,
        );
    }

    // Left time/row axis
    {
        let lp = ui.painter_at(left_axis_rect);
        lp.rect_filled(left_axis_rect, 0.0, ct.panel_bg);
        lp.line_segment(
            [Pos2::new(left_axis_rect.right(), left_axis_rect.top()), Pos2::new(left_axis_rect.right(), left_axis_rect.bottom())],
            Stroke::new(1.0_f32, ct.border),
        );
        let total_span = (slice.rows.saturating_sub(1) as f32) * slice.row_step_ms;
        let px_per_ms = content_rect.height() / total_span.max(1.0);
        let min_step_ms = 26.0 / px_per_ms.max(1e-5);
        let nice_ms_steps = [1.0f32, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0, 5000.0];
        let step = nice_ms_steps
            .iter()
            .copied()
            .find(|&s| s >= min_step_ms)
            .unwrap_or(min_step_ms.ceil().max(1.0));
        let mut val = 0.0f32;
        while val <= total_span + 0.01 {
            let v = val / total_span.max(1.0);
            let y = content_rect.top() + v * content_rect.height();
            if y >= left_axis_rect.top() && y <= left_axis_rect.bottom() {
                lp.line_segment(
                    [Pos2::new(left_axis_rect.right() - 6.0, y), Pos2::new(left_axis_rect.right(), y)],
                    Stroke::new(1.0_f32, ct.tick),
                );
                let text_y = y.clamp(left_axis_rect.top() + 8.0, left_axis_rect.bottom() - 8.0);
                lp.text(
                    Pos2::new(left_axis_rect.right() - 9.0, text_y),
                    egui::Align2::RIGHT_CENTER,
                    format!("{:.0}", slice.row_start_ms + val),
                    FontId::proportional(10.5),
                    ct.text,
                );
            }
            val += step;
        }
    }

    // Measurement Ruler overlay
    if let (Some((c0, r0)), Some((c1, r1))) = (state.ruler_start, state.ruler_end) {
        let p0 = Pos2::new(
            content_rect.left() + (c0 / slice.cols.saturating_sub(1).max(1) as f32) * content_rect.width(),
            content_rect.top() + (r0 / slice.rows.saturating_sub(1).max(1) as f32) * content_rect.height(),
        );
        let p1 = Pos2::new(
            content_rect.left() + (c1 / slice.cols.saturating_sub(1).max(1) as f32) * content_rect.width(),
            content_rect.top() + (r1 / slice.rows.saturating_sub(1).max(1) as f32) * content_rect.height(),
        );
        let r_stroke = Stroke::new(2.0_f32, Color32::from_rgb(235, 105, 30));
        plot_painter.line_segment([p0, p1], r_stroke);
        plot_painter.circle_filled(p0, 3.5, Color32::from_rgb(235, 105, 30));
        plot_painter.circle_filled(p1, 3.5, Color32::from_rgb(235, 105, 30));

        let dt = (r1 - r0) * slice.row_step_ms;
        let d_tr = (c1 - c0).abs();
        let d_dist = d_tr * 25.0; // nominal 25m bin spacing
        let v_app = if dt.abs() > 0.1 { (d_dist / (dt.abs() / 1000.0)).round() } else { 0.0 };
        let label = format!("ΔZ: {:.1}  |  ΔTrc: {:.1}  |  V_app: {:.0} m/s", dt, d_tr, v_app);
        let mid = Pos2::new(0.5 * (p0.x + p1.x), 0.5 * (p0.y + p1.y) - 14.0);
        let g = plot_painter.layout_no_wrap(label, FontId::proportional(11.0), Color32::from_rgb(35, 40, 50));
        let bg = Rect::from_center_size(mid, g.size() + Vec2::new(10.0, 6.0));
        plot_painter.rect(bg, 4.0, Color32::from_rgba_unmultiplied(255, 250, 240, 235), Stroke::new(1.0_f32, Color32::from_rgb(235, 105, 30)));
        plot_painter.galley(bg.min + Vec2::new(5.0, 3.0), g, Color32::from_rgb(35, 40, 50));
    }

    // Crosshair + bottom-right status pill
    let amp_readout;
    let time_readout;
    let trc_readout;
    let mut amp_b_readout: Option<f32> = None;

    // Always draw subtle dashed crosshair at center (or at pointer when hovered)
    let ch_pos = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|p| plot_rect.contains(*p))
        .unwrap_or_else(|| plot_rect.center());
    {
        let ch_stroke = Stroke::new(1.0_f32, ct.crosshair);
        let draw_dashed = |p0: Pos2, p1: Pos2| {
            let d = p1 - p0;
            let len = d.length();
            if len < 1.0 { return; }
            let dir = d / len;
            let mut t = 0.0f32;
            while t < len {
                let t_end = (t + 4.0).min(len);
                plot_painter.line_segment([p0 + dir * t, p0 + dir * t_end], ch_stroke);
                t += 7.0;
            }
        };
        draw_dashed(Pos2::new(plot_rect.left(), ch_pos.y), Pos2::new(plot_rect.right(), ch_pos.y));
        draw_dashed(Pos2::new(ch_pos.x, plot_rect.top()), Pos2::new(ch_pos.x, plot_rect.bottom()));

        let u = ((ch_pos.x - content_rect.left()) / content_rect.width().max(1.0)).clamp(0.0, 1.0);
        let v = ((ch_pos.y - content_rect.top()) / content_rect.height().max(1.0)).clamp(0.0, 1.0);
        let c = ((u * slice.cols.saturating_sub(1) as f32).round() as usize).min(slice.cols.saturating_sub(1));
        let r = ((v * slice.rows.saturating_sub(1) as f32).round() as usize).min(slice.rows.saturating_sub(1));
        amp_readout = slice.data.get(c * slice.rows + r).copied().unwrap_or(0.0);
        time_readout = slice.row_start_ms + (r as f32) * slice.row_step_ms;
        trc_readout = slice.col_labels.get(c).copied().unwrap_or(c as i32 + 1);
        if multi {
            let l1 = &layers[1];
            let c1 = map_grid_index(c, slice.cols.max(1), l1.slice.cols);
            let r1 = map_grid_index(r, slice.rows.max(1), l1.slice.rows);
            let v1 = l1.slice.data.get(c1 * l1.slice.rows + r1).copied().unwrap_or(0.0);
            amp_b_readout = Some(v1);
        }

        // Show numerical trace data tooltip when hovering directly over the seismogram
        if resp.hovered() && !curtain_hovered && plot_rect.contains(ch_pos) && slice.cols > 0 && slice.rows > 0 {
            let col_slice = &slice.data[c * slice.rows..(c + 1) * slice.rows];
            let mut tr_min = f32::INFINITY;
            let mut tr_max = f32::NEG_INFINITY;
            let mut tr_sq = 0.0f64;
            for &v in col_slice {
                if v < tr_min { tr_min = v; }
                if v > tr_max { tr_max = v; }
                tr_sq += (v as f64) * (v as f64);
            }
            let tr_rms = (tr_sq / col_slice.len().max(1) as f64).sqrt() as f32;
            let hdr_info = slice.headers.get(c).map(|h| {
                format!("IL {}  XL {}  CDP {}  Off {}", h.inline_no, h.crossline_no, h.cdp, h.offset)
            }).unwrap_or_default();

            let r_lo = r.saturating_sub(2);
            let r_hi = (r + 2).min(slice.rows - 1);

            egui::show_tooltip_at_pointer(
                ui.ctx(),
                ui.layer_id(),
                egui::Id::new(("trace_hover_data", pane_id)),
                |ui| {
                    ui.label(egui::RichText::new(format!("{} #{trc_readout} (col {})", slice.col_axis_title, c + 1)).strong().size(11.5));
                    if !hdr_info.is_empty() {
                        ui.label(egui::RichText::new(hdr_info).size(10.5).monospace());
                    }
                    if let Some(vb) = amp_b_readout {
                        ui.label(egui::RichText::new(format!("Z: {:.2}  [{}]", time_readout, r)).size(11.0).monospace());
                        ui.label(egui::RichText::new(format!("A ({}): {:.6}", base.name, amp_readout)).size(11.0).monospace());
                        ui.label(egui::RichText::new(format!("B ({}): {:.6}", layers[1].name, vb)).size(11.0).monospace());
                    } else {
                        ui.label(egui::RichText::new(format!(
                            "Z: {:.2}  [{}]   Amp: {:.6}",
                            time_readout, r, amp_readout
                        )).size(11.0).monospace());
                    }
                    ui.label(egui::RichText::new(format!(
                        "Min: {:.4}  Max: {:.4}  RMS: {:.4}",
                        tr_min, tr_max, tr_rms
                    )).size(10.5).monospace().color(ct.text_muted));
                    ui.separator();
                    for ri in r_lo..=r_hi {
                        let t_i = slice.row_start_ms + (ri as f32) * slice.row_step_ms;
                        let val_i = col_slice[ri];
                        let marker = if ri == r { ">" } else { " " };
                        ui.label(egui::RichText::new(format!("{marker} {t_i:7.2} : {val_i:11.5}")).size(10.0).monospace());
                    }
                },
            );
        }
    }

    // Selected trace highlight line
    if let Some(sel_c) = state.selected_col {
        if sel_c < slice.cols {
            let sx = content_rect.left() + ((sel_c as f32 + 0.5) / slice.cols.max(1) as f32) * content_rect.width();
            if sx >= plot_rect.left() && sx <= plot_rect.right() {
                plot_painter.line_segment(
                    [Pos2::new(sx, plot_rect.top()), Pos2::new(sx, plot_rect.bottom())],
                    Stroke::new(2.0_f32, Color32::from_rgb(235, 105, 30)),
                );
            }
        }
    }

    let pill_text = if let Some(vb) = amp_b_readout {
        if slice.is_time_slice {
            format!("A: {:.4}  |  B: {:.4}   XL: {:.0}   IL: {}", amp_readout, vb, time_readout, trc_readout)
        } else {
            format!("A: {:.4}  |  B: {:.4}   Z: {:.2}   Trc: {}", amp_readout, vb, time_readout, trc_readout)
        }
    } else if slice.is_time_slice {
        format!("V: {:.4}   XL: {:.0}   IL: {}", amp_readout, time_readout, trc_readout)
    } else {
        format!("V: {:.4}   Z: {:.2}   Trc: {}", amp_readout, time_readout, trc_readout)
    };
    let pill_galley = plot_painter.layout_no_wrap(pill_text, FontId::proportional(11.0), ct.text);
    let pill_rect = Rect::from_min_size(
        Pos2::new(plot_rect.right() - pill_galley.size().x - 24.0, plot_rect.bottom() - 28.0),
        Vec2::new(pill_galley.size().x + 14.0, 20.0),
    );
    plot_painter.rect(
        pill_rect,
        4.0,
        ct.pill_bg,
        Stroke::new(1.0_f32, ct.pill_border),
    );
    plot_painter.galley(pill_rect.min + Vec2::new(7.0, 3.0), pill_galley, ct.text);

    // Draw right-side Colorbar with asymmetric [min, max] ticks (dual stacked when multi-layer)
    if colorbar_w > 0.0 {
        let cb_panel = Rect::from_min_max(
            Pos2::new(plot_right, rect.top()),
            rect.max,
        );
        let cp = ui.painter_at(cb_panel);
        cp.rect_filled(cb_panel, 0.0, ct.header_bg);
        cp.line_segment(
            [Pos2::new(cb_panel.left(), cb_panel.top()), Pos2::new(cb_panel.left(), cb_panel.bottom())],
            Stroke::new(1.0_f32, ct.border),
        );

        let inner_cb = Rect::from_min_max(
            Pos2::new(cb_panel.left(), cb_panel.top() + 4.0),
            Pos2::new(cb_panel.right(), (cb_panel.bottom() - 4.0).max(cb_panel.top() + 40.0)),
        );
        if multi && inner_cb.height() >= 110.0 {
            let mid_y = inner_cb.center().y;
            let top_seg = Rect::from_min_max(inner_cb.min, Pos2::new(inner_cb.right(), mid_y - 3.0));
            let bot_seg = Rect::from_min_max(Pos2::new(inner_cb.left(), mid_y + 3.0), inner_cb.max);
            cp.line_segment(
                [Pos2::new(inner_cb.left() + 4.0, mid_y), Pos2::new(inner_cb.right() - 4.0, mid_y)],
                Stroke::new(1.0_f32, ct.border),
            );
            let title_a = short_layer_title(base.name, Some("A"));
            let title_b = short_layer_title(layers[1].name, Some("B"));
            draw_colorbar_segment(&cp, top_seg, &title_a, base.cmap, base.reversed_polarity, range0, base.gain, 32, 3, &ct);
            draw_colorbar_segment(&cp, bot_seg, &title_b, layers[1].cmap, layers[1].reversed_polarity, range1, layers[1].gain, 32, 3, &ct);
        } else {
            let title_a = short_layer_title(base.name, None);
            draw_colorbar_segment(&cp, inner_cb, &title_a, base.cmap, base.reversed_polarity, range0, base.gain, 64, 5, &ct);
        }
    }
    view_changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_base_rect_stretched_fills_plot() {
        let plot = Rect::from_min_size(Pos2::new(50.0, 20.0), Vec2::new(800.0, 400.0));
        let (off, sz) = compute_content_base_rect(plot, 100, 200, false);
        assert_eq!(off, Vec2::ZERO);
        assert_eq!(sz, Vec2::new(800.0, 400.0));
    }

    #[test]
    fn compute_base_rect_true_aspect_wide_section() {
        let plot = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0));
        let (off, sz) = compute_content_base_rect(plot, 200, 100, true);
        assert!((sz.x - 400.0).abs() < 1e-3);
        assert!((sz.y - 200.0).abs() < 1e-3);
        assert!((off.x - 0.0).abs() < 1e-3);
        assert!((off.y - 100.0).abs() < 1e-3);
    }

    #[test]
    fn compute_base_rect_true_aspect_tall_section() {
        let plot = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0));
        let (off, sz) = compute_content_base_rect(plot, 100, 200, true);
        assert!((sz.x - 200.0).abs() < 1e-3);
        assert!((sz.y - 400.0).abs() < 1e-3);
        assert!((off.x - 100.0).abs() < 1e-3);
        assert!((off.y - 0.0).abs() < 1e-3);
    }

    #[test]
    fn blend_alpha_interpolates_layer_rgb() {
        assert_eq!(blend_rgb_alpha([0, 100, 200], [200, 0, 100], 0.0), [0, 100, 200]);
        assert_eq!(blend_rgb_alpha([0, 100, 200], [200, 0, 100], 1.0), [200, 0, 100]);
        assert_eq!(blend_rgb_alpha([0, 100, 200], [200, 0, 100], 0.5), [100, 50, 150]);
    }

    #[test]
    fn blend_checkerboard_alternates_tiles_and_respects_invert() {
        // 8x8 image divided into 2x2 grid -> 4x4 tiles
        assert!(!checker_selects_overlay(0, 0, 8, 8, 2, false));
        assert!(checker_selects_overlay(4, 0, 8, 8, 2, false));
        assert!(checker_selects_overlay(0, 4, 8, 8, 2, false));
        assert!(!checker_selects_overlay(4, 4, 8, 8, 2, false));

        assert!(checker_selects_overlay(0, 0, 8, 8, 2, true));
        assert!(!checker_selects_overlay(4, 0, 8, 8, 2, true));
    }

    #[test]
    fn blend_interleaved_alternates_trace_blocks_and_maps_indices() {
        // 4-trace alternating blocks
        assert!(!interleaved_selects_overlay(0, 4, false));
        assert!(!interleaved_selects_overlay(3, 4, false));
        assert!(interleaved_selects_overlay(4, 4, false));
        assert!(interleaved_selects_overlay(7, 4, false));
        assert!(!interleaved_selects_overlay(8, 4, false));
        assert!(interleaved_selects_overlay(0, 4, true));

        assert_eq!(map_grid_index(0, 100, 50), 0);
        assert_eq!(map_grid_index(50, 100, 50), 25);
        assert_eq!(map_grid_index(99, 100, 50), 49);
    }

    #[test]
    fn wiggle_fill_mesh_emits_quad_and_zero_crossing_triangle() {
        let mut mesh = egui::Mesh::default();
        // Both points positive -> quad (4 vertices, 6 indices)
        push_wiggle_fill_segment(&mut mesh, 10.0, 14.0, 0.0, 18.0, 10.0, true, Color32::BLACK);
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.indices.len(), 6);

        // Zero crossing negative->positive -> triangle (+3 vertices, +3 indices)
        push_wiggle_fill_segment(&mut mesh, 10.0, 6.0, 10.0, 14.0, 20.0, true, Color32::BLACK);
        assert_eq!(mesh.vertices.len(), 7);
        assert_eq!(mesh.indices.len(), 9);
    }
}
