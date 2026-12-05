use crate::dsp::{compute_clip_range, map_amplitude_to_rgb, normalize_range, ClipMode, Colormap};
use crate::segy::{SeismicVolume, Slice2D, SliceAxis};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};

pub struct Cube3DSlices<'a> {
    pub inline: Option<(&'a Slice2D, usize)>,
    pub xline: Option<(&'a Slice2D, usize)>,
    pub time: Option<(&'a Slice2D, usize)>,
    pub cut: Option<(&'a Slice2D, f32, f32, f32)>,
    pub loading: bool,
}

#[inline]
fn sample_slice_bilinear(slice: &Slice2D, u: f32, v: f32) -> f32 {
    if slice.cols == 0 || slice.rows == 0 || slice.data.is_empty() {
        return 0.0;
    }
    let fx = u.clamp(0.0, 1.0) * (slice.cols.saturating_sub(1) as f32);
    let fy = v.clamp(0.0, 1.0) * (slice.rows.saturating_sub(1) as f32);
    let x0 = (fx.floor() as usize).min(slice.cols - 1);
    let y0 = (fy.floor() as usize).min(slice.rows - 1);
    let x1 = (x0 + 1).min(slice.cols - 1);
    let y1 = (y0 + 1).min(slice.rows - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;

    let c00 = slice.data[x0 * slice.rows + y0];
    let c10 = slice.data[x1 * slice.rows + y0];
    let c01 = slice.data[x0 * slice.rows + y1];
    let c11 = slice.data[x1 * slice.rows + y1];

    let c0 = c00 * (1.0 - tx) + c10 * tx;
    let c1 = c01 * (1.0 - tx) + c11 * tx;
    c0 * (1.0 - ty) + c1 * ty
}

#[derive(Clone, Debug)]
pub struct Cube3DState {
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub zoom: f32,
    pub pan: Vec2,
    pub show_inline: bool,
    pub show_xline: bool,
    pub show_time: bool,
    pub show_cut: bool,
    pub show_box: bool,
    pub cutaway_mode: bool,
    pub cut_az_deg: f32,
    pub cut_dip_deg: f32,
    pub cut_offset: f32,
}

impl Default for Cube3DState {
    fn default() -> Self {
        Self {
            yaw_deg: -38.0,
            pitch_deg: 26.0,
            zoom: 1.15,
            pan: Vec2::ZERO,
            show_inline: true,
            show_xline: true,
            show_time: true,
            show_cut: false,
            show_box: true,
            cutaway_mode: false,
            cut_az_deg: 35.0,
            cut_dip_deg: 0.0,
            cut_offset: 0.0,
        }
    }
}

impl Cube3DState {
    pub fn reset_camera(&mut self) {
        self.yaw_deg = -38.0;
        self.pitch_deg = 26.0;
        self.zoom = 1.15;
        self.pan = Vec2::ZERO;
    }
}

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

struct TexQuad {
    pts: [Pos2; 4],
    uvs: [Pos2; 4],
    depth: f32,
}

#[derive(Clone)]
struct CachedCubeAtlas {
    key: u64,
    tex: egui::TextureHandle,
}

#[allow(clippy::too_many_arguments)]
fn rasterize_slice_tile(
    atlas: &mut [Color32],
    atlas_w: usize,
    tile_x: usize,
    tile_y: usize,
    tile_w: usize,
    tile_h: usize,
    slice: &Slice2D,
    lo: f32,
    hi: f32,
    gain: f32,
    pol: f32,
    cmap: Colormap,
) {
    for py in 0..tile_h {
        let v = if tile_h > 1 {
            py as f32 / (tile_h - 1) as f32
        } else {
            0.5
        };
        let row_off = (tile_y + py) * atlas_w + tile_x;
        for px in 0..tile_w {
            let u = if tile_w > 1 {
                px as f32 / (tile_w - 1) as f32
            } else {
                0.5
            };
            let amp = sample_slice_bilinear(slice, u, v);
            let norm = normalize_range(amp, lo, hi, gain) * pol;
            let rgb = map_amplitude_to_rgb(norm, cmap);
            atlas[row_off + px] = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        }
    }
}

fn project(p: Vec3, yaw: f32, pitch: f32, center: Pos2, scale: f32) -> (Pos2, f32) {
    // Rotate around Z (yaw), then around X (pitch)
    // Z-down in seismic time, so flip Z for screen Y
    let cy = yaw.to_radians().cos();
    let sy = yaw.to_radians().sin();
    let cp = pitch.to_radians().cos();
    let sp = pitch.to_radians().sin();

    let x1 = p.x * cy - p.y * sy;
    let y1 = p.x * sy + p.y * cy;
    let z1 = -p.z; // +z1 is up

    let y2 = y1 * cp - z1 * sp;
    let z2 = y1 * sp + z1 * cp;

    let cam_dist = 3.2f32;
    let denom = (cam_dist - y2).max(0.4);
    let persp = cam_dist / denom;

    let sx = center.x + x1 * scale * persp;
    let sy_scr = center.y - z2 * scale * persp;
    (Pos2::new(sx, sy_scr), y2)
}

#[allow(clippy::too_many_arguments)]
pub fn render_cube_3d(
    ui: &mut egui::Ui,
    pane_id: usize,
    rect: Rect,
    vol: &SeismicVolume,
    slices: &Cube3DSlices<'_>,
    state: &mut Cube3DState,
    inline_idx: usize,
    xline_idx: usize,
    time_idx: usize,
    active_axis: SliceAxis,
    cmap: Colormap,
    reversed_polarity: bool,
    true_aspect_ratio: bool,
    show_colorbar: bool,
    eff_range_out: &mut (f32, f32),
    gain: f32,
    clip_mode: ClipMode,
    clip_percentile: f32,
    clip_min: f32,
    clip_max: f32,
) -> bool {
    let colorbar_w = if show_colorbar && rect.width() > 220.0 { 74.0 } else { 0.0 };
    let cube_right = (rect.right() - colorbar_w).max(rect.left() + 80.0);
    let cube_rect = Rect::from_min_max(rect.min, Pos2::new(cube_right, rect.bottom()));

    let painter = ui.painter_at(cube_rect);
    painter.rect_filled(cube_rect, 0.0, Color32::from_rgb(248, 249, 252));

    let mut view_changed = false;
    let response = ui.interact(cube_rect, ui.id().with(("cube3d_canvas", pane_id)), egui::Sense::click_and_drag());

    // Mouse drag -> orbit (or middle/Cmd+drag -> pan)
    if response.dragged_by(egui::PointerButton::Primary) {
        let delta = response.drag_delta();
        if ui.input(|i| i.modifiers.shift) {
            state.pan += delta;
        } else {
            state.yaw_deg += delta.x * 0.45;
            state.pitch_deg = (state.pitch_deg + delta.y * 0.45).clamp(-85.0, 85.0);
        }
        view_changed = true;
    } else if response.dragged_by(egui::PointerButton::Secondary) || response.dragged_by(egui::PointerButton::Middle) {
        state.pan += response.drag_delta();
        view_changed = true;
    }

    // Trackpad gestures when hovered
    if response.hovered() {
        let (scroll, zoom_d, mods) = ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.modifiers));
        if (zoom_d - 1.0).abs() > 0.001 {
            state.zoom = (state.zoom * zoom_d).clamp(0.1, 50.0);
            view_changed = true;
        }
        if scroll != Vec2::ZERO {
            if mods.alt || mods.command {
                state.pan += scroll;
            } else if mods.shift && state.show_cut {
                state.cut_offset = (state.cut_offset + scroll.y * 0.002).clamp(-0.45, 0.45);
            } else {
                // Smooth two-finger orbit on MacBook trackpad
                state.yaw_deg += scroll.x * 0.32;
                state.pitch_deg = (state.pitch_deg - scroll.y * 0.32).clamp(-85.0, 85.0);
            }
            view_changed = true;
        }
    }

    let center = cube_rect.center() + state.pan;
    let scale = cube_rect.width().min(cube_rect.height()) * 0.52 * state.zoom;

    let (hx, hy, hz) = if true_aspect_ratio {
        let lx = vol.nx.max(1) as f32;
        let ly = vol.ny.max(1) as f32;
        let lz = vol.nz.max(1) as f32;
        let m = lx.max(ly).max(lz).max(1.0);
        ((0.5 * lx / m).max(0.05), (0.5 * ly / m).max(0.05), (0.5 * lz / m).max(0.05))
    } else {
        (0.5_f32, 0.5_f32, 0.5_f32)
    };
    let box_pt = |u: f32, v: f32, w: f32| Vec3::new((u - 0.5) * 2.0 * hx, (v - 0.5) * 2.0 * hy, (w - 0.5) * 2.0 * hz);

    let (lo, hi) = compute_clip_range(&vol.sampled_values, clip_mode, clip_percentile, clip_min, clip_max);
    *eff_range_out = (lo, hi);

    let eff_inline = slices.inline.map(|(_, i)| i).unwrap_or(inline_idx);
    let eff_xline = slices.xline.map(|(_, i)| i).unwrap_or(xline_idx);
    let eff_time = slices.time.map(|(_, i)| i).unwrap_or(time_idx);

    let u_inline = if vol.nx > 1 {
        eff_inline as f32 / (vol.nx - 1) as f32
    } else {
        0.5
    };
    let v_xline = if vol.ny > 1 {
        eff_xline as f32 / (vol.ny - 1) as f32
    } else {
        0.5
    };
    let w_time = if vol.nz > 1 {
        eff_time as f32 / (vol.nz - 1) as f32
    } else {
        0.5
    };

    // Build / reuse 2x2 GPU texture atlas (512x512 per slice -> 1024x1024 RGBA)
    const TILE: usize = 512;
    const ATLAS_W: usize = TILE * 2;
    const ATLAS_H: usize = TILE * 2;
    let pol = if reversed_polarity { -1.0_f32 } else { 1.0_f32 };

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    {
        use std::hash::Hash;
        vol.name.hash(&mut hasher);
        state.show_inline.hash(&mut hasher);
        state.show_xline.hash(&mut hasher);
        state.show_time.hash(&mut hasher);
        state.show_cut.hash(&mut hasher);
        eff_inline.hash(&mut hasher);
        eff_xline.hash(&mut hasher);
        eff_time.hash(&mut hasher);
        (cmap as u8).hash(&mut hasher);
        reversed_polarity.hash(&mut hasher);
        lo.to_bits().hash(&mut hasher);
        hi.to_bits().hash(&mut hasher);
        gain.to_bits().hash(&mut hasher);
        if let Some((sl, _)) = slices.inline {
            (sl.cols, sl.rows, sl.data.first().map(|v| v.to_bits()), sl.data.get(sl.data.len() / 2).map(|v| v.to_bits())).hash(&mut hasher);
        }
        if let Some((sl, _)) = slices.xline {
            (sl.cols, sl.rows, sl.data.first().map(|v| v.to_bits()), sl.data.get(sl.data.len() / 2).map(|v| v.to_bits())).hash(&mut hasher);
        }
        if let Some((sl, _)) = slices.time {
            (sl.cols, sl.rows, sl.data.first().map(|v| v.to_bits()), sl.data.get(sl.data.len() / 2).map(|v| v.to_bits())).hash(&mut hasher);
        }
        if let Some((sl, az, dip, off)) = slices.cut {
            (sl.cols, sl.rows, az.to_bits(), dip.to_bits(), off.to_bits()).hash(&mut hasher);
        }
    }
    let atlas_key = std::hash::Hasher::finish(&hasher);
    let cache_id = egui::Id::new(("cube3d_atlas_tex", pane_id));
    let cached: Option<CachedCubeAtlas> = ui.ctx().data_mut(|d| d.get_temp(cache_id));
    let atlas_tex = match cached {
        Some(c) if c.key == atlas_key => c.tex,
        _ => {
            let mut pixels = vec![Color32::WHITE; ATLAS_W * ATLAS_H];
            if state.show_inline {
                if let Some((sl, _)) = slices.inline {
                    rasterize_slice_tile(&mut pixels, ATLAS_W, 0, 0, TILE, TILE, sl, lo, hi, gain, pol, cmap);
                }
            }
            if state.show_xline {
                if let Some((sl, _)) = slices.xline {
                    rasterize_slice_tile(&mut pixels, ATLAS_W, TILE, 0, TILE, TILE, sl, lo, hi, gain, pol, cmap);
                }
            }
            if state.show_time {
                if let Some((sl, _)) = slices.time {
                    rasterize_slice_tile(&mut pixels, ATLAS_W, 0, TILE, TILE, TILE, sl, lo, hi, gain, pol, cmap);
                }
            }
            if state.show_cut {
                if let Some((sl, _, _, _)) = slices.cut {
                    rasterize_slice_tile(&mut pixels, ATLAS_W, TILE, TILE, TILE, TILE, sl, lo, hi, gain, pol, cmap);
                }
            }
            let img = egui::ColorImage {
                size: [ATLAS_W, ATLAS_H],
                pixels,
            };
            let tex = ui.ctx().load_texture(
                format!("cube3d_atlas_{pane_id}"),
                img,
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    cache_id,
                    CachedCubeAtlas {
                        key: atlas_key,
                        tex: tex.clone(),
                    },
                );
            });
            tex
        }
    };

    let mut quads: Vec<TexQuad> = Vec::with_capacity(6400);
    let res_u = 40usize;
    let res_v = 40usize;

    // Helper to push a subdivided textured slice quad grid mapped to an atlas quadrant
    let tile_uv = |tx: usize, ty: usize, u: f32, v: f32| -> Pos2 {
        let pad = 0.5 / ATLAS_W as f32;
        let base_u = (tx * TILE) as f32 / ATLAS_W as f32;
        let base_v = (ty * TILE) as f32 / ATLAS_H as f32;
        let span = (TILE as f32 - 1.0) / ATLAS_W as f32;
        Pos2::new(
            base_u + pad + u.clamp(0.0, 1.0) * span,
            base_v + pad + v.clamp(0.0, 1.0) * span,
        )
    };

    let mut add_textured_slice =
        |nu: usize, nv: usize, tx: usize, ty: usize, eval: &dyn Fn(f32, f32) -> (Vec3, f32, f32)| {
            for i in 0..nu {
                let s0 = i as f32 / nu as f32;
                let s1 = (i + 1) as f32 / nu as f32;
                for j in 0..nv {
                    let t0 = j as f32 / nv as f32;
                    let t1 = (j + 1) as f32 / nv as f32;

                    let (p00, u00, v00) = eval(s0, t0);
                    let (p10, u10, v10) = eval(s1, t0);
                    let (p11, u11, v11) = eval(s1, t1);
                    let (p01, u01, v01) = eval(s0, t1);

                    let (q0, d0) = project(p00, state.yaw_deg, state.pitch_deg, center, scale);
                    let (q1, d1) = project(p10, state.yaw_deg, state.pitch_deg, center, scale);
                    let (q2, d2) = project(p11, state.yaw_deg, state.pitch_deg, center, scale);
                    let (q3, d3) = project(p01, state.yaw_deg, state.pitch_deg, center, scale);

                    quads.push(TexQuad {
                        pts: [q0, q1, q2, q3],
                        uvs: [
                            tile_uv(tx, ty, u00, v00),
                            tile_uv(tx, ty, u10, v10),
                            tile_uv(tx, ty, u11, v11),
                            tile_uv(tx, ty, u01, v01),
                        ],
                        depth: 0.25 * (d0 + d1 + d2 + d3),
                    });
                }
            }
        };

    // 1. Inline slice (constant u = u_inline) -> tile (0, 0)
    if state.show_inline && slices.inline.is_some() {
        let u_max_v = if state.cutaway_mode { v_xline } else { 1.0 };
        if u_max_v > 0.005 {
            add_textured_slice(res_u, res_v, 0, 0, &|s, t| {
                let v = s * u_max_v;
                let w = t;
                (box_pt(u_inline, v, w), v, w)
            });
        }
    }

    // 2. Crossline slice (constant v = v_xline) -> tile (1, 0)
    if state.show_xline && slices.xline.is_some() {
        let u_max = if state.cutaway_mode { u_inline } else { 1.0 };
        if u_max > 0.005 {
            add_textured_slice(res_u, res_v, 1, 0, &|s, t| {
                let u = s * u_max;
                let w = t;
                (box_pt(u, v_xline, w), u, w)
            });
        }
    }

    // 3. Time slice (constant w = w_time) -> tile (0, 1)
    if state.show_time && slices.time.is_some() {
        add_textured_slice(res_u, res_v, 0, 1, &|s, t| {
            let u = s;
            let v = t;
            (box_pt(u, v, w_time), u, v)
        });
    }

    // 4. Arbitrary Cut Plane (oblique / vertical slice through the cube) -> tile (1, 1)
    if state.show_cut {
        if let Some((_, cut_az, cut_dip, cut_off)) = slices.cut {
            let az = cut_az.to_radians();
            let dip = cut_dip.to_radians();
            let dir_x = az.cos();
            let dir_y = az.sin();
            let norm_x = -dir_y;
            let norm_y = dir_x;
            let off = cut_off.clamp(-0.45, 0.45);
            let dip_shift = dip.tan() * 0.35;

            add_textured_slice(res_u, res_v, 1, 1, &|s, t| {
                let ss = s - 0.5;
                let w = t;
                let u = (0.5 + ss * dir_x + off * norm_x + (w - 0.5) * dip_shift * norm_x).clamp(0.0, 1.0);
                let v = (0.5 + ss * dir_y + off * norm_y + (w - 0.5) * dip_shift * norm_y).clamp(0.0, 1.0);
                (box_pt(u, v, w), s, t)
            });
        }
    }

    // Painter's algorithm sort: far (small y2) to near (large y2), emitted as one GPU mesh
    quads.sort_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));
    let mut mesh = egui::Mesh::with_texture(atlas_tex.id());
    mesh.vertices.reserve(quads.len() * 4);
    mesh.indices.reserve(quads.len() * 6);
    for q in &quads {
        let base = mesh.vertices.len() as u32;
        for k in 0..4 {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: q.pts[k],
                uv: q.uvs[k],
                color: Color32::WHITE,
            });
        }
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    painter.add(egui::Shape::mesh(mesh));

    // Highlight active slice / cut plane border
    let draw_plane_outline = |corners: [Vec3; 4], col: Color32, width: f32| {
        let p2: Vec<Pos2> = corners
            .iter()
            .map(|&c| project(c, state.yaw_deg, state.pitch_deg, center, scale).0)
            .collect();
        painter.add(egui::Shape::closed_line(p2, Stroke::new(width, col)));
    };

    if state.show_inline {
        let col = if active_axis == SliceAxis::Inline {
            Color32::from_rgb(0, 76, 151)
        } else {
            Color32::from_rgba_unmultiplied(80, 95, 115, 160)
        };
        let v_end = if state.cutaway_mode { v_xline } else { 1.0 };
        draw_plane_outline(
            [
                box_pt(u_inline, 0.0, 0.0),
                box_pt(u_inline, v_end, 0.0),
                box_pt(u_inline, v_end, 1.0),
                box_pt(u_inline, 0.0, 1.0),
            ],
            col,
            if active_axis == SliceAxis::Inline { 2.0 } else { 1.0 },
        );
    }

    if state.show_xline {
        let col = if active_axis == SliceAxis::Crossline {
            Color32::from_rgb(0, 76, 151)
        } else {
            Color32::from_rgba_unmultiplied(80, 95, 115, 160)
        };
        let u_end = if state.cutaway_mode { u_inline } else { 1.0 };
        draw_plane_outline(
            [
                box_pt(0.0, v_xline, 0.0),
                box_pt(u_end, v_xline, 0.0),
                box_pt(u_end, v_xline, 1.0),
                box_pt(0.0, v_xline, 1.0),
            ],
            col,
            if active_axis == SliceAxis::Crossline { 2.0 } else { 1.0 },
        );
    }

    if state.show_time {
        let col = if active_axis == SliceAxis::TimeSlice {
            Color32::from_rgb(0, 76, 151)
        } else {
            Color32::from_rgba_unmultiplied(80, 95, 115, 160)
        };
        draw_plane_outline(
            [
                box_pt(0.0, 0.0, w_time),
                box_pt(1.0, 0.0, w_time),
                box_pt(1.0, 1.0, w_time),
                box_pt(0.0, 1.0, w_time),
            ],
            col,
            if active_axis == SliceAxis::TimeSlice { 2.0 } else { 1.0 },
        );
    }

    if state.show_cut {
        let (eff_az, eff_dip, eff_off) = slices
            .cut
            .map(|(_, az, dip, off)| (az, dip, off))
            .unwrap_or((state.cut_az_deg, state.cut_dip_deg, state.cut_offset));
        let az = eff_az.to_radians();
        let dip = eff_dip.to_radians();
        let dir_x = az.cos();
        let dir_y = az.sin();
        let norm_x = -dir_y;
        let norm_y = dir_x;
        let off = eff_off.clamp(-0.45, 0.45);
        let dip_shift = dip.tan() * 0.35;
        let pt = |ss: f32, w: f32| {
            let u = (0.5 + ss * dir_x + off * norm_x + (w - 0.5) * dip_shift * norm_x).clamp(0.0, 1.0);
            let v = (0.5 + ss * dir_y + off * norm_y + (w - 0.5) * dip_shift * norm_y).clamp(0.0, 1.0);
            box_pt(u, v, w)
        };
        draw_plane_outline(
            [pt(-0.5, 0.0), pt(0.5, 0.0), pt(0.5, 1.0), pt(-0.5, 1.0)],
            Color32::from_rgb(235, 105, 30),
            2.2,
        );
    }

    // Cube wireframe bounding box + axis labels
    if state.show_box {
        let corners = [
            Vec3::new(-hx, -hy, -hz),
            Vec3::new(hx, -hy, -hz),
            Vec3::new(hx, hy, -hz),
            Vec3::new(-hx, hy, -hz),
            Vec3::new(-hx, -hy, hz),
            Vec3::new(hx, -hy, hz),
            Vec3::new(hx, hy, hz),
            Vec3::new(-hx, hy, hz),
        ];
        let edges = [
            (0, 1), (1, 2), (2, 3), (3, 0),
            (4, 5), (5, 6), (6, 7), (7, 4),
            (0, 4), (1, 5), (2, 6), (3, 7),
        ];
        let box_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 120, 138, 160));
        for (a, b) in edges {
            let (pa, _) = project(corners[a], state.yaw_deg, state.pitch_deg, center, scale);
            let (pb, _) = project(corners[b], state.yaw_deg, state.pitch_deg, center, scale);
            painter.line_segment([pa, pb], box_stroke);
        }

        // Axis labels
        let font = FontId::proportional(11.0);
        let label_col = Color32::from_rgb(60, 68, 82);
        let (p_il, _) = project(Vec3::new(0.0, -hy - 0.08, hz + 0.05), state.yaw_deg, state.pitch_deg, center, scale);
        let (p_xl, _) = project(Vec3::new(hx + 0.08, 0.0, hz + 0.05), state.yaw_deg, state.pitch_deg, center, scale);
        let (p_tm, _) = project(Vec3::new(-hx + 0.02, -hy + 0.02, 0.0), state.yaw_deg, state.pitch_deg, center, scale);
        painter.text(p_il, egui::Align2::CENTER_CENTER, format!("{} ({})", crate::i18n::tr("Inline"), vol.nx), font.clone(), label_col);
        painter.text(p_xl, egui::Align2::CENTER_CENTER, format!("{} ({})", crate::i18n::tr("Crossline"), vol.ny), font.clone(), label_col);
        painter.text(p_tm, egui::Align2::LEFT_CENTER, format!("Z ({:.0})", vol.nz as f32 * vol.dt_ms), font, label_col);
    }

    // Bottom-right status pill
    let loading_suffix = if slices.loading { "  |  Loading..." } else { "" };
    let pill_text = format!(
        "IL: {}  XL: {}  Z: {:.0}  |  Yaw {:.0}° Pitch {:.0}°{}",
        vol.inline_values.get(inline_idx).copied().unwrap_or(1),
        vol.xline_values.get(xline_idx).copied().unwrap_or(1),
        vol.t0_ms + time_idx as f32 * vol.dt_ms,
        state.yaw_deg,
        state.pitch_deg,
        loading_suffix
    );
    let pill_fg = Color32::from_rgb(55, 62, 74);
    let pill_galley = painter.layout_no_wrap(pill_text, FontId::proportional(11.0), pill_fg);
    let pill_rect = Rect::from_min_size(
        Pos2::new(cube_rect.right() - pill_galley.size().x - 24.0, cube_rect.bottom() - 28.0),
        Vec2::new(pill_galley.size().x + 14.0, 20.0),
    );
    painter.rect(
        pill_rect,
        4.0,
        Color32::from_rgba_unmultiplied(255, 255, 255, 230),
        Stroke::new(1.0_f32, Color32::from_rgb(214, 220, 230)),
    );
    painter.galley(pill_rect.min + Vec2::new(7.0, 3.0), pill_galley, pill_fg);

    if colorbar_w > 0.0 {
        let cb_panel = Rect::from_min_max(Pos2::new(cube_right, rect.top()), rect.max);
        crate::seismic2d::draw_single_colorbar_panel(
            ui,
            cb_panel,
            &vol.name,
            cmap,
            reversed_polarity,
            (lo, hi),
            gain,
        );
    }
    view_changed
}
