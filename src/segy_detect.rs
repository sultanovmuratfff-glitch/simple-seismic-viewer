use std::collections::{BTreeSet, HashMap, HashSet};

use crate::segy::{
    read_i16_endian, BinaryHeader, ByteLoc, Endian, HeaderInt, SegyHeaderMapping, TraceHeader,
};

pub const SEGY_FILE_HEADER_BYTES: u64 = 3600;
pub const TRACE_HEADER_BYTES: usize = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndianSource {
    Rev2Marker,
    HeaderHeuristic,
    FallbackBig,
}

impl EndianSource {
    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            EndianSource::Rev2Marker => "SEG-Y rev2 marker",
            EndianSource::HeaderHeuristic => "auto-detected",
            EndianSource::FallbackBig => "default",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndianGuess {
    pub endian: Endian,
    pub source: EndianSource,
    pub confident: bool,
}

/// Supported SEG-Y data sample format codes and their byte width per sample.
pub fn bytes_per_sample_for_format(fmt: i16) -> Result<usize, String> {
    match fmt {
        1 | 2 | 5 | 10 => Ok(4), // IBM f32, i32, IEEE f32, u32
        3 | 11 => Ok(2),         // i16, u16
        6 | 9 | 12 => Ok(8),     // IEEE f64, i64, u64
        8 | 16 => Ok(1),         // i8, u8
        4 => Err("Sample format 4 (fixed-point with gain) is not supported.".to_string()),
        7 => Err("Sample format 7 (24-bit integer) is not supported.".to_string()),
        15 => Err("Sample format 15 (24-bit unsigned integer) is not supported.".to_string()),
        _ => Err(format!("Unsupported SEG-Y sample format code: {fmt}")),
    }
}

pub fn sample_format_name(fmt: i16) -> &'static str {
    match fmt {
        1 => "IBM 32-bit float",
        2 => "32-bit signed integer",
        3 => "16-bit signed integer",
        5 => "IEEE 32-bit float",
        6 => "IEEE 64-bit float",
        8 => "8-bit signed integer",
        9 => "64-bit signed integer",
        10 => "32-bit unsigned integer",
        11 => "16-bit unsigned integer",
        12 => "64-bit unsigned integer",
        16 => "8-bit unsigned integer",
        _ => "Unknown",
    }
}

/// Compute the byte offset where trace data begins (3600 + extended textual headers if valid).
pub fn trace_data_start_offset(bin: &BinaryHeader, file_len: u64) -> u64 {
    let ext = bin.extended_header_bytes();
    if ext > 0 && SEGY_FILE_HEADER_BYTES.saturating_add(ext) < file_len {
        SEGY_FILE_HEADER_BYTES + ext
    } else {
        SEGY_FILE_HEADER_BYTES
    }
}

fn score_endian_hypothesis(
    bin_raw: &[u8; 400],
    file_len: u64,
    first_trace_hdr: Option<&[u8; 240]>,
    endian: Endian,
) -> i32 {
    let bin = BinaryHeader::from_bytes_endian(*bin_raw, endian);
    let mut score = 0i32;

    let bps_opt = bytes_per_sample_for_format(bin.data_sample_format).ok();
    if bps_opt.is_some() {
        score += 10;
    } else {
        score -= 20;
    }

    if bin.samples_per_trace > 0 {
        score += 4;
    } else {
        score -= 10;
    }

    if (50..=16_000).contains(&bin.sample_interval_us) {
        score += 4;
    } else if bin.sample_interval_us < 0 {
        score -= 6;
    }

    if matches!(bin.measurement_system, 0..=2) {
        score += 2;
    }

    if let Some(bps) = bps_opt {
        if bin.samples_per_trace > 0 {
            let trace_bytes = (TRACE_HEADER_BYTES + (bin.samples_per_trace as usize) * bps) as u64;
            let data_start = trace_data_start_offset(&bin, file_len);
            if file_len >= data_start + trace_bytes {
                let rem_ext = (file_len - data_start) % trace_bytes;
                let rem_base = (file_len - SEGY_FILE_HEADER_BYTES) % trace_bytes;
                if rem_ext == 0 {
                    score += 6;
                } else if rem_base == 0 {
                    score += 5;
                }
            }
        }
    }

    if let Some(th_raw) = first_trace_hdr {
        let th_ns = read_i16_endian(th_raw, 114, endian);
        let th_dt = read_i16_endian(th_raw, 116, endian);
        if bin.samples_per_trace > 0 && th_ns == bin.samples_per_trace {
            score += 5;
        }
        if bin.sample_interval_us > 0 && th_dt == bin.sample_interval_us {
            score += 3;
        }
    }

    score
}

/// Detect SEG-Y byte order from the 400-byte binary header, file length, and optional first trace header.
pub fn detect_endianness(
    bin_raw: &[u8; 400],
    file_len: u64,
    first_trace_hdr: Option<&[u8; 240]>,
) -> EndianGuess {
    // 1. SEG-Y Rev 2.0 endianness constant at file bytes 3297..3300 (binary header offset 96..100).
    let marker = &bin_raw[96..100];
    if marker == [0x01, 0x02, 0x03, 0x04] {
        return EndianGuess {
            endian: Endian::Big,
            source: EndianSource::Rev2Marker,
            confident: true,
        };
    }
    if marker == [0x04, 0x03, 0x02, 0x01] {
        return EndianGuess {
            endian: Endian::Little,
            source: EndianSource::Rev2Marker,
            confident: true,
        };
    }

    // 2. Heuristic scoring on binary header + file size + first trace header.
    let score_be = score_endian_hypothesis(bin_raw, file_len, first_trace_hdr, Endian::Big);
    let score_le = score_endian_hypothesis(bin_raw, file_len, first_trace_hdr, Endian::Little);

    if score_le > score_be && score_le >= 10 {
        EndianGuess {
            endian: Endian::Little,
            source: EndianSource::HeaderHeuristic,
            confident: score_le - score_be >= 6,
        }
    } else if score_be > score_le && score_be >= 10 {
        EndianGuess {
            endian: Endian::Big,
            source: EndianSource::HeaderHeuristic,
            confident: score_be - score_le >= 6,
        }
    } else {
        EndianGuess {
            endian: Endian::Big,
            source: EndianSource::FallbackBig,
            confident: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeometryCandidate {
    pub inline: ByteLoc,
    pub crossline: ByteLoc,
    pub est_nx: usize,
    pub est_ny: usize,
    pub score: f32,
    pub confidence: f32,
}

impl GeometryCandidate {
    pub fn apply_to(&self, base: SegyHeaderMapping) -> SegyHeaderMapping {
        SegyHeaderMapping {
            inline: self.inline,
            crossline: self.crossline,
            ..base
        }
    }
}

#[derive(Clone, Debug)]
pub struct PreviewRow {
    pub trace_idx: usize,
    pub inline: i32,
    pub crossline: i32,
    pub cdp_x: i32,
    pub cdp_y: i32,
    pub coord_scalar: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewGridKind {
    Regular3D { nx: usize, ny: usize },
    Irregular3D { est_nx: usize, est_ny: usize },
    Line2D { n_traces: usize },
    Suspicious { reason: String },
}

#[derive(Clone, Debug)]
pub struct SettingsPreview {
    pub resolved_endian: Endian,
    pub endian_source: EndianSource,
    pub n_traces: usize,
    pub sample_format: i16,
    pub extended_headers: i16,
    pub rows: Vec<PreviewRow>,
    pub grid: PreviewGridKind,
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn estimate_axis_count(vals: &[i32]) -> Option<(usize, i64)> {
    let mut uniq: BTreeSet<i32> = BTreeSet::new();
    for &v in vals {
        uniq.insert(v);
    }
    if uniq.len() < 2 {
        return None;
    }
    let min_v = *uniq.iter().next()? as i64;
    let max_v = *uniq.iter().next_back()? as i64;
    let span = max_v - min_v;
    if span <= 0 || span > 10_000_000 {
        return None;
    }
    let mut step = 0i64;
    let mut prev: Option<i64> = None;
    for &v in &uniq {
        let vi = v as i64;
        if let Some(p) = prev {
            let d = vi - p;
            if d > 0 {
                step = if step == 0 { d } else { gcd_i64(step, d) };
            }
        }
        prev = Some(vi);
    }
    if step <= 0 {
        return None;
    }
    let est = (span / step) + 1;
    if !(2..=500_000).contains(&est) {
        return None;
    }
    Some((est as usize, step))
}

fn is_coordinate_or_meta_offset(byte_1based: u16) -> bool {
    matches!(
        byte_1based,
        29..=36 | 41..=120 | 181 | 185
    )
}

fn is_unlikely_grid_offset(byte_1based: u16) -> bool {
    // Trace sequence numbers (1, 5) are rarely crosslines, though byte 5 is sometimes used for inline.
    // Elevations, scalars, delays, sample counts, dates (29..=180) are almost never IL/XL.
    matches!(byte_1based, 29..=180)
}

struct FieldSample {
    loc: ByteLoc,
    values: Vec<i32>,
    est_count: usize,
    step: i64,
    max_abs: i64,
    non_negative: bool,
}

fn candidate_byte_locs() -> Vec<ByteLoc> {
    let mut locs = Vec::new();
    // All 4-byte aligned offsets (1, 5, 9, ..., 237) as I32
    let mut b = 1u16;
    while b <= 237 {
        locs.push(ByteLoc::i32_at(b));
        b += 4;
    }
    // Common non-4-byte-aligned or I16 offsets (e.g. 189/191/193/195, 9/11/13/17/21/23, 181..239)
    for b in (1u16..=239).step_by(2) {
        if !is_unlikely_grid_offset(b) {
            locs.push(ByteLoc::i16_at(b));
        }
    }
    locs
}

/// Score a pair of sampled header fields as `(inline, crossline)` where inline is the slow axis
/// and crossline is the fast axis.
fn score_ordered_pair(
    il: &FieldSample,
    xl: &FieldSample,
    trace_indices: &[usize],
    total_traces: usize,
) -> Option<GeometryCandidate> {
    let n = trace_indices.len();
    if n < 4 {
        return None;
    }
    // Reject overlapping byte ranges.
    let il_start = il.loc.byte_1based as usize;
    let il_end = il_start + il.loc.kind.byte_width();
    let xl_start = xl.loc.byte_1based as usize;
    let xl_end = xl_start + xl.loc.kind.byte_width();
    if il_start < xl_end && xl_start < il_end {
        return None;
    }

    // Check pair uniqueness: in a 3D post-stack cube, (il, xl) pairs across distinct traces should be unique.
    let mut seen_pairs: HashSet<(i32, i32)> = HashSet::with_capacity(n);
    let mut dup_count = 0usize;
    for i in 0..n {
        if !seen_pairs.insert((il.values[i], xl.values[i])) {
            dup_count += 1;
        }
    }
    let dup_ratio = dup_count as f32 / n as f32;
    if dup_ratio > 0.35 {
        return None;
    }

    // Check grid product vs total_traces.
    let grid_prod = (il.est_count as f64) * (xl.est_count as f64);
    let ratio = grid_prod / (total_traces.max(1) as f64);
    if !(0.25..=4.0).contains(&ratio) {
        return None;
    }

    // Check consecutive-trace progression (il constant while xl steps).
    let mut consec_pairs = 0usize;
    let mut il_same_xl_step = 0usize;
    let mut il_changes = 0usize;
    for i in 0..n - 1 {
        if trace_indices[i + 1] == trace_indices[i] + 1 {
            consec_pairs += 1;
            let dil = il.values[i + 1] - il.values[i];
            let dxl = xl.values[i + 1] - xl.values[i];
            if dil == 0 && dxl != 0 {
                il_same_xl_step += 1;
            } else if dil != 0 {
                il_changes += 1;
            }
        }
    }

    let mut score = 0.0f32;

    // 1. Grid size match to total_traces (up to 40 pts).
    let log_err = (ratio.ln().abs()) as f32;
    score += (40.0 * (-log_err * 2.5).exp()).clamp(0.0, 40.0);

    // 2. Uniqueness of (il, xl) pairs (up to 25 pts).
    score += 25.0 * (1.0 - dup_ratio).powi(2);

    // 3. Slow/fast axis progression on consecutive traces (up to 25 pts).
    if consec_pairs >= 4 {
        let same_frac = il_same_xl_step as f32 / consec_pairs as f32;
        let change_frac = il_changes as f32 / consec_pairs as f32;
        if same_frac > 0.5 && change_frac < 0.5 {
            score += 25.0 * same_frac;
        } else {
            // Still possible if lines are very short, small partial credit.
            score += 5.0 * same_frac;
        }
    } else {
        score += 10.0;
    }

    // 4. Clean integer properties: small steps, non-negative, not UTM-like coordinates.
    if il.non_negative && xl.non_negative {
        score += 4.0;
    }
    if il.step <= 10 && xl.step <= 10 {
        score += 4.0;
    } else if il.step > 50 || xl.step > 50 {
        score -= 8.0;
    }
    if il.max_abs <= 100_000 && xl.max_abs <= 100_000 {
        score += 3.0;
    } else {
        score -= 10.0;
    }

    // 5. Prefer I32 over I16 (avoids BE/LE sub-slice aliasing), and penalize coordinate/meta offsets.
    if il.loc.kind == HeaderInt::I32 {
        score += 2.0;
    }
    if xl.loc.kind == HeaderInt::I32 {
        score += 2.0;
    }
    if is_coordinate_or_meta_offset(il.loc.byte_1based) {
        score -= 12.0;
    }
    if is_coordinate_or_meta_offset(xl.loc.byte_1based) {
        score -= 12.0;
    }
    if il.loc.byte_1based == 1 || xl.loc.byte_1based == 1 {
        score -= 10.0;
    }

    let confidence = (score / 100.0).clamp(0.0, 1.0);
    Some(GeometryCandidate {
        inline: il.loc,
        crossline: xl.loc,
        est_nx: il.est_count,
        est_ny: xl.est_count,
        score,
        confidence,
    })
}

/// Automatically scan sampled trace headers to find likely `(Inline, Crossline)` byte locations.
///
/// `samples` should include a mix of consecutive traces (e.g., first ~256–512 traces) and
/// evenly strided traces across `0..total_traces` so both axes' full ranges and fast/slow stepping
/// are visible.
pub fn detect_geometry_bytes(
    samples: &[(usize, [u8; 240])],
    total_traces: usize,
    endian: Endian,
) -> Vec<GeometryCandidate> {
    if samples.len() < 8 || total_traces < 4 {
        return Vec::new();
    }

    let trace_indices: Vec<usize> = samples.iter().map(|(i, _)| *i).collect();

    // Extract surviving candidate fields, deduplicating identical value sequences (preferring I32).
    let mut fields: Vec<FieldSample> = Vec::new();
    let mut seen_sigs: HashMap<(usize, i32, i32, i32), usize> = HashMap::new();

    for loc in candidate_byte_locs() {
        let values: Vec<i32> = samples
            .iter()
            .map(|(_, raw)| loc.read_i32(raw, endian))
            .collect();

        let Some((est_count, step)) = estimate_axis_count(&values) else {
            continue;
        };
        // A field that is unique on every single sampled trace (like trace sequence #) cannot be an axis
        // unless the survey has almost as many lines as sampled traces — guard against 1..N monotonic seq.
        let uniq_sample: HashSet<i32> = values.iter().copied().collect();
        if uniq_sample.len() == samples.len() && samples.len() >= 16 {
            continue;
        }

        let max_abs = values.iter().map(|&v| (v as i64).abs()).max().unwrap_or(0);
        let non_negative = values.iter().all(|&v| v >= 0);

        // Dedup signature: (est_count, first, mid, last) — if exact values match an earlier I32, skip I16 alias.
        let sig = (
            est_count,
            values[0],
            values[values.len() / 2],
            values[values.len() - 1],
        );
        if let Some(&prev_idx) = seen_sigs.get(&sig) {
            if fields[prev_idx].values == values {
                // Keep I32 over I16 (I32 locs come first in candidate_byte_locs).
                continue;
            }
        }
        let idx = fields.len();
        seen_sigs.insert(sig, idx);
        fields.push(FieldSample {
            loc,
            values,
            est_count,
            step,
            max_abs,
            non_negative,
        });
    }

    let mut candidates: Vec<GeometryCandidate> = Vec::new();
    for i in 0..fields.len() {
        for j in 0..fields.len() {
            if i == j {
                continue;
            }
            if let Some(c) = score_ordered_pair(&fields[i], &fields[j], &trace_indices, total_traces)
            {
                if c.confidence >= 0.45 {
                    candidates.push(c);
                }
            }
        }
    }

    candidates.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.inline.byte_1based.cmp(&b.inline.byte_1based))
            .then_with(|| a.crossline.byte_1based.cmp(&b.crossline.byte_1based))
    });

    // If the top two candidates are nearly tied, reduce top confidence slightly so callers know it's ambiguous.
    if candidates.len() >= 2 {
        let gap = candidates[0].score - candidates[1].score;
        if gap < 3.0 {
            candidates[0].confidence = (candidates[0].confidence * 0.75).clamp(0.0, 1.0);
        }
    }

    candidates.truncate(5);
    candidates
}

/// Build a quick preview summary from sampled trace headers decoded with a given mapping & endianness.
pub fn summarize_preview_headers(
    samples: &[(usize, [u8; 240])],
    total_traces: usize,
    mapping: &SegyHeaderMapping,
    endian: Endian,
) -> (Vec<PreviewRow>, PreviewGridKind) {
    let mut rows = Vec::with_capacity(samples.len().min(12));
    let mut ils = Vec::with_capacity(samples.len());
    let mut xls = Vec::with_capacity(samples.len());

    for &(ti, ref raw) in samples {
        let th = TraceHeader::from_bytes_with(*raw, mapping, endian);
        ils.push(th.inline_no);
        xls.push(th.crossline_no);
        if rows.len() < 12 {
            rows.push(PreviewRow {
                trace_idx: ti,
                inline: th.inline_no,
                crossline: th.crossline_no,
                cdp_x: th.cdp_x,
                cdp_y: th.cdp_y,
                coord_scalar: th.coord_scalar,
            });
        }
    }

    let il_est = estimate_axis_count(&ils);
    let xl_est = estimate_axis_count(&xls);

    let grid = match (il_est, xl_est) {
        (Some((est_nx, _)), Some((est_ny, _))) => {
            let prod = (est_nx as u64).saturating_mul(est_ny as u64);
            if prod == total_traces as u64 {
                PreviewGridKind::Regular3D {
                    nx: est_nx,
                    ny: est_ny,
                }
            } else if prod > 0 {
                let ratio = prod as f64 / (total_traces.max(1) as f64);
                if (0.5..=2.5).contains(&ratio) {
                    PreviewGridKind::Irregular3D { est_nx, est_ny }
                } else {
                    PreviewGridKind::Suspicious {
                        reason: format!(
                            "Estimated {est_nx} × {est_ny} grid does not match {total_traces} traces — check byte offsets"
                        ),
                    }
                }
            } else {
                PreviewGridKind::Line2D {
                    n_traces: total_traces,
                }
            }
        }
        _ => {
            let il_const = ils.iter().all(|&v| v == ils[0]);
            let xl_const = xls.iter().all(|&v| v == xls[0]);
            if il_const && xl_const {
                PreviewGridKind::Suspicious {
                    reason: format!(
                        "Bytes {}/{} are constant ({}/{}) across sampled traces — try Detect automatically",
                        mapping.inline.byte_1based,
                        mapping.crossline.byte_1based,
                        ils.first().copied().unwrap_or(0),
                        xls.first().copied().unwrap_or(0),
                    ),
                }
            } else {
                PreviewGridKind::Line2D {
                    n_traces: total_traces,
                }
            }
        }
    };

    (rows, grid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segy::{EndianChoice, SegyReadSettings};

    fn make_bin_header(endian: Endian, fmt: i16, ns: i16, dt_us: i16, ext_hdrs: i16) -> [u8; 400] {
        let mut raw = [0u8; 400];
        let write_i16 = |buf: &mut [u8], off: usize, v: i16| {
            let b = match endian {
                Endian::Big => v.to_be_bytes(),
                Endian::Little => v.to_le_bytes(),
            };
            buf[off..off + 2].copy_from_slice(&b);
        };
        write_i16(&mut raw, 16, dt_us);
        write_i16(&mut raw, 20, ns);
        write_i16(&mut raw, 24, fmt);
        write_i16(&mut raw, 54, 1); // meters
        write_i16(&mut raw, 304, ext_hdrs);
        raw
    }

    #[allow(clippy::too_many_arguments)]
    fn make_trace_hdr_with_grid(
        endian: Endian,
        il_loc: ByteLoc,
        xl_loc: ByteLoc,
        il: i32,
        xl: i32,
        seq: i32,
        cdp_x: i32,
        cdp_y: i32,
    ) -> [u8; 240] {
        let mut raw = [0u8; 240];
        let write_loc = |buf: &mut [u8; 240], loc: ByteLoc, v: i32| {
            let off = (loc.byte_1based - 1) as usize;
            match loc.kind {
                HeaderInt::I32 => {
                    let b = match endian {
                        Endian::Big => v.to_be_bytes(),
                        Endian::Little => v.to_le_bytes(),
                    };
                    buf[off..off + 4].copy_from_slice(&b);
                }
                HeaderInt::I16 => {
                    let b = match endian {
                        Endian::Big => (v as i16).to_be_bytes(),
                        Endian::Little => (v as i16).to_le_bytes(),
                    };
                    buf[off..off + 2].copy_from_slice(&b);
                }
            }
        };
        write_loc(&mut raw, ByteLoc::i32_at(1), seq);
        write_loc(&mut raw, ByteLoc::i32_at(181), cdp_x);
        write_loc(&mut raw, ByteLoc::i32_at(185), cdp_y);
        write_loc(&mut raw, il_loc, il);
        write_loc(&mut raw, xl_loc, xl);
        raw
    }

    #[test]
    fn detect_endianness_rev2_marker() {
        let mut bin = [0u8; 400];
        bin[96..100].copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);
        let g = detect_endianness(&bin, 3600 + 2048, None);
        assert_eq!(g.endian, Endian::Big);
        assert_eq!(g.source, EndianSource::Rev2Marker);
        assert!(g.confident);

        bin[96..100].copy_from_slice(&[0x04, 0x03, 0x02, 0x01]);
        let g = detect_endianness(&bin, 3600 + 2048, None);
        assert_eq!(g.endian, Endian::Little);
        assert_eq!(g.source, EndianSource::Rev2Marker);
        assert!(g.confident);
    }

    #[test]
    fn detect_endianness_heuristic_be_and_le() {
        let bin_be = make_bin_header(Endian::Big, 5, 500, 2000, 0);
        let file_len = 3600 + 100 * (240 + 500 * 4);
        let g_be = detect_endianness(&bin_be, file_len, None);
        assert_eq!(g_be.endian, Endian::Big);
        assert_eq!(g_be.source, EndianSource::HeaderHeuristic);
        assert!(g_be.confident);

        let bin_le = make_bin_header(Endian::Little, 5, 500, 2000, 0);
        let g_le = detect_endianness(&bin_le, file_len, None);
        assert_eq!(g_le.endian, Endian::Little);
        assert_eq!(g_le.source, EndianSource::HeaderHeuristic);
        assert!(g_le.confident);

        let bin_le_ibm = make_bin_header(Endian::Little, 1, 250, 4000, 0);
        let file_len_ibm = 3600 + 64 * (240 + 250 * 4);
        let g_ibm = detect_endianness(&bin_le_ibm, file_len_ibm, None);
        assert_eq!(g_ibm.endian, Endian::Little);
        assert!(g_ibm.confident);
    }

    #[test]
    fn detect_endianness_ambiguous_falls_back_to_big() {
        let bin = [0u8; 400];
        let g = detect_endianness(&bin, 3600, None);
        assert_eq!(g.endian, Endian::Big);
        assert_eq!(g.source, EndianSource::FallbackBig);
        assert!(!g.confident);
    }

    #[test]
    fn detect_geometry_bytes_finds_nonstandard_9_21_be_and_17_13_le() {
        for (endian, il_loc, xl_loc) in [
            (Endian::Big, ByteLoc::i32_at(9), ByteLoc::i32_at(21)),
            (Endian::Little, ByteLoc::i32_at(17), ByteLoc::i32_at(13)),
        ] {
            let nx = 12usize;
            let ny = 15usize;
            let mut samples = Vec::new();
            let mut ti = 0usize;
            for ix in 0..nx {
                for iy in 0..ny {
                    let hdr = make_trace_hdr_with_grid(
                        endian,
                        il_loc,
                        xl_loc,
                        100 + ix as i32,
                        200 + iy as i32,
                        (ti + 1) as i32,
                        450_000 + (ix as i32) * 25,
                        6_120_000 + (iy as i32) * 25,
                    );
                    samples.push((ti, hdr));
                    ti += 1;
                }
            }
            let cands = detect_geometry_bytes(&samples, nx * ny, endian);
            assert!(!cands.is_empty(), "expected candidate for {endian:?}");
            let top = &cands[0];
            assert_eq!(top.inline, il_loc);
            assert_eq!(top.crossline, xl_loc);
            assert_eq!(top.est_nx, nx);
            assert_eq!(top.est_ny, ny);
            assert!(top.confidence >= 0.70, "low confidence: {}", top.confidence);
        }
    }

    #[test]
    fn detect_geometry_bytes_returns_empty_for_2d_line() {
        let mut samples = Vec::new();
        for ti in 0..64usize {
            let hdr = make_trace_hdr_with_grid(
                Endian::Big,
                ByteLoc::i32_at(189),
                ByteLoc::i32_at(193),
                1, // constant inline
                100 + ti as i32,
                (ti + 1) as i32,
                450_000 + (ti as i32) * 25,
                6_120_000,
            );
            samples.push((ti, hdr));
        }
        let cands = detect_geometry_bytes(&samples, 64, Endian::Big);
        assert!(cands.is_empty(), "2D line should not report 3D grid candidates: {cands:?}");
    }

    #[test]
    fn mapping_validate_and_cache_tag() {
        let std_settings = SegyReadSettings::default();
        assert!(std_settings.validate().is_ok());
        assert_eq!(std_settings.cache_tag(Endian::Big), "");
        assert!(!std_settings.cache_tag(Endian::Little).is_empty());

        let mut bad = SegyReadSettings::default();
        bad.mapping.inline = ByteLoc::i32_at(238);
        assert!(bad.validate().is_err());

        let mut custom = SegyReadSettings::default();
        custom.mapping.inline = ByteLoc::i32_at(9);
        custom.mapping.crossline = ByteLoc::i32_at(21);
        custom.endian = EndianChoice::Little;
        assert!(custom.validate().is_ok());
        assert!(custom.cache_tag(Endian::Little).contains("il=9i32"));
        assert!(custom.cache_tag(Endian::Little).contains("xl=21i32"));
    }
}
