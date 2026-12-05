use std::time::{Duration, Instant};

use crate::cube3d::Cube3DState;
use crate::dsp::{compute_amplitude_spectrum, resample_volume};
use crate::segy::{
    ByteLoc, Endian, EndianChoice, HeaderInt, SegyHeaderMapping, SegyReadSettings, SeismicVolume,
    SliceAxis, TraceHeader,
};
use crate::segy_detect::{GeometryCandidate, PreviewGridKind, SettingsPreview};
use crate::storage::{
    DatasetKind, DuplicatePolicy, GeometryStatus, HeaderFilterOp, HeaderValueKind,
    SegyDimensionFilter, SegyHeaderField, SegyHeaderFilterRule, SegyMultiDimInfo,
};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

#[derive(Clone, Debug)]
pub struct SegySettingsEditorState {
    pub vol_id: u64,
    pub draft: SegyReadSettings,
    pub apply_to_folder: bool,
    pub dirty_since: Option<Instant>,
    pub preview: Option<Result<SettingsPreview, String>>,
    pub candidates: Vec<GeometryCandidate>,
    pub detect_msg: Option<String>,
}

impl SegySettingsEditorState {
    pub fn for_volume(vol_id: u64, settings: SegyReadSettings) -> Self {
        Self {
            vol_id,
            draft: settings,
            apply_to_folder: false,
            dirty_since: None,
            preview: None,
            candidates: Vec::new(),
            detect_msg: None,
        }
    }
}

#[derive(Default)]
pub struct HeadersViewOutcome {
    pub filter_changed: bool,
    pub apply_segy_settings: Option<(SegyReadSettings, bool)>,
    pub reset_segy_settings: bool,
}

#[allow(dead_code)]
pub fn render_location_map(
    ui: &mut egui::Ui,
    rect: Rect,
    vol: &SeismicVolume,
    inline_idx: usize,
    xline_idx: usize,
    active_axis: SliceAxis,
    cube_state: &Cube3DState,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::WHITE);

    if vol.n_traces == 0 {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            crate::i18n::tr("No trace geometry loaded."),
            FontId::proportional(14.0),
            Color32::GRAY,
        );
        return;
    }

    let sample_hdrs = vol.read_trace_headers_page(0, vol.n_traces.min(2500)).unwrap_or_default();
    if sample_hdrs.is_empty() {
        return;
    }

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for h in &sample_hdrs {
        let (x, y) = h.scaled_xy();
        if x < min_x { min_x = x; }
        if x > max_x { max_x = x; }
        if y < min_y { min_y = y; }
        if y > max_y { max_y = y; }
    }
    let dx = (max_x - min_x).max(1.0);
    let dy = (max_y - min_y).max(1.0);

    let pad = 56.0;
    let map_rect = rect.shrink(pad);
    painter.rect(
        map_rect,
        4.0,
        Color32::from_rgb(250, 251, 253),
        Stroke::new(1.0_f32, Color32::from_rgb(218, 222, 230)),
    );

    let to_screen = |x: f64, y: f64| -> Pos2 {
        let u = ((x - min_x) / dx) as f32;
        let v = 1.0 - ((y - min_y) / dy) as f32;
        Pos2::new(
            map_rect.left() + u * map_rect.width(),
            map_rect.top() + v * map_rect.height(),
        )
    };

    let pt_col = Color32::from_rgba_unmultiplied(120, 140, 170, 150);
    for h in &sample_hdrs {
        let (x, y) = h.scaled_xy();
        painter.circle_filled(to_screen(x, y), 2.0, pt_col);
    }

    // Highlight active Inline
    if vol.is_3d && inline_idx < vol.nx {
        let il_slice = vol.extract_slice(SliceAxis::Inline, inline_idx, 0.0, 0.0, 0.0);
        let pts: Vec<Pos2> = il_slice
            .headers
            .iter()
            .map(|h| {
                let (x, y) = h.scaled_xy();
                to_screen(x, y)
            })
            .collect();
        if pts.len() >= 2 {
            let col = if active_axis == SliceAxis::Inline {
                Color32::from_rgb(0, 76, 151)
            } else {
                Color32::from_rgba_unmultiplied(0, 76, 151, 110)
            };
            painter.add(egui::Shape::line(pts, Stroke::new(2.2_f32, col)));
        }
    }

    // Highlight active Crossline
    if vol.is_3d && xline_idx < vol.ny {
        let xl_slice = vol.extract_slice(SliceAxis::Crossline, xline_idx, 0.0, 0.0, 0.0);
        let pts: Vec<Pos2> = xl_slice
            .headers
            .iter()
            .map(|h| {
                let (x, y) = h.scaled_xy();
                to_screen(x, y)
            })
            .collect();
        if pts.len() >= 2 {
            let col = if active_axis == SliceAxis::Crossline {
                Color32::from_rgb(0, 76, 151)
            } else {
                Color32::from_rgba_unmultiplied(0, 76, 151, 110)
            };
            painter.add(egui::Shape::line(pts, Stroke::new(2.2_f32, col)));
        }
    }

    // Highlight Arbitrary Cut Plane
    if cube_state.show_cut || active_axis == SliceAxis::ArbitraryCut {
        let az = cube_state.cut_az_deg.to_radians();
        let dir_x = az.cos();
        let dir_y = az.sin();
        let norm_x = -dir_y;
        let norm_y = dir_x;
        let off = cube_state.cut_offset.clamp(-0.45, 0.45);
        let u0 = (0.5 - 0.5 * dir_x + off * norm_x) as f64;
        let v0 = (0.5 - 0.5 * dir_y + off * norm_y) as f64;
        let u1 = (0.5 + 0.5 * dir_x + off * norm_x) as f64;
        let v1 = (0.5 + 0.5 * dir_y + off * norm_y) as f64;
        let p0 = to_screen(min_x + u0 * dx, min_y + v0 * dy);
        let p1 = to_screen(min_x + u1 * dx, min_y + v1 * dy);
        painter.line_segment([p0, p1], Stroke::new(2.6_f32, Color32::from_rgb(235, 105, 30)));
    }

    // Labels
    let font = FontId::proportional(11.0);
    let col = Color32::from_rgb(60, 68, 82);
    painter.text(
        Pos2::new(map_rect.left(), map_rect.top() - 18.0),
        egui::Align2::LEFT_TOP,
        format!("Survey Geometry Map — {} traces  |  X: [{:.0}..{:.0}]  Y: [{:.0}..{:.0}]", vol.n_traces, min_x, max_x, min_y, max_y),
        font,
        col,
    );
}

#[allow(dead_code, clippy::too_many_arguments)]
pub fn render_spectrum_and_dsp(
    ui: &mut egui::Ui,
    vol: &mut SeismicVolume,
    raw_vol: &SeismicVolume,
    inline_idx: usize,
    agc_enabled: &mut bool,
    gagc_mode: &mut bool,
    agc_win_ms: &mut f32,
    bp_enabled: &mut bool,
    bp_freqs: &mut [f32; 4],
    resample_dt: &mut f32,
    status_msg: &mut String,
    need_reprocess: &mut bool,
) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.group(|ui| {
            ui.set_min_width(280.0);
            ui.heading(crate::i18n::tr("DSP & Resampling"));
            ui.separator();

            if ui.checkbox(agc_enabled, crate::i18n::tr("Enable AGC")).changed() {
                *need_reprocess = true;
            }
            ui.horizontal(|ui| {
                ui.label(crate::i18n::tr("Type:"));
                if ui.radio_value(gagc_mode, false, "RMS AGC").changed() {
                    *need_reprocess = true;
                }
                if ui.radio_value(gagc_mode, true, "Gaussian AGC").changed() {
                    *need_reprocess = true;
                }
            });
            if ui
                .add(egui::Slider::new(agc_win_ms, 40.0..=600.0).text(crate::i18n::tr("Window (ms)")))
                .changed()
            {
                *need_reprocess = true;
            }

            ui.separator();
            if ui.checkbox(bp_enabled, crate::i18n::tr("Bandpass Filter (Ormsby Hz)")).changed() {
                *need_reprocess = true;
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (lbl, f) in ["f1", "f2", "f3", "f4"].iter().zip(bp_freqs.iter_mut()) {
                    ui.label(RichText::new(*lbl).size(10.5).color(Color32::from_rgb(80, 90, 105)))
                        .on_hover_text(crate::i18n::tr("Ormsby bandpass corners (Hz): f1 Low-cut, f2 Low-pass, f3 High-pass, f4 High-cut"));
                    if ui
                        .add(egui::DragValue::new(f).speed(0.5).range(0.0..=250.0).suffix(" Hz"))
                        .on_hover_text(crate::i18n::tr("Ormsby bandpass corners (Hz): f1 Low-cut, f2 Low-pass, f3 High-pass, f4 High-cut"))
                        .changed()
                    {
                        *need_reprocess = true;
                    }
                }
            });

            ui.separator();
            ui.label(crate::i18n::tr_current_dt(vol.dt_ms, vol.nz));
            ui.horizontal(|ui| {
                ui.label(crate::i18n::tr("Target dt (ms):"));
                ui.add(egui::DragValue::new(resample_dt).speed(0.25).range(0.25..=16.0));
                if ui.button(crate::i18n::tr("Resample & Apply")).clicked() {
                    let resampled = resample_volume(vol, *resample_dt);
                    *vol = resampled;
                    *status_msg = format!("Resampled to {:.2} ms ({} samples)", vol.dt_ms, vol.nz);
                }
            });
            if ui.button(crate::i18n::tr("Save SEG-Y...")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("SEG-Y", &["sgy", "segy"])
                    .set_file_name("exported_resampled.sgy")
                    .save_file()
                {
                    match vol.save_to_file(&path) {
                        Ok(()) => *status_msg = format!("Saved SEG-Y to {}", path.display()),
                        Err(e) => *status_msg = format!("Save failed: {e}"),
                    }
                }
            }
        });

        ui.vertical(|ui| {
            ui.heading(crate::i18n::tr("Amplitude Spectrum (dB vs Hz)"));
            let avail = ui.available_rect_before_wrap();
            let spec_rect = Rect::from_min_size(avail.min, Vec2::new(avail.width().max(320.0), avail.height().max(260.0)));
            let painter = ui.painter_at(spec_rect);
            painter.rect(
                spec_rect,
                4.0,
                Color32::WHITE,
                Stroke::new(1.0_f32, Color32::from_rgb(214, 220, 230)),
            );

            // Gather up to 24 traces from active inline via out-of-core slice
            let sl = vol.extract_slice(SliceAxis::Inline, inline_idx, 0.0, 0.0, 0.0);
            let mut tr_refs: Vec<&[f32]> = Vec::new();
            for c in 0..sl.cols.min(24) {
                let s = c * sl.rows;
                tr_refs.push(&sl.data[s..s + sl.rows]);
            }
            let spec = compute_amplitude_spectrum(&tr_refs, vol.dt_ms);

            let raw_sl = raw_vol.extract_slice(SliceAxis::Inline, inline_idx, 0.0, 0.0, 0.0);
            let mut raw_refs: Vec<&[f32]> = Vec::new();
            for c in 0..raw_sl.cols.min(24) {
                let s = c * raw_sl.rows;
                raw_refs.push(&raw_sl.data[s..s + raw_sl.rows]);
            }
            let raw_spec = compute_amplitude_spectrum(&raw_refs, raw_vol.dt_ms);

            let inner = spec_rect.shrink2(Vec2::new(44.0, 28.0));
            let nyq = (500.0 / vol.dt_ms).max(50.0);

            // Grid
            for db in [-60.0f32, -40.0, -20.0, 0.0] {
                let v = (-db) / 70.0;
                let y = inner.top() + v * inner.height();
                painter.line_segment(
                    [Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)],
                    Stroke::new(1.0_f32, Color32::from_rgb(235, 238, 244)),
                );
                painter.text(
                    Pos2::new(inner.left() - 6.0, y),
                    egui::Align2::RIGHT_CENTER,
                    format!("{:.0} dB", db),
                    FontId::proportional(10.5),
                    Color32::from_rgb(90, 98, 112),
                );
            }

            let draw_curve = |pts_data: &[(f32, f32)], col: Color32, width: f32| {
                let pts: Vec<Pos2> = pts_data
                    .iter()
                    .map(|&(f, db)| {
                        let u = (f / nyq).clamp(0.0, 1.0);
                        let v = ((-db) / 70.0).clamp(0.0, 1.0);
                        Pos2::new(inner.left() + u * inner.width(), inner.top() + v * inner.height())
                    })
                    .collect();
                if pts.len() >= 2 {
                    painter.add(egui::Shape::line(pts, Stroke::new(width, col)));
                }
            };

            if *agc_enabled || *bp_enabled {
                draw_curve(&raw_spec, Color32::from_rgba_unmultiplied(150, 160, 175, 180), 1.4);
            }
            draw_curve(&spec, Color32::from_rgb(0, 76, 151), 2.2);

            for f in (0..=(nyq as i32)).step_by(25) {
                let u = f as f32 / nyq;
                let x = inner.left() + u * inner.width();
                painter.text(
                    Pos2::new(x, inner.bottom() + 6.0),
                    egui::Align2::CENTER_TOP,
                    format!("{f} Hz"),
                    FontId::proportional(10.5),
                    Color32::from_rgb(90, 98, 112),
                );
            }
        });
    });
}

fn render_header_field_picker(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    field: &mut SegyHeaderField,
    known: Option<&SegyMultiDimInfo>,
) {
    let cur_lbl = field.label();
    let is_custom = matches!(field, SegyHeaderField::Custom { .. });
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(cur_lbl)
        .width(150.0)
        .show_ui(ui, |ui| {
            for std_f in SegyHeaderField::standard_fields() {
                let mut suffix = "";
                if let Some(info) = known {
                    if info.varying_headers.iter().any(|h| h.field == std_f) {
                        suffix = " *";
                    }
                }
                let lbl = format!("{}{}", std_f.label(), suffix);
                let sel = *field == std_f;
                if ui.selectable_label(sel, lbl).clicked() {
                    *field = std_f;
                }
            }
            if ui.selectable_label(is_custom, crate::i18n::tr("Custom byte offset...")).clicked() && !is_custom {
                *field = SegyHeaderField::Custom {
                    name: "Custom".to_string(),
                    byte_offset_1based: 205,
                    kind: HeaderValueKind::I16,
                };
            }
        });

    if let SegyHeaderField::Custom {
        name: _,
        byte_offset_1based,
        kind,
    } = field
    {
        ui.label(RichText::new("@").size(10.5));
        let mut off_u = *byte_offset_1based as u32;
        if ui
            .add(egui::DragValue::new(&mut off_u).range(1..=239).speed(1))
            .on_hover_text(crate::i18n::tr("1-based SEG-Y trace header byte offset (1..=239)"))
            .changed()
        {
            *byte_offset_1based = off_u.clamp(1, 239) as u8;
        }
        egui::ComboBox::from_id_salt((ui.id(), "kind_pick", *byte_offset_1based))
            .selected_text(match kind {
                HeaderValueKind::I16 => "i16",
                HeaderValueKind::I32 => "i32",
            })
            .width(48.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(kind, HeaderValueKind::I16, "i16");
                ui.selectable_value(kind, HeaderValueKind::I32, "i32");
            });
    }
}

pub fn render_segy_filter_panel(
    ui: &mut egui::Ui,
    vol: &mut SeismicVolume,
    status_msg: &mut String,
) -> bool {
    let Some(active_filter) = vol.source.segy_filter() else {
        ui.label(crate::i18n::tr("Header filtering is only supported for SEG-Y datasets."));
        return false;
    };
    let info = vol.source.segy_multidim_info().unwrap_or_default();
    let vid = vol.source.id();
    let draft_id = egui::Id::new(("segy_filter_draft", vid));
    let mut draft: SegyDimensionFilter = ui
        .ctx()
        .data(|d| d.get_temp::<SegyDimensionFilter>(draft_id))
        .unwrap_or_else(|| active_filter.clone());

    let mut apply_now = false;
    let mut reset_now = false;

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!(
                "Traces: {} / {} active  |  Max fold: {}",
                info.matched_traces, info.total_traces, info.estimated_max_fold
            ))
            .size(11.0)
            .strong()
            .color(if info.estimated_max_fold > 1 {
                Color32::from_rgb(180, 92, 0)
            } else {
                Color32::from_rgb(40, 90, 145)
            }),
        );
        if ui
            .small_button(if info.header_scanned {
                "Rescan Headers"
            } else {
                "Scan All Headers"
            })
            .on_hover_text(crate::i18n::tr("Scan trace headers across file to discover varying offsets / shotpoints / folds"))
            .clicked()
        {
            apply_now = true;
        }
    });

    if !info.varying_headers.is_empty() {
        let summary_txt: Vec<String> = info
            .varying_headers
            .iter()
            .filter(|h| !matches!(h.field, SegyHeaderField::Inline | SegyHeaderField::Crossline))
            .take(5)
            .map(|h| {
                format!(
                    "{}: [{}..{}] ({}{})",
                    h.field.label(),
                    h.min_val,
                    h.max_val,
                    h.unique_values.len(),
                    if h.total_unique_capped { "+" } else { "" }
                )
            })
            .collect();
        if !summary_txt.is_empty() {
            ui.label(
                RichText::new(crate::i18n::tr_varying(&summary_txt.join("  ·  ")))
                    .size(10.0)
                    .color(Color32::from_rgb(90, 98, 112)),
            );
        }
    }

    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(crate::i18n::tr("X Axis:"));
        render_header_field_picker(ui, ("x_axis", vid), &mut draft.x_axis, Some(&info));
        ui.add_space(6.0);
        ui.label(crate::i18n::tr("Y Axis:"));
        render_header_field_picker(ui, ("y_axis", vid), &mut draft.y_axis, Some(&info));
    });
    ui.horizontal(|ui| {
        ui.label(crate::i18n::tr("Duplicates per (X, Y) bin:"));
        ui.radio_value(
            &mut draft.duplicate_policy,
            DuplicatePolicy::First,
            DuplicatePolicy::First.label(),
        );
        ui.radio_value(
            &mut draft.duplicate_policy,
            DuplicatePolicy::MeanStack,
            DuplicatePolicy::MeanStack.label(),
        );
    });

    ui.separator();
    ui.horizontal(|ui| {
        ui.strong(crate::i18n::tr("Trace Header Filters"));
        if ui.small_button(crate::i18n::tr("+ Add Filter")).clicked() {
            let default_field = info
                .varying_headers
                .iter()
                .find(|h| {
                    !matches!(
                        h.field,
                        SegyHeaderField::Inline | SegyHeaderField::Crossline
                    ) && !draft.rules.iter().any(|r| r.field == h.field)
                })
                .map(|h| h.field.clone())
                .unwrap_or(SegyHeaderField::Offset);
            let default_val = info
                .varying_headers
                .iter()
                .find(|h| h.field == default_field)
                .and_then(|h| h.unique_values.first().copied())
                .unwrap_or(0);
            draft.rules.push(SegyHeaderFilterRule {
                enabled: true,
                field: default_field,
                op: HeaderFilterOp::Equals(default_val),
            });
        }
    });

    let mut remove_rule: Option<usize> = None;
    for (ri, rule) in draft.rules.iter_mut().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut rule.enabled, "");
            render_header_field_picker(ui, ("rule_field", vid, ri), &mut rule.field, Some(&info));

            let is_eq = matches!(rule.op, HeaderFilterOp::Equals(_));
            egui::ComboBox::from_id_salt(("rule_op", vid, ri))
                .selected_text(if is_eq { "=" } else { crate::i18n::tr("Range") })
                .width(60.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(is_eq, "=").clicked() && !is_eq {
                        let v = match rule.op {
                            HeaderFilterOp::Range { min, .. } => min,
                            HeaderFilterOp::Equals(x) => x,
                        };
                        rule.op = HeaderFilterOp::Equals(v);
                    }
                    if ui.selectable_label(!is_eq, crate::i18n::tr("Range")).clicked() && is_eq {
                        let v = match rule.op {
                            HeaderFilterOp::Equals(x) => x,
                            HeaderFilterOp::Range { min, .. } => min,
                        };
                        rule.op = HeaderFilterOp::Range { min: v, max: v };
                    }
                });

            let uniq_opt = info
                .varying_headers
                .iter()
                .find(|h| h.field == rule.field)
                .map(|h| &h.unique_values);

            match &mut rule.op {
                HeaderFilterOp::Equals(val) => {
                    if let Some(uniq) = uniq_opt {
                        if !uniq.is_empty() {
                            let pos = uniq.iter().position(|&x| x == *val);
                            if ui.small_button("◀").on_hover_text(crate::i18n::tr("Previous unique value")).clicked() {
                                let next_i = pos.map(|p| p.saturating_sub(1)).unwrap_or(0);
                                *val = uniq[next_i];
                                apply_now = true;
                            }
                            if ui.small_button("▶").on_hover_text(crate::i18n::tr("Next unique value")).clicked() {
                                let next_i = pos
                                    .map(|p| (p + 1).min(uniq.len() - 1))
                                    .unwrap_or(0);
                                *val = uniq[next_i];
                                apply_now = true;
                            }
                        }
                    }
                    ui.add(egui::DragValue::new(val).speed(1.0));
                    if let Some(uniq) = uniq_opt {
                        if !uniq.is_empty() {
                            egui::ComboBox::from_id_salt(("rule_val_pick", vid, ri))
                                .selected_text(crate::i18n::tr("Pick"))
                                .width(64.0)
                                .show_ui(ui, |ui| {
                                    for &uv in uniq.iter().take(200) {
                                        if ui.selectable_label(*val == uv, format!("{uv}")).clicked() {
                                            *val = uv;
                                            apply_now = true;
                                        }
                                    }
                                });
                        }
                    }
                }
                HeaderFilterOp::Range { min, max } => {
                    ui.add(egui::DragValue::new(min).speed(1.0).prefix("min "));
                    ui.label("..");
                    ui.add(egui::DragValue::new(max).speed(1.0).prefix("max "));
                }
            }

            if ui.small_button("×").on_hover_text(crate::i18n::tr("Remove filter rule")).clicked() {
                remove_rule = Some(ri);
            }
        });
    }
    if let Some(ri) = remove_rule {
        draft.rules.remove(ri);
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(crate::i18n::tr("Apply Filter")).clicked() {
            apply_now = true;
        }
        if ui.button(crate::i18n::tr("Reset")).clicked() {
            reset_now = true;
        }
    });

    let mut changed = false;
    if reset_now {
        draft = SegyDimensionFilter::default();
        apply_now = true;
    }
    if apply_now {
        match vol.source.apply_segy_filter(draft.clone()) {
            Ok(meta) => {
                vol.refresh_metadata();
                *status_msg = format!(
                    "Applied SEG-Y header filter on {} -> {}×{} grid",
                    vol.name, meta.nx, meta.ny
                );
                changed = true;
            }
            Err(e) => {
                *status_msg = format!("Filter error: {e}");
            }
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
    changed
}

fn render_trace_samples_col(
    ui: &mut egui::Ui,
    vol: &SeismicVolume,
    selected_trace: &mut Option<usize>,
    cached_trace: &mut Option<(u64, usize, TraceHeader, Vec<f32>)>,
    ti: usize,
) {
    if ti >= vol.n_traces {
        return;
    }
    let vol_id = vol.source.id();
    let need_load = match cached_trace {
        Some((cid, cti, _, _)) => *cid != vol_id || *cti != ti,
        None => true,
    };
    if need_load {
        if let Ok((th, samps)) = vol.read_trace(ti) {
            *cached_trace = Some((vol_id, ti, th, samps));
        }
    }
    if let Some((_, _, ref th, ref samps)) = *cached_trace {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.heading(crate::i18n::tr_trace_values(ti));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("×").on_hover_text(crate::i18n::tr("Close trace values")).clicked() {
                        *selected_trace = None;
                    }
                });
            });
            ui.label(
                RichText::new(format!(
                    "IL {}  |  XL {}  |  CDP {}  |  Offset {}  |  Samples: {}",
                    th.inline_no, th.crossline_no, th.cdp, th.offset, vol.nz
                ))
                .size(11.0)
                .color(Color32::from_rgb(70, 80, 95)),
            );
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt(("trace_vals_scroll", ti))
                .max_height(500.0)
                .show(ui, |ui| {
                    egui::Grid::new("trace_vals_grid")
                        .striped(true)
                        .num_columns(3)
                        .show(ui, |ui| {
                            ui.strong(crate::i18n::tr("Sample"));
                            ui.strong("Z");
                            ui.strong(crate::i18n::tr("Amplitude"));
                            ui.end_row();
                            for (si, &val) in samps.iter().enumerate() {
                                let t_ms = vol.t0_ms + (si as f32) * vol.dt_ms;
                                ui.label(format!("{si}"));
                                ui.label(format!("{t_ms:.2}"));
                                ui.label(RichText::new(format!("{val:.6}")).monospace());
                                ui.end_row();
                            }
                        });
                });
        });
    }
}

fn render_byte_loc_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    tooltip: &str,
    loc: &mut ByteLoc,
    show_type: bool,
) -> bool {
    let mut changed = false;
    ui.label(label).on_hover_text(tooltip);
    ui.horizontal(|ui| {
        let max_b = loc.max_byte_1based();
        let mut b = loc.byte_1based.clamp(1, max_b);
        if ui
            .add(
                egui::DragValue::new(&mut b)
                    .range(1..=max_b)
                    .speed(0.2),
            )
            .on_hover_text(tooltip)
            .changed()
        {
            loc.byte_1based = b;
            changed = true;
        }
        if show_type {
            egui::ComboBox::from_id_salt(id_salt)
                .width(64.0)
                .selected_text(loc.kind.label())
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut loc.kind, HeaderInt::I32, "int32")
                        .changed()
                    {
                        loc.byte_1based = loc.byte_1based.min(loc.max_byte_1based());
                        changed = true;
                    }
                    if ui
                        .selectable_value(&mut loc.kind, HeaderInt::I16, "int16")
                        .changed()
                    {
                        loc.byte_1based = loc.byte_1based.min(loc.max_byte_1based());
                        changed = true;
                    }
                });
        }
    });
    changed
}

fn render_segy_geometry_panel(
    ui: &mut egui::Ui,
    vol: &SeismicVolume,
    editor_opt: &mut Option<SegySettingsEditorState>,
    outcome: &mut HeadersViewOutcome,
) {
    let Some((current_settings, resolved_endian, endian_source)) = vol.source.segy_read_settings()
    else {
        return;
    };

    let vol_id = vol.source.id();
    let needs_init = editor_opt
        .as_ref()
        .map(|st| st.vol_id != vol_id)
        .unwrap_or(true);
    if needs_init {
        let mut st = SegySettingsEditorState::for_volume(vol_id, current_settings);
        st.preview = Some(vol.source.segy_preview_settings(current_settings));
        *editor_opt = Some(st);
    }
    let st = editor_opt.as_mut().unwrap();

    let mut draft_changed = false;
    let mut trigger_preview_now = false;

    // Byte order selector
    ui.horizontal(|ui| {
        ui.label(crate::i18n::tr("Byte order:")).on_hover_text(
            crate::i18n::tr("SEG-Y files are usually Big-endian, but Seismic Unix and some PC exports use Little-endian. Auto detects byte order from the file header."),
        );
        let selected_label = match st.draft.endian {
            EndianChoice::Auto => format!(
                "Auto (detected: {}, {})",
                resolved_endian.label(),
                endian_source.label()
            ),
            EndianChoice::Big => crate::i18n::tr("Big-endian").to_string(),
            EndianChoice::Little => crate::i18n::tr("Little-endian").to_string(),
        };
        egui::ComboBox::from_id_salt(("segy_endian_cb", vol_id))
            .width(220.0)
            .selected_text(selected_label)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_value(&mut st.draft.endian, EndianChoice::Auto, crate::i18n::tr("Auto (detect)"))
                    .changed()
                {
                    draft_changed = true;
                    trigger_preview_now = true;
                }
                if ui
                    .selectable_value(&mut st.draft.endian, EndianChoice::Big, "Big-endian")
                    .changed()
                {
                    draft_changed = true;
                    trigger_preview_now = true;
                }
                if ui
                    .selectable_value(&mut st.draft.endian, EndianChoice::Little, "Little-endian")
                    .changed()
                {
                    draft_changed = true;
                    trigger_preview_now = true;
                }
            });
    });

    ui.add_space(4.0);
    // Primary Inline / Crossline byte controls
    egui::Grid::new(("segy_geom_bytes_grid", vol_id))
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            if render_byte_loc_row(
                ui,
                "il_type_main",
                crate::i18n::tr("Inline byte:"),
                crate::i18n::tr("Byte position (1–240) in the 240-byte trace header where the inline number is stored. Standard: 189."),
                &mut st.draft.mapping.inline,
                false,
            ) {
                draft_changed = true;
            }
            ui.end_row();
            if render_byte_loc_row(
                ui,
                "xl_type_main",
                crate::i18n::tr("Crossline byte:"),
                crate::i18n::tr("Byte position (1–240) in the 240-byte trace header where the crossline number is stored. Standard: 193."),
                &mut st.draft.mapping.crossline,
                false,
            ) {
                draft_changed = true;
            }
            ui.end_row();
        });

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(crate::i18n::tr("Detect automatically"))
            .on_hover_text(crate::i18n::tr("Scan sampled traces to find which header bytes form a 3D inline/crossline grid"))
            .clicked()
        {
            match vol.source.segy_auto_detect(st.draft.endian) {
                Ok(cands) => {
                    if let Some(best) = cands.first() {
                        st.draft.mapping = best.apply_to(st.draft.mapping);
                        st.detect_msg = Some(format!(
                            "Found grid at bytes {} / {} (est. {} × {}, confidence {:.0}%)",
                            best.inline.byte_1based,
                            best.crossline.byte_1based,
                            best.est_nx,
                            best.est_ny,
                            best.confidence * 100.0
                        ));
                        st.candidates = cands;
                        trigger_preview_now = true;
                    } else {
                        st.candidates.clear();
                        st.detect_msg = Some(
                            crate::i18n::tr("No 3D grid found automatically — enter byte positions manually or check byte order.")
                                .to_string(),
                        );
                    }
                }
                Err(e) => {
                    st.detect_msg = Some(format!("Detection error: {e}"));
                }
            }
        }
        if ui
            .button(crate::i18n::tr("Standard (189 / 193)"))
            .on_hover_text(crate::i18n::tr("Reset header bytes to the SEG-Y Rev 1 / Rev 2 standard (Inline 189, Crossline 193)"))
            .clicked()
        {
            st.draft.mapping = SegyHeaderMapping::STANDARD;
            st.detect_msg = None;
            trigger_preview_now = true;
        }
    });

    if let Some(ref msg) = st.detect_msg {
        ui.label(
            RichText::new(msg)
                .size(10.5)
                .color(Color32::from_rgb(0, 82, 164)),
        );
    }

    // Advanced fields (types, CDP X/Y, Coordinate scalar)
    egui::CollapsingHeader::new(RichText::new(crate::i18n::tr("Advanced (CDP X/Y, scalar, integer size)")).size(11.0))
        .id_salt(("segy_geom_adv", vol_id))
        .default_open(false)
        .show(ui, |ui| {
            egui::Grid::new(("segy_geom_adv_grid", vol_id))
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    if render_byte_loc_row(
                        ui,
                        "adv_il_type",
                        crate::i18n::tr("Inline:"),
                        crate::i18n::tr("Inline byte location and integer width (int32 or int16)."),
                        &mut st.draft.mapping.inline,
                        true,
                    ) {
                        draft_changed = true;
                    }
                    ui.end_row();
                    if render_byte_loc_row(
                        ui,
                        "adv_xl_type",
                        crate::i18n::tr("Crossline:"),
                        crate::i18n::tr("Crossline byte location and integer width (int32 or int16)."),
                        &mut st.draft.mapping.crossline,
                        true,
                    ) {
                        draft_changed = true;
                    }
                    ui.end_row();
                    if render_byte_loc_row(
                        ui,
                        "adv_cdpx_type",
                        crate::i18n::tr("CDP X:"),
                        crate::i18n::tr("CDP X coordinate byte location (standard: 181, int32)."),
                        &mut st.draft.mapping.cdp_x,
                        true,
                    ) {
                        draft_changed = true;
                    }
                    ui.end_row();
                    if render_byte_loc_row(
                        ui,
                        "adv_cdpy_type",
                        crate::i18n::tr("CDP Y:"),
                        crate::i18n::tr("CDP Y coordinate byte location (standard: 185, int32)."),
                        &mut st.draft.mapping.cdp_y,
                        true,
                    ) {
                        draft_changed = true;
                    }
                    ui.end_row();
                    if render_byte_loc_row(
                        ui,
                        "adv_cs_type",
                        crate::i18n::tr("Coord scalar:"),
                        crate::i18n::tr("Coordinate scalar byte location (standard: 71, int16)."),
                        &mut st.draft.mapping.coord_scalar,
                        true,
                    ) {
                        draft_changed = true;
                    }
                    ui.end_row();
                });
        });

    if draft_changed {
        st.dirty_since = Some(Instant::now());
    }
    if trigger_preview_now {
        st.dirty_since = None;
        st.preview = Some(vol.source.segy_preview_settings(st.draft));
    } else if let Some(since) = st.dirty_since {
        let delay = Duration::from_millis(250);
        if since.elapsed() >= delay {
            st.dirty_since = None;
            st.preview = Some(vol.source.segy_preview_settings(st.draft));
        } else {
            ui.ctx().request_repaint_after(delay - since.elapsed());
        }
    }

    // Live Preview Result
    ui.add_space(4.0);
    if let Some(ref prev_res) = st.preview {
        match prev_res {
            Ok(prev) => {
                let (badge_col, summary) = match &prev.grid {
                    PreviewGridKind::Regular3D { nx, ny } => (
                        Color32::from_rgb(24, 128, 56),
                        format!(
                            "3D regular grid: {nx} inlines × {ny} crosslines ({} traces, {})",
                            prev.n_traces,
                            prev.resolved_endian.label()
                        ),
                    ),
                    PreviewGridKind::Irregular3D { est_nx, est_ny } => (
                        Color32::from_rgb(180, 105, 0),
                        format!(
                            "3D irregular grid (est. {est_nx} × {est_ny}) — will build an index ({})",
                            prev.resolved_endian.label()
                        ),
                    ),
                    PreviewGridKind::Line2D { n_traces } => (
                        Color32::from_rgb(75, 85, 99),
                        format!(
                            "2D line ({n_traces} traces, {})",
                            prev.resolved_endian.label()
                        ),
                    ),
                    PreviewGridKind::Suspicious { reason } => (
                        Color32::from_rgb(190, 42, 42),
                        reason.clone(),
                    ),
                };
                ui.label(RichText::new(summary).size(11.0).strong().color(badge_col));

                if !prev.rows.is_empty() {
                    egui::Grid::new(("segy_preview_rows", vol_id))
                        .striped(true)
                        .spacing([8.0, 2.0])
                        .show(ui, |ui| {
                            for h in ["Trace", "IL", "XL", "CDP X", "CDP Y"] {
                                ui.label(RichText::new(h).strong().size(10.0));
                            }
                            ui.end_row();
                            for r in prev.rows.iter().take(6) {
                                ui.label(RichText::new(format!("#{}", r.trace_idx)).monospace().size(10.0));
                                ui.label(RichText::new(format!("{}", r.inline)).monospace().size(10.0));
                                ui.label(RichText::new(format!("{}", r.crossline)).monospace().size(10.0));
                                ui.label(RichText::new(format!("{}", r.cdp_x)).monospace().size(10.0));
                                ui.label(RichText::new(format!("{}", r.cdp_y)).monospace().size(10.0));
                                ui.end_row();
                            }
                        });
                }
            }
            Err(e) => {
                ui.label(
                    RichText::new(format!("Preview error: {e}"))
                        .size(11.0)
                        .color(Color32::from_rgb(190, 42, 42)),
                );
            }
        }
    }

    ui.add_space(4.0);
    ui.checkbox(&mut st.apply_to_folder, crate::i18n::tr("Use for all SEG-Y files in this folder"))
        .on_hover_text(crate::i18n::tr("Apply these header byte and byte-order settings as the default for all SEG-Y files in the current folder"));

    let valid = st.draft.validate().is_ok();
    let can_apply = valid && (st.draft != current_settings || st.apply_to_folder);
    ui.horizontal(|ui| {
        if ui
            .add_enabled(can_apply, egui::Button::new(crate::i18n::tr("Apply & Reopen")))
            .clicked()
        {
            outcome.apply_segy_settings = Some((st.draft, st.apply_to_folder));
        }
        if !current_settings.is_default()
            && ui
                .button(crate::i18n::tr("Reset to auto / standard"))
                .on_hover_text(crate::i18n::tr("Remove custom settings for this file and reopen with defaults"))
                .clicked()
        {
            outcome.reset_segy_settings = true;
        }
    });
}

pub fn render_headers_view(
    ui: &mut egui::Ui,
    vol: &mut SeismicVolume,
    selected_trace: &mut Option<usize>,
    trace_page: &mut usize,
    cached_trace: &mut Option<(u64, usize, TraceHeader, Vec<f32>)>,
    segy_editor: &mut Option<SegySettingsEditorState>,
    status_msg: &mut String,
) -> HeadersViewOutcome {
    const PAGE_SIZE: usize = 100;
    let total_pages = vol.n_traces.max(1).div_ceil(PAGE_SIZE);
    *trace_page = (*trace_page).min(total_pages.saturating_sub(1));

    let kind = vol.source.dataset_kind();
    let inspection = vol.source.inspect();
    let mut outcome = HeadersViewOutcome::default();

    let avail_r = ui.available_rect_before_wrap();
    let total_w = avail_r.width().max(480.0);
    let has_col2 = selected_trace.is_some();
    let split_id0 = ui.id().with("hdr_split_w0");
    let split_id1 = ui.id().with("hdr_split_w1");
    let mut w0: f32 = ui
        .ctx()
        .data(|d| d.get_temp(split_id0))
        .unwrap_or_else(|| if has_col2 { total_w * 0.34 } else { total_w * 0.42 });
    let mut w1: f32 = ui
        .ctx()
        .data(|d| d.get_temp(split_id1))
        .unwrap_or_else(|| if has_col2 { total_w * 0.40 } else { total_w - w0 - 6.0 });
    w0 = w0.clamp(200.0, (total_w - 220.0).max(200.0));
    if has_col2 {
        w1 = w1.clamp(220.0, (total_w - w0 - 180.0).max(220.0));
    } else {
        w1 = (total_w - w0 - 6.0).max(200.0);
    }

    let r0 = Rect::from_min_size(avail_r.min, Vec2::new(w0, avail_r.height()));
    let div0 = Rect::from_min_size(Pos2::new(r0.right(), avail_r.top()), Vec2::new(6.0, avail_r.height()));
    let div0_resp = ui.interact(div0, ui.id().with("hdr_div0"), egui::Sense::drag());
    if div0_resp.hovered() || div0_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if div0_resp.dragged() {
        w0 = (w0 + div0_resp.drag_delta().x).clamp(200.0, (total_w - 220.0).max(200.0));
        ui.ctx().data_mut(|d| d.insert_temp(split_id0, w0));
    }
    ui.painter().rect_filled(
        div0,
        0.0,
        if div0_resp.hovered() || div0_resp.dragged() {
            Color32::from_rgb(200, 215, 238)
        } else {
            Color32::from_rgb(225, 229, 236)
        },
    );

    let r1 = Rect::from_min_size(Pos2::new(div0.right(), avail_r.top()), Vec2::new(w1, avail_r.height()));
    let mut col0_ui = ui.new_child(egui::UiBuilder::new().max_rect(r0));
    let mut col1_ui = ui.new_child(egui::UiBuilder::new().max_rect(r1));
    let mut col2_ui_opt = if has_col2 {
        let div1 = Rect::from_min_size(Pos2::new(r1.right(), avail_r.top()), Vec2::new(6.0, avail_r.height()));
        let div1_resp = ui.interact(div1, ui.id().with("hdr_div1"), egui::Sense::drag());
        if div1_resp.hovered() || div1_resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if div1_resp.dragged() {
            w1 = (w1 + div1_resp.drag_delta().x).clamp(220.0, (total_w - w0 - 180.0).max(220.0));
            ui.ctx().data_mut(|d| d.insert_temp(split_id1, w1));
        }
        ui.painter().rect_filled(
            div1,
            0.0,
            if div1_resp.hovered() || div1_resp.dragged() {
                Color32::from_rgb(200, 215, 238)
            } else {
                Color32::from_rgb(225, 229, 236)
            },
        );
        let w2 = (avail_r.right() - div1.right()).max(160.0);
        let r2 = Rect::from_min_size(Pos2::new(div1.right(), avail_r.top()), Vec2::new(w2, avail_r.height()));
        Some(ui.new_child(egui::UiBuilder::new().max_rect(r2)))
    } else {
        None
    };
    {
        if kind == DatasetKind::Segy {
            col0_ui.group(|ui| {
                egui::ScrollArea::vertical()
                    .id_salt("hdr_col0_scroll")
                    .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(crate::i18n::tr("EBCDIC Textual Header"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let endian_tag = vol
                            .source
                            .segy_read_settings()
                            .map(|(_, e, _)| format!(" · {}", e.short_label()))
                            .unwrap_or_default();
                        ui.label(
                            RichText::new(format!(
                                "{}{} · {} · {}",
                                kind.label(),
                                endian_tag,
                                vol.backend_label(),
                                vol.geometry_status().label()
                            ))
                            .size(10.5)
                            .color(Color32::from_rgb(0, 76, 151)),
                        );
                    });
                });
                egui::ScrollArea::vertical()
                    .id_salt("ebcdic_scroll")
                    .max_height(150.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut vol.ebcdic_text)
                                .font(egui::TextStyle::Monospace)
                                .desired_rows(8)
                                .desired_width(f32::INFINITY),
                        );
                    });
                ui.add_space(6.0);
                let geom_default_open = vol.source.segy_detected_candidate().is_some()
                    || vol.geometry_status() == GeometryStatus::IrregularUnindexed
                    || vol
                        .source
                        .segy_read_settings()
                        .map(|(s, e, _)| !s.is_default() || e == Endian::Little)
                        .unwrap_or(false);
                egui::CollapsingHeader::new(RichText::new(crate::i18n::tr("Geometry & Byte Order")).strong())
                    .id_salt(("segy_geom_hdr", vol.source.id()))
                    .default_open(geom_default_open)
                    .show(ui, |ui| {
                        render_segy_geometry_panel(ui, vol, segy_editor, &mut outcome);
                    });
                ui.separator();
                ui.heading(crate::i18n::tr("Binary Header (400 bytes)"));
                egui::Grid::new("bin_hdr_grid")
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(crate::i18n::tr("Job ID:"));
                        ui.add(egui::DragValue::new(&mut vol.bin_header.job_id));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Line Number:"));
                        ui.add(egui::DragValue::new(&mut vol.bin_header.line_number));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Sample Interval (µs):"));
                        if ui
                            .add(egui::DragValue::new(&mut vol.bin_header.sample_interval_us))
                            .changed()
                        {
                            vol.dt_ms = (vol.bin_header.sample_interval_us.max(100) as f32) / 1000.0;
                        }
                        ui.end_row();
                        ui.label(crate::i18n::tr("Samples / Trace:"));
                        ui.label(format!("{}", vol.bin_header.samples_per_trace));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Data Sample Format:"));
                        ui.add(egui::DragValue::new(&mut vol.bin_header.data_sample_format).range(1..=16));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Measurement System (1=m, 2=ft):"));
                        ui.add(egui::DragValue::new(&mut vol.bin_header.measurement_system).range(1..=2));
                        ui.end_row();
                    });
                if ui.button(crate::i18n::tr("Apply Header Changes")).clicked() {
                    vol.bin_header.sync_to_raw();
                    *status_msg = "Updated EBCDIC & Binary headers in memory.".to_string();
                }

                ui.separator();
                egui::CollapsingHeader::new(
                    RichText::new(crate::i18n::tr("Header Filters")).strong(),
                )
                .default_open(
                    vol.source
                        .segy_multidim_info()
                        .map(|i| i.estimated_max_fold > 1)
                        .unwrap_or(false),
                )
                .show(ui, |ui| {
                    if render_segy_filter_panel(ui, vol, status_msg) {
                        outcome.filter_changed = true;
                    }
                });
                    });
            });
        } else {
            col0_ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.heading(crate::i18n::tr_structure_hierarchy(kind.label()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(&inspection.format_summary)
                                .size(10.5)
                                .color(Color32::from_rgb(0, 76, 151)),
                        );
                    });
                });
                ui.separator();
                egui::Grid::new("insp_struct_grid")
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong(crate::i18n::tr("Path / Node"));
                        ui.strong(crate::i18n::tr("Description"));
                        ui.end_row();
                        for (path, desc) in &inspection.structure_tree {
                            ui.label(RichText::new(path).monospace().strong());
                            ui.label(desc);
                            ui.end_row();
                        }
                    });

                ui.add_space(8.0);
                ui.heading(crate::i18n::tr("Properties & Coordinates"));
                egui::ScrollArea::vertical()
                    .id_salt("insp_props_scroll")
                    .max_height(210.0)
                    .show(ui, |ui| {
                        egui::Grid::new("insp_props_grid")
                            .num_columns(2)
                            .striped(true)
                            .show(ui, |ui| {
                                for (k, v) in &inspection.properties {
                                    ui.strong(k);
                                    ui.label(v);
                                    ui.end_row();
                                }
                            });
                    });

                if let Some(ref json) = inspection.raw_metadata_json {
                    ui.add_space(8.0);
                    ui.label(RichText::new(crate::i18n::tr("Metadata Attributes / Schema JSON (read-only)")).strong().size(12.5));
                    let mut json_ro = json.as_str();
                    egui::ScrollArea::vertical()
                        .id_salt("insp_json_scroll")
                        .max_height(220.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut json_ro)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_rows(12)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                }
            });
        }

        col1_ui.group(|ui| {
            let page_start = *trace_page * PAGE_SIZE;
            ui.horizontal(|ui| {
                let title = if kind == DatasetKind::Segy {
                    crate::i18n::tr_trace_headers_count(vol.n_traces)
                } else {
                    crate::i18n::tr_coord_index_count(vol.n_traces)
                };
                ui.label(RichText::new(title).strong().size(12.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(egui_phosphor::regular::CARET_RIGHT)
                        .on_hover_text(crate::i18n::tr("Next page"))
                        .clicked()
                        && *trace_page + 1 < total_pages
                    {
                        *trace_page += 1;
                    }
                    ui.label(
                        RichText::new(crate::i18n::tr_page(*trace_page + 1, total_pages))
                            .size(11.0),
                    );
                    if ui
                        .small_button(egui_phosphor::regular::CARET_LEFT)
                        .on_hover_text(crate::i18n::tr("Previous page"))
                        .clicked()
                        && *trace_page > 0
                    {
                        *trace_page -= 1;
                    }
                    if vol.n_traces > 0 {
                        let mut jump_val = selected_trace.unwrap_or(page_start).min(vol.n_traces - 1);
                        if ui
                            .add(
                                egui::DragValue::new(&mut jump_val)
                                    .range(0..=vol.n_traces - 1)
                                    .prefix("#"),
                            )
                            .on_hover_text(crate::i18n::tr("Jump to trace #"))
                            .changed()
                        {
                            *selected_trace = Some(jump_val);
                            *trace_page = jump_val / PAGE_SIZE;
                        }
                    }
                });
            });
            ui.label(
                RichText::new(crate::i18n::tr("Out-of-core paged view — click a row to load & inspect trace samples"))
                    .size(10.5)
                    .color(Color32::from_rgb(98, 108, 124)),
            );
            let page_hdrs = vol
                .read_trace_headers_page(page_start, PAGE_SIZE)
                .unwrap_or_default();
            egui::ScrollArea::both()
                .id_salt("trace_hdr_scroll")
                .max_height(520.0)
                .show(ui, |ui| {
                egui::Grid::new("trace_hdr_table").striped(false).show(ui, |ui| {
                    for h in ["#", "Seq", "Inline", "Xline", "CDP", "Offset", "CDP_X", "CDP_Y", "Elev"] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for (local_i, th) in page_hdrs.iter().enumerate() {
                        let ti = page_start + local_i;
                        let is_sel = *selected_trace == Some(ti);
                        let cells = [
                            ti as i32,
                            th.trace_seq_line,
                            th.inline_no,
                            th.crossline_no,
                            th.cdp,
                            th.offset,
                            th.cdp_x,
                            th.cdp_y,
                            th.receiver_elev,
                        ];
                        let mut row_clicked = false;
                        for v in cells {
                            let resp = ui.add(
                                egui::Button::new(
                                    RichText::new(format!("{v}"))
                                        .size(11.0)
                                        .color(if is_sel {
                                            Color32::from_rgb(0, 82, 164)
                                        } else {
                                            Color32::from_rgb(42, 49, 61)
                                        }),
                                )
                                .fill(if is_sel {
                                    Color32::from_rgb(220, 232, 248)
                                } else if local_i % 2 == 1 {
                                    Color32::from_rgb(246, 248, 251)
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .frame(false)
                                .min_size(Vec2::new(48.0, 18.0)),
                            );
                            if resp.clicked() {
                                row_clicked = true;
                            }
                        }
                        if row_clicked {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        ui.end_row();
                    }
                });
            });
        });

        if let Some(ti) = *selected_trace {
            if let Some(ref mut c2) = col2_ui_opt {
                render_trace_samples_col(c2, vol, selected_trace, cached_trace, ti);
            }
        }
    }
    outcome
}
