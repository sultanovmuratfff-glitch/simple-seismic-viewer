use crate::dsp::{map_amplitude_to_rgb, normalize_amp, Colormap};
use crate::segy::{HeaderPlotField, Slice2D};
use eframe::egui::{self, Color32, ColorImage, FontId, Pos2, Rect, Stroke, TextureHandle, TextureOptions, Vec2};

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
    pub tex: Option<TextureHandle>,
    pub tex_key: u64,
}

impl Default for Seismic2DState {
    fn default() -> Self {
        Self {
            zoom_x: 1.0,
            zoom_y: 1.0,
            pan: Vec2::ZERO,
            true_aspect_ratio: false,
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
            tex: None,
            tex_key: 0,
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
    slice: &Slice2D,
    state: &mut Seismic2DState,
    cmap: Colormap,
    show_color: bool,
    show_wiggle: bool,
    reversed_polarity: bool,
    gain: f32,
    custom_clip: bool,
    clip_min: f32,
    clip_max: f32,
    clip_val: f32,
    desired_key: u64,
) -> bool {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::WHITE);

    let header_h = if state.show_header_plot { 32.0 } else { 0.0 };
    let top_axis_h = 22.0;
    let left_axis_w = 42.0;

    let plot_rect = Rect::from_min_max(
        Pos2::new(rect.left() + left_axis_w, rect.top() + header_h + top_axis_h),
        rect.max,
    );
    let hdr_rect = Rect::from_min_max(
        Pos2::new(rect.left() + left_axis_w, rect.top()),
        Pos2::new(rect.right(), rect.top() + header_h),
    );
    let top_axis_rect = Rect::from_min_max(
        Pos2::new(rect.left() + left_axis_w, rect.top() + header_h),
        Pos2::new(rect.right(), rect.top() + header_h + top_axis_h),
    );
    let left_axis_rect = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + header_h + top_axis_h),
        Pos2::new(rect.left() + left_axis_w, rect.bottom()),
    );

    // Build/update texture if needed
    if state.tex.is_none() || state.tex_key != desired_key {
        let w = slice.cols.max(1);
        let h = slice.rows.max(1);
        let mut pixels = vec![Color32::WHITE; w * h];
        let pol = if reversed_polarity { -1.0 } else { 1.0 };

        for c in 0..slice.cols {
            let col_off = c * slice.rows;
            for r in 0..slice.rows {
                let amp = slice.data[col_off + r];
                let norm = normalize_amp(amp, gain, custom_clip, clip_min, clip_max, clip_val) * pol;
                let rgb = map_amplitude_to_rgb(norm, cmap);
                pixels[r * w + c] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            }
        }
        let img = ColorImage {
            size: [w, h],
            pixels,
        };
        let tex = ui.ctx().load_texture(format!("seismic_2d_slice_{pane_id}"), img, TextureOptions::LINEAR);
        state.tex = Some(tex);
        state.tex_key = desired_key;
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

    // Handle interaction (zoom, pan, ruler, trace selection)
    let mut view_changed = false;
    let resp = ui.interact(plot_rect, ui.id().with(("seismic_2d_plot", pane_id)), egui::Sense::click_and_drag());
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

    // Draw seismic color image
    let plot_painter = ui.painter_at(plot_rect);
    if show_color {
        if let Some(tex) = &state.tex {
            plot_painter.image(
                tex.id(),
                content_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    } else {
        plot_painter.rect_filled(plot_rect, 0.0, Color32::WHITE);
    }

    // Optional horizontal timelines
    if state.show_timelines && slice.rows > 1 {
        let grid_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(180, 190, 205, 110));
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

    // Optional Wiggle overlay
    if show_wiggle && slice.cols > 0 && slice.rows > 1 {
        let trace_w = content_rect.width() / (slice.cols as f32);
        let step_col = if trace_w < 3.5 {
            ((4.0 / trace_w).ceil() as usize).max(1)
        } else {
            1
        };
        let pol = if reversed_polarity { -1.0 } else { 1.0 };
        let amp_px = (trace_w * step_col as f32 * 0.85).min(24.0);
        let wiggle_stroke = Stroke::new(1.0, Color32::from_rgb(28, 32, 40));

        for c in (0..slice.cols).step_by(step_col) {
            let cx = content_rect.left() + ((c as f32 + 0.5) / slice.cols as f32) * content_rect.width();
            if cx < plot_rect.left() - 20.0 || cx > plot_rect.right() + 20.0 {
                continue;
            }
            let col_off = c * slice.rows;
            let mut pts = Vec::with_capacity(slice.rows);
            for r in 0..slice.rows {
                let y = content_rect.top() + (r as f32 / (slice.rows - 1) as f32) * content_rect.height();
                let norm = normalize_amp(slice.data[col_off + r], gain, custom_clip, clip_min, clip_max, clip_val) * pol;
                let x = cx + norm.clamp(-1.5, 1.5) * amp_px;
                pts.push(Pos2::new(x, y));
                if state.wiggle_fill == WiggleFill::Positive && x > cx + 0.3 {
                    plot_painter.line_segment([Pos2::new(cx, y), Pos2::new(x, y)], Stroke::new(1.2, Color32::from_rgba_unmultiplied(30, 35, 45, 150)));
                } else if state.wiggle_fill == WiggleFill::Negative && x < cx - 0.3 {
                    plot_painter.line_segment([Pos2::new(x, y), Pos2::new(cx, y)], Stroke::new(1.2, Color32::from_rgba_unmultiplied(30, 35, 45, 150)));
                }
            }
            plot_painter.add(egui::Shape::line(pts, wiggle_stroke));
        }
    }

    // Draw Trace Header Plot above the seismic section
    if state.show_header_plot && !slice.headers.is_empty() {
        let hp = ui.painter_at(hdr_rect);
        hp.rect_filled(hdr_rect, 0.0, Color32::from_rgb(250, 251, 253));
        hp.line_segment(
            [Pos2::new(hdr_rect.left(), hdr_rect.bottom()), Pos2::new(hdr_rect.right(), hdr_rect.bottom())],
            Stroke::new(1.0, Color32::from_rgb(218, 222, 230)),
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
            hp.add(egui::Shape::line(line_pts, Stroke::new(1.4_f32, Color32::from_rgb(0, 76, 151))));
        }
        hp.text(
            Pos2::new(hdr_rect.left() + 6.0, hdr_rect.top() + 2.0),
            egui::Align2::LEFT_TOP,
            format!("{} [{:.0}..{:.0}]", state.header_plot_field.label(), mn, mx),
            FontId::proportional(10.0),
            Color32::from_rgb(90, 98, 112),
        );
    }

    // Top trace axis
    {
        let ap = ui.painter_at(top_axis_rect);
        ap.rect_filled(top_axis_rect, 0.0, Color32::from_rgb(252, 252, 254));
        ap.line_segment(
            [Pos2::new(top_axis_rect.left(), top_axis_rect.bottom()), Pos2::new(top_axis_rect.right(), top_axis_rect.bottom())],
            Stroke::new(1.0, Color32::from_rgb(205, 210, 220)),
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
                    Stroke::new(1.0, Color32::from_rgb(90, 96, 108)),
                );
                let lbl = slice.col_labels.get(c).copied().unwrap_or(c as i32 + 1);
                ap.text(
                    Pos2::new(x + 3.0, top_axis_rect.bottom() - 16.0),
                    egui::Align2::LEFT_TOP,
                    format!("{lbl}"),
                    FontId::proportional(10.5),
                    Color32::from_rgb(50, 56, 66),
                );
            }
        }
        let corner_rect = Rect::from_min_size(
            Pos2::new(rect.left(), top_axis_rect.top()),
            Vec2::new(left_axis_w, top_axis_h),
        );
        painter.rect_filled(corner_rect, 0.0, Color32::from_rgb(252, 252, 254));
        painter.text(
            corner_rect.center(),
            egui::Align2::CENTER_CENTER,
            &slice.col_axis_title,
            FontId::proportional(9.5),
            Color32::from_rgb(110, 118, 130),
        );
    }

    // Left time/row axis
    {
        let lp = ui.painter_at(left_axis_rect);
        lp.rect_filled(left_axis_rect, 0.0, Color32::from_rgb(252, 252, 254));
        lp.line_segment(
            [Pos2::new(left_axis_rect.right(), left_axis_rect.top()), Pos2::new(left_axis_rect.right(), left_axis_rect.bottom())],
            Stroke::new(1.0_f32, Color32::from_rgb(205, 210, 220)),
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
                    Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 108)),
                );
                let text_y = y.clamp(left_axis_rect.top() + 8.0, left_axis_rect.bottom() - 8.0);
                lp.text(
                    Pos2::new(left_axis_rect.right() - 9.0, text_y),
                    egui::Align2::RIGHT_CENTER,
                    format!("{:.0}", slice.row_start_ms + val),
                    FontId::proportional(10.5),
                    Color32::from_rgb(50, 56, 66),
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
        let r_stroke = Stroke::new(2.0, Color32::from_rgb(235, 105, 30));
        plot_painter.line_segment([p0, p1], r_stroke);
        plot_painter.circle_filled(p0, 3.5, Color32::from_rgb(235, 105, 30));
        plot_painter.circle_filled(p1, 3.5, Color32::from_rgb(235, 105, 30));

        let dt = (r1 - r0) * slice.row_step_ms;
        let d_tr = (c1 - c0).abs();
        let d_dist = d_tr * 25.0; // nominal 25m bin spacing
        let v_app = if dt.abs() > 0.1 { (d_dist / (dt.abs() / 1000.0)).round() } else { 0.0 };
        let label = format!("ΔT: {:.1} ms  |  ΔTrc: {:.1}  |  V_app: {:.0} m/s", dt, d_tr, v_app);
        let mid = Pos2::new(0.5 * (p0.x + p1.x), 0.5 * (p0.y + p1.y) - 14.0);
        let g = plot_painter.layout_no_wrap(label, FontId::proportional(11.0), Color32::from_rgb(35, 40, 50));
        let bg = Rect::from_center_size(mid, g.size() + Vec2::new(10.0, 6.0));
        plot_painter.rect(bg, 4.0, Color32::from_rgba_unmultiplied(255, 250, 240, 235), Stroke::new(1.0, Color32::from_rgb(235, 105, 30)));
        plot_painter.galley(bg.min + Vec2::new(5.0, 3.0), g, Color32::from_rgb(35, 40, 50));
    }

    // Crosshair + bottom-right status pill
    let amp_readout;
    let time_readout;
    let trc_readout;

    // Always draw subtle dashed crosshair at center (or at pointer when hovered)
    let ch_pos = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|p| plot_rect.contains(*p))
        .unwrap_or_else(|| plot_rect.center());
    {
        let ch_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(45, 50, 60, 175));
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

        // Show numerical trace data tooltip when hovering directly over the seismogram
        if resp.hovered() && plot_rect.contains(ch_pos) && slice.cols > 0 && slice.rows > 0 {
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
                    ui.label(egui::RichText::new(format!(
                        "T: {:.2} ms  [{}]   Amp: {:.6}",
                        time_readout,
                        r,
                        amp_readout
                    )).size(11.0).monospace());
                    ui.label(egui::RichText::new(format!(
                        "Min: {:.4}  Max: {:.4}  RMS: {:.4}",
                        tr_min, tr_max, tr_rms
                    )).size(10.5).monospace().color(Color32::from_rgb(70, 80, 95)));
                    ui.separator();
                    for ri in r_lo..=r_hi {
                        let t_i = slice.row_start_ms + (ri as f32) * slice.row_step_ms;
                        let val_i = col_slice[ri];
                        let marker = if ri == r { "▶" } else { " " };
                        ui.label(egui::RichText::new(format!("{marker} {t_i:7.2} ms : {val_i:11.5}")).size(10.0).monospace());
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

    let pill_text = if slice.is_time_slice {
        format!("A: {:.4}   XL: {:.0}   IL: {}", amp_readout, time_readout, trc_readout)
    } else {
        format!("A: {:.4}   T: {:.2}ms   Trc: {}", amp_readout, time_readout, trc_readout)
    };
    let pill_galley = plot_painter.layout_no_wrap(pill_text, FontId::proportional(11.0), Color32::from_rgb(55, 62, 74));
    let pill_rect = Rect::from_min_size(
        Pos2::new(plot_rect.right() - pill_galley.size().x - 24.0, plot_rect.bottom() - 28.0),
        Vec2::new(pill_galley.size().x + 14.0, 20.0),
    );
    plot_painter.rect(
        pill_rect,
        4.0,
        Color32::from_rgba_unmultiplied(255, 255, 255, 232),
        Stroke::new(1.0, Color32::from_rgb(214, 220, 230)),
    );
    plot_painter.galley(pill_rect.min + Vec2::new(7.0, 3.0), pill_galley, Color32::from_rgb(55, 62, 74));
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
}
