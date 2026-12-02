use crate::cube3d::Cube3DState;
use crate::dsp::{compute_amplitude_spectrum, resample_volume};
use crate::segy::{SeismicVolume, SliceAxis, TraceHeader};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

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
            "No trace geometry loaded.",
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
            ui.heading("DSP & Resampling");
            ui.separator();

            if ui.checkbox(agc_enabled, "Enable AGC").changed() {
                *need_reprocess = true;
            }
            ui.horizontal(|ui| {
                ui.label("Type:");
                if ui.radio_value(gagc_mode, false, "RMS AGC").changed() {
                    *need_reprocess = true;
                }
                if ui.radio_value(gagc_mode, true, "Gaussian AGC").changed() {
                    *need_reprocess = true;
                }
            });
            if ui
                .add(egui::Slider::new(agc_win_ms, 40.0..=600.0).text("Window (ms)"))
                .changed()
            {
                *need_reprocess = true;
            }

            ui.separator();
            if ui.checkbox(bp_enabled, "Bandpass Filter (Ormsby Hz)").changed() {
                *need_reprocess = true;
            }
            ui.horizontal(|ui| {
                ui.label("f1/f2/f3/f4:");
                for f in bp_freqs.iter_mut() {
                    if ui.add(egui::DragValue::new(f).speed(0.5).range(0.0..=250.0)).changed() {
                        *need_reprocess = true;
                    }
                }
            });

            ui.separator();
            ui.label(format!("Current dt: {:.2} ms  ({} samples)", vol.dt_ms, vol.nz));
            ui.horizontal(|ui| {
                ui.label("Target dt (ms):");
                ui.add(egui::DragValue::new(resample_dt).speed(0.25).range(0.25..=16.0));
                if ui.button("Resample & Apply").clicked() {
                    let resampled = resample_volume(vol, *resample_dt);
                    *vol = resampled;
                    *status_msg = format!("Resampled to {:.2} ms ({} samples)", vol.dt_ms, vol.nz);
                }
            });
            if ui.button("Save SEG-Y...").clicked() {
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
            ui.heading("Amplitude Spectrum (dB vs Hz)");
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
                    FontId::proportional(10.0),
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
                    FontId::proportional(10.0),
                    Color32::from_rgb(90, 98, 112),
                );
            }
        });
    });
}

pub fn render_headers_view(
    ui: &mut egui::Ui,
    vol: &mut SeismicVolume,
    selected_trace: &mut Option<usize>,
    trace_page: &mut usize,
    cached_trace: &mut Option<(u64, usize, TraceHeader, Vec<f32>)>,
    status_msg: &mut String,
) {
    const PAGE_SIZE: usize = 100;
    let total_pages = vol.n_traces.max(1).div_ceil(PAGE_SIZE);
    *trace_page = (*trace_page).min(total_pages.saturating_sub(1));

    let n_cols = if selected_trace.is_some() { 3 } else { 2 };
    ui.columns(n_cols, |cols| {
        cols[0].group(|ui| {
            ui.horizontal(|ui| {
                ui.heading("EBCDIC Textual Header");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} · {}", vol.backend_label(), vol.geometry_status().label()))
                            .size(10.5)
                            .color(Color32::from_rgb(0, 76, 151)),
                    );
                });
            });
            egui::ScrollArea::vertical()
                .id_salt("ebcdic_scroll")
                .max_height(260.0)
                .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut vol.ebcdic_text)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(14)
                        .desired_width(f32::INFINITY),
                );
            });
            ui.add_space(6.0);
            ui.heading("Binary Header (400 bytes)");
            egui::Grid::new("bin_hdr_grid").num_columns(2).striped(true).show(ui, |ui| {
                ui.label("Job ID:");
                ui.add(egui::DragValue::new(&mut vol.bin_header.job_id));
                ui.end_row();
                ui.label("Line Number:");
                ui.add(egui::DragValue::new(&mut vol.bin_header.line_number));
                ui.end_row();
                ui.label("Sample Interval (µs):");
                if ui.add(egui::DragValue::new(&mut vol.bin_header.sample_interval_us)).changed() {
                    vol.dt_ms = (vol.bin_header.sample_interval_us.max(100) as f32) / 1000.0;
                }
                ui.end_row();
                ui.label("Samples / Trace:");
                ui.label(format!("{}", vol.bin_header.samples_per_trace));
                ui.end_row();
                ui.label("Data Sample Format:");
                ui.add(egui::DragValue::new(&mut vol.bin_header.data_sample_format).range(1..=8));
                ui.end_row();
                ui.label("Measurement System (1=m, 2=ft):");
                ui.add(egui::DragValue::new(&mut vol.bin_header.measurement_system).range(1..=2));
                ui.end_row();
            });
            if ui.button("Apply Header Changes").clicked() {
                vol.bin_header.sync_to_raw();
                *status_msg = "Updated EBCDIC & Binary headers in memory.".to_string();
            }
        });

        cols[1].group(|ui| {
            let page_start = *trace_page * PAGE_SIZE;
            ui.horizontal(|ui| {
                ui.heading(format!("Trace Headers ({} traces)", vol.n_traces));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("▶").on_hover_text("Next page").clicked() && *trace_page + 1 < total_pages {
                        *trace_page += 1;
                    }
                    ui.label(
                        RichText::new(format!("Page {}/{}", *trace_page + 1, total_pages))
                            .size(11.0),
                    );
                    if ui.small_button("◀").on_hover_text("Previous page").clicked() && *trace_page > 0 {
                        *trace_page -= 1;
                    }
                });
            });
            ui.label(
                RichText::new("Out-of-core paged view — click a trace row to load & inspect its samples")
                    .size(10.5)
                    .color(Color32::GRAY),
            );
            let page_hdrs = vol
                .read_trace_headers_page(page_start, PAGE_SIZE)
                .unwrap_or_default();
            egui::ScrollArea::both()
                .id_salt("trace_hdr_scroll")
                .max_height(520.0)
                .show(ui, |ui| {
                egui::Grid::new("trace_hdr_table").striped(true).show(ui, |ui| {
                    for h in ["#", "Seq", "Inline", "Xline", "CDP", "Offset", "CDP_X", "CDP_Y", "Elev"] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for (local_i, th) in page_hdrs.iter().enumerate() {
                        let ti = page_start + local_i;
                        let is_sel = *selected_trace == Some(ti);
                        let fmt_cell = |v: i32| {
                            let txt = format!("{}", v);
                            if is_sel {
                                RichText::new(txt).background_color(Color32::from_rgb(153, 255, 102)).color(Color32::BLACK)
                            } else {
                                RichText::new(txt)
                            }
                        };
                        if ui.selectable_label(is_sel, fmt_cell(ti as i32)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.trace_seq_line)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.inline_no)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.crossline_no)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.cdp)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.offset)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.cdp_x)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.cdp_y)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        if ui.selectable_label(is_sel, fmt_cell(th.receiver_elev)).clicked() {
                            *selected_trace = if is_sel { None } else { Some(ti) };
                        }
                        ui.end_row();
                    }
                });
            });
        });

        if let Some(ti) = *selected_trace {
            if ti < vol.n_traces && cols.len() > 2 {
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
                    cols[2].group(|ui| {
                        ui.horizontal(|ui| {
                            ui.heading(format!("Trace #{} Values", th.trace_seq_line));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").on_hover_text("Close trace values").clicked() {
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
                                egui::Grid::new("trace_vals_grid").striped(true).num_columns(3).show(ui, |ui| {
                                    ui.strong("Sample");
                                    ui.strong("Z");
                                    ui.strong("Amplitude");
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
        }
    });
}
