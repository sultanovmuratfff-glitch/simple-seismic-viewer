use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use async_trait::async_trait;

use crate::cache::CacheManager;
use crate::segy::{
    ebcdic_to_ascii, ibm_to_ieee, BinaryHeader, Endian, EndianChoice, SegyHeaderMapping,
    SegyReadSettings, Slice2D, SliceAxis, TraceHeader,
};
pub use crate::segy_detect::bytes_per_sample_for_format;
use crate::segy_detect::{
    detect_endianness, detect_geometry_bytes, sample_format_name, summarize_preview_headers,
    trace_data_start_offset, EndianSource, GeometryCandidate, SettingsPreview,
};
use crate::storage::{
    next_volume_id, ByteStore, CancelToken, DatasetInspection, DatasetKind, DuplicatePolicy,
    GeometryStatus, HeaderFilterOp, SegyDimensionFilter, SegyHeaderField, SegyHeaderFilterRule,
    SegyHeaderSummary, SegyMultiDimInfo, VolumeMetadata, VolumeSource,
};

const SEGY_FILE_HEADER_BYTES: u64 = 3600;
const TRACE_HEADER_BYTES: usize = 240;
const IDX_MAGIC: &[u8; 8] = b"VPIDX001";
const SMALL_IRREGULAR_AUTO_INDEX_LIMIT: usize = 50_000;

#[derive(Clone, Debug)]
pub enum GridLayout {
    RegularInlineMajor {
        nx: usize,
        ny: usize,
        il_start: i32,
        il_step: i32,
        xl_start: i32,
        xl_step: i32,
    },
    RegularXlineMajor {
        nx: usize,
        ny: usize,
        il_start: i32,
        il_step: i32,
        xl_start: i32,
        xl_step: i32,
    },
    Line2D {
        n_traces: usize,
    },
    IndexedExact {
        nx: usize,
        ny: usize,
        inline_values: Vec<i32>,
        xline_values: Vec<i32>,
        /// `u32::MAX` denotes missing trace.
        grid: Vec<u32>,
    },
    IndexedGrouped {
        nx: usize,
        ny: usize,
        inline_values: Vec<i32>,
        xline_values: Vec<i32>,
        offsets: Vec<u32>,
        trace_pool: Vec<u32>,
        policy: DuplicatePolicy,
    },
    IrregularFallback2D {
        n_traces: usize,
    },
}

impl GridLayout {
    pub fn dims(&self) -> (usize, usize, bool) {
        match self {
            GridLayout::RegularInlineMajor { nx, ny, .. }
            | GridLayout::RegularXlineMajor { nx, ny, .. }
            | GridLayout::IndexedExact { nx, ny, .. }
            | GridLayout::IndexedGrouped { nx, ny, .. } => (*nx, *ny, *nx > 1 && *ny > 1),
            GridLayout::Line2D { n_traces } | GridLayout::IrregularFallback2D { n_traces } => {
                (1, (*n_traces).max(1), false)
            }
        }
    }

    #[inline]
    pub fn is_grouped_stack(&self) -> bool {
        matches!(
            self,
            GridLayout::IndexedGrouped {
                policy: DuplicatePolicy::MeanStack,
                ..
            }
        )
    }

    pub fn push_traces_at(&self, ix: usize, iy: usize, out: &mut Vec<usize>) {
        match self {
            GridLayout::IndexedGrouped {
                nx,
                ny,
                offsets,
                trace_pool,
                policy,
                ..
            } => {
                if ix < *nx && iy < *ny {
                    let cell = ix * *ny + iy;
                    let s = offsets[cell] as usize;
                    let e = offsets[cell + 1] as usize;
                    if *policy == DuplicatePolicy::First {
                        if let Some(&first) = trace_pool.get(s) {
                            out.push(first as usize);
                        }
                    } else {
                        for &t in &trace_pool[s..e] {
                            out.push(t as usize);
                        }
                    }
                }
            }
            _ => {
                if let Some(t) = self.trace_idx(ix, iy) {
                    out.push(t);
                }
            }
        }
    }

    #[inline]
    pub fn trace_idx(&self, ix: usize, iy: usize) -> Option<usize> {
        match self {
            GridLayout::RegularInlineMajor { nx, ny, .. } => {
                if ix < *nx && iy < *ny {
                    Some(ix * *ny + iy)
                } else {
                    None
                }
            }
            GridLayout::RegularXlineMajor { nx, ny, .. } => {
                if ix < *nx && iy < *ny {
                    Some(iy * *nx + ix)
                } else {
                    None
                }
            }
            GridLayout::Line2D { n_traces } | GridLayout::IrregularFallback2D { n_traces } => {
                if ix == 0 && iy < *n_traces {
                    Some(iy)
                } else {
                    None
                }
            }
            GridLayout::IndexedExact { nx, ny, grid, .. } => {
                if ix < *nx && iy < *ny {
                    let v = grid[ix * *ny + iy];
                    if v == u32::MAX {
                        None
                    } else {
                        Some(v as usize)
                    }
                } else {
                    None
                }
            }
            GridLayout::IndexedGrouped {
                nx,
                ny,
                offsets,
                trace_pool,
                ..
            } => {
                if ix < *nx && iy < *ny {
                    let cell = ix * *ny + iy;
                    let s = offsets[cell] as usize;
                    let e = offsets[cell + 1] as usize;
                    if s < e {
                        Some(trace_pool[s] as usize)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        }
    }

    pub fn inline_values(&self) -> Vec<i32> {
        match self {
            GridLayout::RegularInlineMajor {
                nx,
                il_start,
                il_step,
                ..
            }
            | GridLayout::RegularXlineMajor {
                nx,
                il_start,
                il_step,
                ..
            } => (0..*nx)
                .map(|i| il_start.saturating_add((i as i32).saturating_mul(*il_step)))
                .collect(),
            GridLayout::IndexedExact { inline_values, .. }
            | GridLayout::IndexedGrouped { inline_values, .. } => inline_values.clone(),
            GridLayout::Line2D { .. } | GridLayout::IrregularFallback2D { .. } => vec![1],
        }
    }

    pub fn xline_values(&self) -> Vec<i32> {
        match self {
            GridLayout::RegularInlineMajor {
                ny,
                xl_start,
                xl_step,
                ..
            }
            | GridLayout::RegularXlineMajor {
                ny,
                xl_start,
                xl_step,
                ..
            } => (0..*ny)
                .map(|j| xl_start.saturating_add((j as i32).saturating_mul(*xl_step)))
                .collect(),
            GridLayout::IndexedExact { xline_values, .. }
            | GridLayout::IndexedGrouped { xline_values, .. } => xline_values.clone(),
            GridLayout::Line2D { n_traces } | GridLayout::IrregularFallback2D { n_traces } => {
                (1..=(*n_traces as i32)).collect()
            }
        }
    }

    pub fn geometry_status(&self) -> GeometryStatus {
        match self {
            GridLayout::RegularInlineMajor { .. }
            | GridLayout::RegularXlineMajor { .. }
            | GridLayout::Line2D { .. } => GeometryStatus::RegularProbed,
            GridLayout::IndexedExact { .. } | GridLayout::IndexedGrouped { .. } => {
                GeometryStatus::IndexedExact
            }
            GridLayout::IrregularFallback2D { .. } => GeometryStatus::IrregularUnindexed,
        }
    }
}

#[inline]
pub fn decode_sample_at(bytes: &[u8], fmt: i16) -> f32 {
    decode_sample_at_endian(bytes, fmt, Endian::Big)
}

#[inline]
pub fn decode_sample_at_endian(bytes: &[u8], fmt: i16, endian: Endian) -> f32 {
    match (fmt, endian) {
        (1, Endian::Big) => ibm_to_ieee(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        (1, Endian::Little) => ibm_to_ieee(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        (2, Endian::Big) => i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32,
        (2, Endian::Little) => i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32,
        (3, Endian::Big) => i16::from_be_bytes([bytes[0], bytes[1]]) as f32,
        (3, Endian::Little) => i16::from_le_bytes([bytes[0], bytes[1]]) as f32,
        (5, Endian::Big) => f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        (5, Endian::Little) => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        (6, Endian::Big) => f64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as f32,
        (6, Endian::Little) => f64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as f32,
        (8, _) => (bytes[0] as i8) as f32,
        (9, Endian::Big) => i64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as f32,
        (9, Endian::Little) => i64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as f32,
        (10, Endian::Big) => u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32,
        (10, Endian::Little) => u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32,
        (11, Endian::Big) => u16::from_be_bytes([bytes[0], bytes[1]]) as f32,
        (11, Endian::Little) => u16::from_le_bytes([bytes[0], bytes[1]]) as f32,
        (12, Endian::Big) => u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as f32,
        (12, Endian::Little) => u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as f32,
        (16, _) => bytes[0] as f32,
        _ => 0.0,
    }
}

pub fn decode_samples_into(raw: &[u8], fmt: i16, out: &mut Vec<f32>) {
    decode_samples_into_endian(raw, fmt, Endian::Big, out);
}

pub fn decode_samples_into_endian(raw: &[u8], fmt: i16, endian: Endian, out: &mut Vec<f32>) {
    match (fmt, endian) {
        (1, Endian::Big) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(ibm_to_ieee(u32::from_be_bytes(*c)));
            }
        }
        (1, Endian::Little) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(ibm_to_ieee(u32::from_le_bytes(*c)));
            }
        }
        (2, Endian::Big) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(i32::from_be_bytes(*c) as f32);
            }
        }
        (2, Endian::Little) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(i32::from_le_bytes(*c) as f32);
            }
        }
        (3, Endian::Big) => {
            for c in raw.as_chunks::<2>().0 {
                out.push(i16::from_be_bytes(*c) as f32);
            }
        }
        (3, Endian::Little) => {
            for c in raw.as_chunks::<2>().0 {
                out.push(i16::from_le_bytes(*c) as f32);
            }
        }
        (5, Endian::Big) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(f32::from_be_bytes(*c));
            }
        }
        (5, Endian::Little) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(f32::from_le_bytes(*c));
            }
        }
        (6, Endian::Big) => {
            for c in raw.as_chunks::<8>().0 {
                out.push(f64::from_be_bytes(*c) as f32);
            }
        }
        (6, Endian::Little) => {
            for c in raw.as_chunks::<8>().0 {
                out.push(f64::from_le_bytes(*c) as f32);
            }
        }
        (8, _) => {
            for &b in raw {
                out.push((b as i8) as f32);
            }
        }
        (9, Endian::Big) => {
            for c in raw.as_chunks::<8>().0 {
                out.push(i64::from_be_bytes(*c) as f32);
            }
        }
        (9, Endian::Little) => {
            for c in raw.as_chunks::<8>().0 {
                out.push(i64::from_le_bytes(*c) as f32);
            }
        }
        (10, Endian::Big) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(u32::from_be_bytes(*c) as f32);
            }
        }
        (10, Endian::Little) => {
            for c in raw.as_chunks::<4>().0 {
                out.push(u32::from_le_bytes(*c) as f32);
            }
        }
        (11, Endian::Big) => {
            for c in raw.as_chunks::<2>().0 {
                out.push(u16::from_be_bytes(*c) as f32);
            }
        }
        (11, Endian::Little) => {
            for c in raw.as_chunks::<2>().0 {
                out.push(u16::from_le_bytes(*c) as f32);
            }
        }
        (12, Endian::Big) => {
            for c in raw.as_chunks::<8>().0 {
                out.push(u64::from_be_bytes(*c) as f32);
            }
        }
        (12, Endian::Little) => {
            for c in raw.as_chunks::<8>().0 {
                out.push(u64::from_le_bytes(*c) as f32);
            }
        }
        (16, _) => {
            for &b in raw {
                out.push(b as f32);
            }
        }
        _ => {}
    }
}

fn read_trace_header_at(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    ti: usize,
    mapping: &SegyHeaderMapping,
    endian: Endian,
) -> Result<TraceHeader, String> {
    let off = data_start + (ti as u64) * (trace_bytes as u64);
    let bytes = store.read_range_sync(off, TRACE_HEADER_BYTES)?;
    let arr: [u8; 240] = bytes
        .try_into()
        .map_err(|_| "Short trace header read".to_string())?;
    Ok(TraceHeader::from_bytes_with(arr, mapping, endian))
}

fn sample_headers_for_detection(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    n_traces: usize,
) -> Result<Vec<(usize, [u8; 240])>, String> {
    if n_traces == 0 {
        return Ok(Vec::new());
    }
    let mut indices = BTreeSet::new();
    let consec = n_traces.min(if store.is_remote() { 64 } else { 256 });
    for i in 0..consec {
        indices.insert(i);
    }
    let strided = n_traces.min(if store.is_remote() { 128 } else { 1024 });
    if strided > 1 {
        for s in 0..strided {
            let ti = (s * (n_traces - 1)) / (strided - 1);
            indices.insert(ti);
        }
    } else {
        indices.insert(0);
    }
    let idx_vec: Vec<usize> = indices.into_iter().collect();
    let ranges: Vec<(u64, usize)> = idx_vec
        .iter()
        .map(|&ti| (data_start + (ti as u64) * (trace_bytes as u64), TRACE_HEADER_BYTES))
        .collect();
    let bufs = store.read_ranges_sync(&ranges)?;
    let mut out = Vec::with_capacity(bufs.len());
    for (ti, buf) in idx_vec.into_iter().zip(bufs) {
        if let Ok(arr) = <[u8; 240]>::try_from(buf) {
            out.push((ti, arr));
        }
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn serialize_idx(
    file_len: u64,
    mtime_secs: u64,
    n_traces: usize,
    nx: usize,
    ny: usize,
    inline_values: &[i32],
    xline_values: &[i32],
    grid: &[u32],
) -> Vec<u8> {
    let cap = 8 + 8 + 8 + 8 + 4 + 4 + nx * 4 + ny * 4 + grid.len() * 4;
    let mut buf = Vec::with_capacity(cap);
    buf.extend_from_slice(IDX_MAGIC);
    buf.extend_from_slice(&file_len.to_le_bytes());
    buf.extend_from_slice(&mtime_secs.to_le_bytes());
    buf.extend_from_slice(&(n_traces as u64).to_le_bytes());
    buf.extend_from_slice(&(nx as u32).to_le_bytes());
    buf.extend_from_slice(&(ny as u32).to_le_bytes());
    for &v in inline_values {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    for &v in xline_values {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    for &g in grid {
        buf.extend_from_slice(&g.to_le_bytes());
    }
    buf
}

fn deserialize_idx(
    bytes: &[u8],
    expected_len: u64,
    expected_mtime: u64,
    expected_traces: usize,
) -> Option<GridLayout> {
    if bytes.len() < 40 || &bytes[0..8] != IDX_MAGIC {
        return None;
    }
    let file_len = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
    let mtime_secs = u64::from_le_bytes(bytes[16..24].try_into().ok()?);
    let n_traces = u64::from_le_bytes(bytes[24..32].try_into().ok()?) as usize;
    if file_len != expected_len || mtime_secs != expected_mtime || n_traces != expected_traces {
        return None;
    }
    let nx = u32::from_le_bytes(bytes[32..36].try_into().ok()?) as usize;
    let ny = u32::from_le_bytes(bytes[36..40].try_into().ok()?) as usize;
    let grid_len = nx.checked_mul(ny)?;
    let expected_bytes = 40usize
        .checked_add(nx.checked_mul(4)?)?
        .checked_add(ny.checked_mul(4)?)?
        .checked_add(grid_len.checked_mul(4)?)?;
    if bytes.len() != expected_bytes {
        return None;
    }

    let mut pos = 40usize;
    let mut inline_values = Vec::with_capacity(nx);
    for _ in 0..nx {
        inline_values.push(i32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?));
        pos += 4;
    }
    let mut xline_values = Vec::with_capacity(ny);
    for _ in 0..ny {
        xline_values.push(i32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?));
        pos += 4;
    }
    let mut grid = Vec::with_capacity(grid_len);
    for _ in 0..grid_len {
        grid.push(u32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?));
        pos += 4;
    }

    Some(GridLayout::IndexedExact {
        nx,
        ny,
        inline_values,
        xline_values,
        grid,
    })
}

#[allow(clippy::too_many_arguments)]
fn verify_regular_probes(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    nx: usize,
    ny: usize,
    il0: i32,
    il_step: i32,
    xl0: i32,
    xl_step: i32,
    inline_major: bool,
    mapping: &SegyHeaderMapping,
    endian: Endian,
) -> Result<bool, String> {
    if nx <= 1 || ny <= 1 || il_step == 0 || xl_step == 0 {
        return Ok(false);
    }
    let mut coords = Vec::with_capacity(28);
    let ix_samples = [0, 1.min(nx - 1), nx / 4, nx / 2, (3 * nx) / 4, nx - 1];
    let iy_samples = [0, 1.min(ny - 1), ny / 3, (2 * ny) / 3, ny - 1];
    for &ix in &ix_samples {
        for &iy in &iy_samples {
            coords.push((ix, iy));
        }
    }
    coords.sort_unstable();
    coords.dedup();

    let mut ranges = Vec::with_capacity(coords.len());
    for &(ix, iy) in &coords {
        let ti = if inline_major {
            ix * ny + iy
        } else {
            iy * nx + ix
        };
        let off = data_start + (ti as u64) * (trace_bytes as u64);
        ranges.push((off, TRACE_HEADER_BYTES));
    }
    let bufs = store.read_ranges_sync(&ranges)?;
    for ((ix, iy), buf) in coords.into_iter().zip(bufs) {
        let arr: [u8; 240] = buf
            .try_into()
            .map_err(|_| "Short probe header read".to_string())?;
        let th = TraceHeader::from_bytes_with(arr, mapping, endian);
        let exp_il = il0.wrapping_add((ix as i32).wrapping_mul(il_step));
        let exp_xl = xl0.wrapping_add((iy as i32).wrapping_mul(xl_step));
        if th.inline_no != exp_il || th.crossline_no != exp_xl {
            return Ok(false);
        }
    }
    Ok(true)
}

#[allow(clippy::too_many_arguments)]
fn probe_geometry(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    n_traces: usize,
    cache_key: &str,
    cache: &CacheManager,
    mapping: &SegyHeaderMapping,
    endian: Endian,
) -> Result<GridLayout, String> {
    if n_traces <= 1 {
        return Ok(GridLayout::Line2D { n_traces });
    }

    let h0 = read_trace_header_at(store, data_start, trace_bytes, 0, mapping, endian)?;
    let h1 = read_trace_header_at(store, data_start, trace_bytes, 1, mapping, endian)?;
    let il0 = h0.inline_no;
    let xl0 = h0.crossline_no;

    // 1. Try Inline-major regular grid via binary search for first inline change
    if h1.inline_no == il0 && h1.crossline_no != xl0 {
        let mut lo = 1usize;
        let mut hi = n_traces;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let hm = read_trace_header_at(store, data_start, trace_bytes, mid, mapping, endian)?;
            if hm.inline_no == il0 {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let ny_cand = lo;
        if ny_cand > 1 && n_traces.is_multiple_of(ny_cand) {
            let nx_cand = n_traces / ny_cand;
            if nx_cand > 1 {
                let h_next_il =
                    read_trace_header_at(store, data_start, trace_bytes, ny_cand, mapping, endian)?;
                let il_step = h_next_il.inline_no.wrapping_sub(il0);
                let xl_step = h1.crossline_no.wrapping_sub(xl0);
                if verify_regular_probes(
                    store,
                    data_start,
                    trace_bytes,
                    nx_cand,
                    ny_cand,
                    il0,
                    il_step,
                    xl0,
                    xl_step,
                    true,
                    mapping,
                    endian,
                )? {
                    return Ok(GridLayout::RegularInlineMajor {
                        nx: nx_cand,
                        ny: ny_cand,
                        il_start: il0,
                        il_step,
                        xl_start: xl0,
                        xl_step,
                    });
                }
            }
        }
    }

    // 2. Try Crossline-major regular grid via binary search for first crossline change
    if h1.crossline_no == xl0 && h1.inline_no != il0 {
        let mut lo = 1usize;
        let mut hi = n_traces;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let hm = read_trace_header_at(store, data_start, trace_bytes, mid, mapping, endian)?;
            if hm.crossline_no == xl0 {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let nx_cand = lo;
        if nx_cand > 1 && n_traces.is_multiple_of(nx_cand) {
            let ny_cand = n_traces / nx_cand;
            if ny_cand > 1 {
                let h_next_xl =
                    read_trace_header_at(store, data_start, trace_bytes, nx_cand, mapping, endian)?;
                let il_step = h1.inline_no.wrapping_sub(il0);
                let xl_step = h_next_xl.crossline_no.wrapping_sub(xl0);
                if verify_regular_probes(
                    store,
                    data_start,
                    trace_bytes,
                    nx_cand,
                    ny_cand,
                    il0,
                    il_step,
                    xl0,
                    xl_step,
                    false,
                    mapping,
                    endian,
                )? {
                    return Ok(GridLayout::RegularXlineMajor {
                        nx: nx_cand,
                        ny: ny_cand,
                        il_start: il0,
                        il_step,
                        xl_start: xl0,
                        xl_step,
                    });
                }
            }
        }
    }

    // 3. Check if 2D line (constant inline across 24 distributed traces)
    let probe_n = n_traces.min(24);
    let mut probe_ranges = Vec::with_capacity(probe_n);
    for s in 0..probe_n {
        let ti = if probe_n <= 1 {
            0
        } else {
            (s * (n_traces - 1)) / (probe_n - 1)
        };
        probe_ranges.push((
            data_start + (ti as u64) * (trace_bytes as u64),
            TRACE_HEADER_BYTES,
        ));
    }
    let probe_bufs = store.read_ranges_sync(&probe_ranges)?;
    let mut same_il = true;
    for buf in probe_bufs {
        let arr: [u8; 240] = buf
            .try_into()
            .map_err(|_| "Short 2D probe header read".to_string())?;
        let th = TraceHeader::from_bytes_with(arr, mapping, endian);
        if th.inline_no != il0 {
            same_il = false;
            break;
        }
    }
    if same_il {
        return Ok(GridLayout::Line2D { n_traces });
    }

    // 4. Check cached .idx on disk
    if let Some(idx_bytes) = cache.disk.read_index(cache_key) {
        if let Some(layout) =
            deserialize_idx(&idx_bytes, store.len(), store.mtime_secs(), n_traces)
        {
            return Ok(layout);
        }
    }

    // 5. Small/medium irregular survey -> build exact index immediately and cache
    if n_traces <= SMALL_IRREGULAR_AUTO_INDEX_LIMIT {
        let progress = Arc::new(AtomicU32::new(0));
        let cancel = CancelToken::new();
        let layout = scan_headers_build_index(
            store,
            data_start,
            trace_bytes,
            n_traces,
            cache_key,
            cache,
            mapping,
            endian,
            progress,
            cancel,
        )?;
        return Ok(layout);
    }

    // 6. Large irregular survey -> instant 2D fallback until user/background builds .idx
    Ok(GridLayout::IrregularFallback2D { n_traces })
}

#[allow(clippy::too_many_arguments)]
fn scan_headers_build_index(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    n_traces: usize,
    cache_key: &str,
    cache: &CacheManager,
    mapping: &SegyHeaderMapping,
    endian: Endian,
    progress_permille: Arc<AtomicU32>,
    cancel: CancelToken,
) -> Result<GridLayout, String> {
    let mut coords: Vec<(i32, i32)> = Vec::with_capacity(n_traces);
    let mut il_set = BTreeSet::new();
    let mut xl_set = BTreeSet::new();

    let batch_traces = 4096usize;
    let mut ti = 0usize;
    while ti < n_traces {
        if cancel.is_cancelled() {
            return Err("Indexing cancelled".to_string());
        }
        let cnt = (n_traces - ti).min(batch_traces);
        let mut ranges = Vec::with_capacity(cnt);
        for k in 0..cnt {
            let off = data_start + ((ti + k) as u64) * (trace_bytes as u64);
            ranges.push((off, TRACE_HEADER_BYTES));
        }
        let bufs = store.read_ranges_sync(&ranges)?;
        for buf in bufs {
            let arr: [u8; 240] = buf
                .try_into()
                .map_err(|_| "Short trace header during indexing".to_string())?;
            let th = TraceHeader::from_bytes_with(arr, mapping, endian);
            il_set.insert(th.inline_no);
            xl_set.insert(th.crossline_no);
            coords.push((th.inline_no, th.crossline_no));
        }
        ti += cnt;
        let pct = ((ti as u64 * 900) / (n_traces.max(1) as u64)) as u32;
        progress_permille.store(pct, Ordering::Relaxed);
    }

    let layout = if il_set.len() > 1 && xl_set.len() > 1 {
        let inline_values: Vec<i32> = il_set.into_iter().collect();
        let xline_values: Vec<i32> = xl_set.into_iter().collect();
        let nx = inline_values.len();
        let ny = xline_values.len();
        let mut grid = vec![u32::MAX; nx * ny];
        for (idx, &(il, xl)) in coords.iter().enumerate() {
            if let (Ok(ix), Ok(iy)) = (
                inline_values.binary_search(&il),
                xline_values.binary_search(&xl),
            ) {
                if grid[ix * ny + iy] == u32::MAX {
                    grid[ix * ny + iy] = idx as u32;
                }
            }
        }
        let bytes = serialize_idx(
            store.len(),
            store.mtime_secs(),
            n_traces,
            nx,
            ny,
            &inline_values,
            &xline_values,
            &grid,
        );
        let _ = cache.disk.write_index(cache_key, &bytes);
        GridLayout::IndexedExact {
            nx,
            ny,
            inline_values,
            xline_values,
            grid,
        }
    } else {
        GridLayout::Line2D { n_traces }
    };

    progress_permille.store(1000, Ordering::Relaxed);
    Ok(layout)
}

#[allow(clippy::too_many_arguments)]
fn sample_amplitude_stats(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    n_traces: usize,
    nz: usize,
    fmt: i16,
    bps: usize,
    endian: Endian,
) -> Result<(f32, f32, f32, Vec<f32>), String> {
    if n_traces == 0 || nz == 0 {
        return Ok((-1.0, 1.0, 0.0, Vec::new()));
    }
    let sample_trace_count = if store.is_remote() {
        n_traces.min(24)
    } else {
        n_traces.min(256)
    };
    let data_bytes = nz * bps;
    let mut ranges = Vec::with_capacity(sample_trace_count);
    for s in 0..sample_trace_count {
        let ti = if sample_trace_count <= 1 {
            0
        } else {
            (s * (n_traces - 1)) / (sample_trace_count - 1)
        };
        let off = data_start + (ti as u64) * (trace_bytes as u64) + TRACE_HEADER_BYTES as u64;
        ranges.push((off, data_bytes));
    }

    let bufs = store.read_ranges_sync(&ranges)?;
    let mut mn = f32::INFINITY;
    let mut mx = f32::NEG_INFINITY;
    let mut sum_sq = 0.0f64;
    let mut count = 0usize;
    let mut all_finite = Vec::with_capacity(sample_trace_count * nz.min(256));
    let mut trace_buf = Vec::with_capacity(nz);

    let total_est = sample_trace_count * nz;
    let stride = (total_est / 65_536).max(1);
    let mut global_idx = 0usize;

    for raw in bufs {
        trace_buf.clear();
        decode_samples_into_endian(&raw, fmt, endian, &mut trace_buf);
        for &v in &trace_buf {
            if v.is_finite() {
                if v < mn {
                    mn = v;
                }
                if v > mx {
                    mx = v;
                }
                sum_sq += (v as f64) * (v as f64);
                count += 1;
                if global_idx.is_multiple_of(stride) && all_finite.len() < 65_536 {
                    all_finite.push(v);
                }
            }
            global_idx += 1;
        }
    }

    let min_amp = if mn.is_finite() { mn } else { -1.0 };
    let max_amp = if mx.is_finite() { mx } else { 1.0 };
    let rms_amp = if count > 0 {
        (sum_sq / count as f64).sqrt() as f32
    } else {
        0.0
    };
    Ok((min_amp, max_amp, rms_amp, all_finite))
}

pub struct SegyOutOfCoreSource {
    id: u64,
    name: String,
    store: Arc<dyn ByteStore>,
    cache: Arc<CacheManager>,
    cache_key: String,
    ebcdic_text: String,
    bin_header: BinaryHeader,
    settings: SegyReadSettings,
    endian: Endian,
    endian_source: EndianSource,
    data_start: u64,
    detected_candidate: Option<GeometryCandidate>,
    n_traces: usize,
    nz: usize,
    dt_ms: f32,
    t0_ms: f32,
    fmt: i16,
    bps: usize,
    trace_bytes: usize,
    min_amp: f32,
    max_amp: f32,
    rms_amp: f32,
    sampled_values: Vec<f32>,
    base_layout: GridLayout,
    layout: RwLock<GridLayout>,
    header_table: RwLock<HashMap<SegyHeaderField, Vec<i32>>>,
    active_filter: RwLock<SegyDimensionFilter>,
    multidim_info: RwLock<SegyMultiDimInfo>,
    geom_gen: AtomicU64,
}

fn default_discovery_fields() -> Vec<SegyHeaderField> {
    vec![
        SegyHeaderField::Inline,
        SegyHeaderField::Crossline,
        SegyHeaderField::Offset,
        SegyHeaderField::Cdp,
        SegyHeaderField::CdpTrace,
        SegyHeaderField::FieldRecord,
        SegyHeaderField::EnergySourcePoint,
        SegyHeaderField::TraceIdCode,
    ]
}

fn summarize_header_column(field: SegyHeaderField, vals: &[i32]) -> Option<SegyHeaderSummary> {
    if vals.is_empty() {
        return None;
    }
    let mut mn = i32::MAX;
    let mut mx = i32::MIN;
    let mut uniq = BTreeSet::new();
    let mut capped = false;
    for &v in vals {
        if v < mn {
            mn = v;
        }
        if v > mx {
            mx = v;
        }
        if uniq.len() < 2048 {
            uniq.insert(v);
        } else if !uniq.contains(&v) {
            capped = true;
        }
    }
    if mn == mx {
        return None;
    }
    Some(SegyHeaderSummary {
        field,
        min_val: mn,
        max_val: mx,
        unique_values: uniq.into_iter().collect(),
        total_unique_capped: capped,
    })
}

fn probe_multidim_sample(
    store: &dyn ByteStore,
    data_start: u64,
    trace_bytes: usize,
    n_traces: usize,
    mapping: &SegyHeaderMapping,
    endian: Endian,
) -> SegyMultiDimInfo {
    let mut indices = BTreeSet::new();
    for i in 0..n_traces.min(16) {
        indices.insert(i);
    }
    let sample_n = if store.is_remote() {
        n_traces.min(24)
    } else {
        n_traces.min(256)
    };
    if sample_n > 1 {
        for s in 0..sample_n {
            let ti = (s * (n_traces - 1)) / (sample_n - 1);
            indices.insert(ti);
        }
    } else if n_traces == 1 {
        indices.insert(0);
    }
    let ranges: Vec<(u64, usize)> = indices
        .iter()
        .map(|&ti| (data_start + (ti as u64) * (trace_bytes as u64), TRACE_HEADER_BYTES))
        .collect();
    let Ok(bufs) = store.read_ranges_sync(&ranges) else {
        return SegyMultiDimInfo {
            estimated_max_fold: 1,
            matched_traces: n_traces,
            total_traces: n_traces,
            header_scanned: false,
            varying_headers: Vec::new(),
        };
    };

    let fields = default_discovery_fields();
    let mut col_vals: Vec<Vec<i32>> = vec![Vec::with_capacity(bufs.len()); fields.len()];
    let mut il_xl_counts: HashMap<(i32, i32), usize> = HashMap::new();
    let mut max_fold = 1usize;

    for buf in bufs {
        if let Ok(arr) = <[u8; 240]>::try_from(buf) {
            let il = SegyHeaderField::Inline.read_from_raw_with(&arr, mapping, endian);
            let xl = SegyHeaderField::Crossline.read_from_raw_with(&arr, mapping, endian);
            let cnt = il_xl_counts.entry((il, xl)).or_insert(0);
            *cnt += 1;
            if *cnt > max_fold {
                max_fold = *cnt;
            }
            for (fi, f) in fields.iter().enumerate() {
                col_vals[fi].push(f.read_from_raw_with(&arr, mapping, endian));
            }
        }
    }

    let varying_headers: Vec<SegyHeaderSummary> = fields
        .into_iter()
        .zip(col_vals)
        .filter_map(|(f, v)| summarize_header_column(f, &v))
        .collect();

    SegyMultiDimInfo {
        estimated_max_fold: max_fold,
        matched_traces: n_traces,
        total_traces: n_traces,
        header_scanned: false,
        varying_headers,
    }
}

fn resolve_endian_for_store(
    store: &dyn ByteStore,
    bin_raw: &[u8; 400],
    choice: EndianChoice,
) -> (Endian, EndianSource) {
    match choice {
        EndianChoice::Big => (Endian::Big, EndianSource::FallbackBig),
        EndianChoice::Little => (Endian::Little, EndianSource::FallbackBig),
        EndianChoice::Auto => {
            let file_len = store.len();
            let first_th = if file_len >= SEGY_FILE_HEADER_BYTES + TRACE_HEADER_BYTES as u64 {
                store
                    .read_range_sync(SEGY_FILE_HEADER_BYTES, TRACE_HEADER_BYTES)
                    .ok()
                    .and_then(|b| <[u8; 240]>::try_from(b).ok())
            } else {
                None
            };
            let guess = detect_endianness(bin_raw, file_len, first_th.as_ref());
            (guess.endian, guess.source)
        }
    }
}

impl SegyOutOfCoreSource {
    pub fn open(
        store: Arc<dyn ByteStore>,
        name: String,
        cache: Arc<CacheManager>,
    ) -> Result<Self, String> {
        Self::open_with_settings(store, name, cache, SegyReadSettings::default())
    }

    pub fn open_with_settings(
        store: Arc<dyn ByteStore>,
        name: String,
        cache: Arc<CacheManager>,
        settings: SegyReadSettings,
    ) -> Result<Self, String> {
        settings.validate()?;
        let file_len = store.len();
        if file_len < SEGY_FILE_HEADER_BYTES {
            return Err("File is smaller than 3600-byte SEG-Y header.".to_string());
        }
        let hdr_bytes = store.read_range_sync(0, SEGY_FILE_HEADER_BYTES as usize)?;
        let ebcdic_text = ebcdic_to_ascii(&hdr_bytes[0..3200]);
        let bin_raw: [u8; 400] = hdr_bytes[3200..3600]
            .try_into()
            .map_err(|_| "Short binary header read".to_string())?;

        let (endian, endian_source) = resolve_endian_for_store(store.as_ref(), &bin_raw, settings.endian);
        let bin_header = BinaryHeader::from_bytes_endian(bin_raw, endian);

        let nz = (bin_header.samples_per_trace.max(1)) as usize;
        let dt_us = if bin_header.sample_interval_us > 0 {
            bin_header.sample_interval_us as f32
        } else {
            2000.0
        };
        let dt_ms = dt_us / 1000.0;
        let fmt = bin_header.data_sample_format;
        let bps = bytes_per_sample_for_format(fmt)?;
        let trace_bytes = TRACE_HEADER_BYTES + nz * bps;
        let data_start = trace_data_start_offset(&bin_header, file_len);
        let n_traces = ((file_len.saturating_sub(data_start)) as usize) / trace_bytes;
        if n_traces == 0 {
            return Err("No traces found in SEG-Y file.".to_string());
        }

        let h0 = read_trace_header_at(
            store.as_ref(),
            data_start,
            trace_bytes,
            0,
            &settings.mapping,
            endian,
        )?;
        let t0_ms = h0.delay_recording_ms as f32;
        let cache_key = format!(
            "segy:{}:{}:{}{}",
            store.uri(),
            file_len,
            store.mtime_secs(),
            settings.cache_tag(endian)
        );

        let layout = probe_geometry(
            store.as_ref(),
            data_start,
            trace_bytes,
            n_traces,
            &cache_key,
            &cache,
            &settings.mapping,
            endian,
        )?;

        // When standard 189/193 did not produce a 3D grid, run a quick auto-detect scan
        // so the UI can offer a one-click banner if another byte pair forms a clean 3D grid.
        let detected_candidate = if settings.mapping.is_standard()
            && matches!(
                layout,
                GridLayout::Line2D { .. } | GridLayout::IrregularFallback2D { .. }
            )
            && n_traces >= 16
        {
            sample_headers_for_detection(store.as_ref(), data_start, trace_bytes, n_traces)
                .ok()
                .and_then(|samples| {
                    let cands = detect_geometry_bytes(&samples, n_traces, endian);
                    cands.into_iter().next().filter(|c| {
                        c.confidence >= 0.65
                            && (c.inline != SegyHeaderMapping::STANDARD.inline
                                || c.crossline != SegyHeaderMapping::STANDARD.crossline)
                    })
                })
        } else {
            None
        };

        let multidim_info = probe_multidim_sample(
            store.as_ref(),
            data_start,
            trace_bytes,
            n_traces,
            &settings.mapping,
            endian,
        );
        let (min_amp, max_amp, rms_amp, sampled_values) = sample_amplitude_stats(
            store.as_ref(),
            data_start,
            trace_bytes,
            n_traces,
            nz,
            fmt,
            bps,
            endian,
        )?;

        Ok(Self {
            id: next_volume_id(),
            name,
            store,
            cache,
            cache_key,
            ebcdic_text,
            bin_header,
            settings,
            endian,
            endian_source,
            data_start,
            detected_candidate,
            n_traces,
            nz,
            dt_ms,
            t0_ms,
            fmt,
            bps,
            trace_bytes,
            min_amp,
            max_amp,
            rms_amp,
            sampled_values,
            base_layout: layout.clone(),
            layout: RwLock::new(layout),
            header_table: RwLock::new(HashMap::new()),
            active_filter: RwLock::new(SegyDimensionFilter::default()),
            multidim_info: RwLock::new(multidim_info),
            geom_gen: AtomicU64::new(0),
        })
    }

    fn fetch_trace_into(
        &self,
        raw: &[u8],
        headers_out: &mut Vec<TraceHeader>,
        samples_out: &mut Vec<f32>,
    ) -> Result<(), String> {
        if raw.len() < self.trace_bytes {
            return Err("Short trace buffer".to_string());
        }
        let arr: [u8; 240] = raw[0..TRACE_HEADER_BYTES]
            .try_into()
            .map_err(|_| "Short trace header slice".to_string())?;
        headers_out.push(TraceHeader::from_bytes_with(
            arr,
            &self.settings.mapping,
            self.endian,
        ));
        decode_samples_into_endian(
            &raw[TRACE_HEADER_BYTES..self.trace_bytes],
            self.fmt,
            self.endian,
            samples_out,
        );
        Ok(())
    }

    fn ensure_header_columns(&self, needed: &[SegyHeaderField]) -> Result<(), String> {
        let missing: Vec<SegyHeaderField> = {
            let guard = self.header_table.read().unwrap();
            let mut m = Vec::new();
            for f in needed {
                if !guard.contains_key(f) && !m.contains(f) {
                    m.push(f.clone());
                }
            }
            m
        };
        if missing.is_empty() {
            return Ok(());
        }

        let mut cols: Vec<Vec<i32>> = vec![Vec::with_capacity(self.n_traces); missing.len()];
        let batch_traces = 4096usize;
        let mut ti = 0usize;
        while ti < self.n_traces {
            let cnt = (self.n_traces - ti).min(batch_traces);
            let mut ranges = Vec::with_capacity(cnt);
            for k in 0..cnt {
                let off = self.data_start + ((ti + k) as u64) * (self.trace_bytes as u64);
                ranges.push((off, TRACE_HEADER_BYTES));
            }
            let bufs = self.store.read_ranges_sync(&ranges)?;
            for buf in bufs {
                let arr: [u8; 240] = buf
                    .try_into()
                    .map_err(|_| "Short trace header scan read".to_string())?;
                for (fi, f) in missing.iter().enumerate() {
                    cols[fi].push(f.read_from_raw_with(&arr, &self.settings.mapping, self.endian));
                }
            }
            ti += cnt;
        }

        let mut guard = self.header_table.write().unwrap();
        for (f, vec) in missing.into_iter().zip(cols) {
            guard.insert(f, vec);
        }
        Ok(())
    }

    fn apply_segy_filter_impl(&self, filter: SegyDimensionFilter) -> Result<VolumeMetadata, String> {
        let mut needed = default_discovery_fields();
        if !needed.contains(&filter.x_axis) {
            needed.push(filter.x_axis.clone());
        }
        if !needed.contains(&filter.y_axis) {
            needed.push(filter.y_axis.clone());
        }
        for r in &filter.rules {
            if !needed.contains(&r.field) {
                needed.push(r.field.clone());
            }
        }
        self.ensure_header_columns(&needed)?;

        let table = self.header_table.read().unwrap();
        let x_col = table
            .get(&filter.x_axis)
            .ok_or_else(|| "Missing X axis header column".to_string())?;
        let y_col = table
            .get(&filter.y_axis)
            .ok_or_else(|| "Missing Y axis header column".to_string())?;

        // Build summaries & total fold before filtering on rules
        let mut varying_headers = Vec::new();
        for f in &needed {
            if let Some(vals) = table.get(f) {
                if let Some(s) = summarize_header_column(f.clone(), vals) {
                    varying_headers.push(s);
                }
            }
        }

        let mut total_cell_counts: HashMap<(i32, i32), usize> = HashMap::new();
        let mut raw_max_fold = 1usize;
        for ti in 0..self.n_traces {
            let cnt = total_cell_counts.entry((x_col[ti], y_col[ti])).or_insert(0);
            *cnt += 1;
            if *cnt > raw_max_fold {
                raw_max_fold = *cnt;
            }
        }

        let enabled_rules: Vec<(&SegyHeaderFilterRule, &Vec<i32>)> = filter
            .rules
            .iter()
            .filter(|r| r.enabled)
            .filter_map(|r| table.get(&r.field).map(|c| (r, c)))
            .collect();

        if filter.is_default() && enabled_rules.is_empty() && raw_max_fold <= 1 {
            *self.layout.write().unwrap() = self.base_layout.clone();
            *self.active_filter.write().unwrap() = filter;
            *self.multidim_info.write().unwrap() = SegyMultiDimInfo {
                estimated_max_fold: raw_max_fold,
                matched_traces: self.n_traces,
                total_traces: self.n_traces,
                header_scanned: true,
                varying_headers,
            };
            self.geom_gen.fetch_add(1, Ordering::Release);
            return Ok(self.metadata());
        }

        let mut x_set = BTreeSet::new();
        let mut y_set = BTreeSet::new();
        let mut matched: Vec<usize> = Vec::new();
        for ti in 0..self.n_traces {
            let pass = enabled_rules.iter().all(|(rule, col)| {
                let v = col[ti];
                match rule.op {
                    HeaderFilterOp::Equals(target) => v == target,
                    HeaderFilterOp::Range { min, max } => {
                        let lo = min.min(max);
                        let hi = min.max(max);
                        v >= lo && v <= hi
                    }
                }
            });
            if pass {
                x_set.insert(x_col[ti]);
                y_set.insert(y_col[ti]);
                matched.push(ti);
            }
        }

        if matched.is_empty() {
            return Err("No traces match the current header filters.".to_string());
        }

        let matched_count = matched.len();
        let inline_values: Vec<i32> = x_set.into_iter().collect();
        let xline_values: Vec<i32> = y_set.into_iter().collect();
        let nx = inline_values.len();
        let ny = xline_values.len();

        let new_layout = if filter.duplicate_policy == DuplicatePolicy::MeanStack {
            let mut cell_vecs: Vec<Vec<u32>> = vec![Vec::new(); nx * ny];
            let mut max_matched_fold = 0usize;
            for &ti in &matched {
                if let (Ok(ix), Ok(iy)) = (
                    inline_values.binary_search(&x_col[ti]),
                    xline_values.binary_search(&y_col[ti]),
                ) {
                    let cell = ix * ny + iy;
                    cell_vecs[cell].push(ti as u32);
                    if cell_vecs[cell].len() > max_matched_fold {
                        max_matched_fold = cell_vecs[cell].len();
                    }
                }
            }
            if max_matched_fold <= 1 {
                let mut grid = vec![u32::MAX; nx * ny];
                for (cell, v) in cell_vecs.into_iter().enumerate() {
                    if let Some(&first) = v.first() {
                        grid[cell] = first;
                    }
                }
                GridLayout::IndexedExact {
                    nx,
                    ny,
                    inline_values,
                    xline_values,
                    grid,
                }
            } else {
                let mut offsets = Vec::with_capacity(nx * ny + 1);
                let mut trace_pool = Vec::with_capacity(matched_count);
                offsets.push(0);
                for v in cell_vecs {
                    trace_pool.extend_from_slice(&v);
                    offsets.push(trace_pool.len() as u32);
                }
                GridLayout::IndexedGrouped {
                    nx,
                    ny,
                    inline_values,
                    xline_values,
                    offsets,
                    trace_pool,
                    policy: DuplicatePolicy::MeanStack,
                }
            }
        } else {
            let mut grid = vec![u32::MAX; nx * ny];
            for &ti in &matched {
                if let (Ok(ix), Ok(iy)) = (
                    inline_values.binary_search(&x_col[ti]),
                    xline_values.binary_search(&y_col[ti]),
                ) {
                    let cell = ix * ny + iy;
                    if grid[cell] == u32::MAX {
                        grid[cell] = ti as u32;
                    }
                }
            }
            GridLayout::IndexedExact {
                nx,
                ny,
                inline_values,
                xline_values,
                grid,
            }
        };

        *self.layout.write().unwrap() = new_layout;
        *self.active_filter.write().unwrap() = filter;
        *self.multidim_info.write().unwrap() = SegyMultiDimInfo {
            estimated_max_fold: raw_max_fold,
            matched_traces: matched_count,
            total_traces: self.n_traces,
            header_scanned: true,
            varying_headers,
        };
        self.geom_gen.fetch_add(1, Ordering::Release);
        Ok(self.metadata())
    }

    fn assemble_grouped_cells(
        &self,
        cells: &[Vec<usize>],
        fetched: &HashMap<usize, (TraceHeader, Vec<f32>)>,
    ) -> (Vec<f32>, Vec<TraceHeader>) {
        let cols = cells.len();
        let rows = self.nz;
        let mut data = vec![0.0f32; cols * rows];
        let mut headers = vec![TraceHeader::default(); cols];
        for (c, tis) in cells.iter().enumerate() {
            if let Some(&first_ti) = tis.first() {
                if let Some((hdr, _)) = fetched.get(&first_ti) {
                    headers[c] = hdr.clone();
                }
            }
            let valid_cnt = tis.iter().filter(|ti| fetched.contains_key(ti)).count();
            if valid_cnt > 0 {
                let inv = 1.0 / valid_cnt as f32;
                let dst = &mut data[c * rows..(c + 1) * rows];
                for ti in tis {
                    if let Some((_, samps)) = fetched.get(ti) {
                        for (d, s) in dst.iter_mut().zip(samps.iter()) {
                            *d += *s;
                        }
                    }
                }
                if valid_cnt > 1 {
                    for d in dst.iter_mut() {
                        *d *= inv;
                    }
                }
            }
        }
        (data, headers)
    }

    fn extract_vertical_for_cells(
        &self,
        cells: &[Vec<usize>],
        cancel: &CancelToken,
    ) -> Result<(Vec<f32>, Vec<TraceHeader>), String> {
        let mut unique_tis: BTreeSet<usize> = BTreeSet::new();
        for tis in cells {
            for &ti in tis {
                unique_tis.insert(ti);
            }
        }
        let ti_vec: Vec<usize> = unique_tis.into_iter().collect();
        let opt_vec: Vec<Option<usize>> = ti_vec.iter().map(|&t| Some(t)).collect();
        let (raw_data, raw_headers) = self.extract_vertical_traces(&opt_vec, cancel)?;
        let rows = self.nz;
        let mut fetched: HashMap<usize, (TraceHeader, Vec<f32>)> =
            HashMap::with_capacity(ti_vec.len());
        for (k, &ti) in ti_vec.iter().enumerate() {
            fetched.insert(
                ti,
                (raw_headers[k].clone(), raw_data[k * rows..(k + 1) * rows].to_vec()),
            );
        }
        Ok(self.assemble_grouped_cells(cells, &fetched))
    }

    async fn extract_vertical_for_cells_async(
        &self,
        cells: &[Vec<usize>],
        cancel: &CancelToken,
    ) -> Result<(Vec<f32>, Vec<TraceHeader>), String> {
        let mut unique_tis: BTreeSet<usize> = BTreeSet::new();
        for tis in cells {
            for &ti in tis {
                unique_tis.insert(ti);
            }
        }
        let ti_vec: Vec<usize> = unique_tis.into_iter().collect();
        let opt_vec: Vec<Option<usize>> = ti_vec.iter().map(|&t| Some(t)).collect();
        let (raw_data, raw_headers) = self.extract_vertical_traces_async(&opt_vec, cancel).await?;
        let rows = self.nz;
        let mut fetched: HashMap<usize, (TraceHeader, Vec<f32>)> =
            HashMap::with_capacity(ti_vec.len());
        for (k, &ti) in ti_vec.iter().enumerate() {
            fetched.insert(
                ti,
                (raw_headers[k].clone(), raw_data[k * rows..(k + 1) * rows].to_vec()),
            );
        }
        Ok(self.assemble_grouped_cells(cells, &fetched))
    }

    fn extract_vertical_traces(
        &self,
        trace_indices: &[Option<usize>],
        cancel: &CancelToken,
    ) -> Result<(Vec<f32>, Vec<TraceHeader>), String> {
        let cols = trace_indices.len();
        let rows = self.nz;
        let mut data = vec![0.0f32; cols * rows];
        let mut headers = vec![TraceHeader::default(); cols];

        // Fast contiguous path if indices are strictly sequential
        if let Some(first_ti) = trace_indices.first().copied().flatten() {
            let is_contiguous = trace_indices
                .iter()
                .enumerate()
                .all(|(i, t)| *t == Some(first_ti + i));
            if is_contiguous && cols > 0 {
                let start_off = self.data_start + (first_ti as u64) * (self.trace_bytes as u64);
                let total_bytes = cols * self.trace_bytes;
                let buf = self.store.read_range_sync(start_off, total_bytes)?;
                let mut hdrs = Vec::with_capacity(cols);
                let mut samps = Vec::with_capacity(cols * rows);
                for c in 0..cols {
                    if cancel.is_cancelled() {
                        return Err("Slice cancelled".to_string());
                    }
                    let off = c * self.trace_bytes;
                    self.fetch_trace_into(&buf[off..off + self.trace_bytes], &mut hdrs, &mut samps)?;
                }
                return Ok((samps, hdrs));
            }
        }

        let valid: Vec<(usize, usize)> = trace_indices
            .iter()
            .enumerate()
            .filter_map(|(c, t)| t.map(|ti| (c, ti)))
            .collect();

        let batch_sz = 512usize;
        let mut pos = 0usize;
        let mut tmp_hdrs = Vec::with_capacity(1);
        let mut tmp_samps = Vec::with_capacity(rows);

        while pos < valid.len() {
            if cancel.is_cancelled() {
                return Err("Slice cancelled".to_string());
            }
            let end = (pos + batch_sz).min(valid.len());
            let mut ranges = Vec::with_capacity(end - pos);
            for &(_, ti) in &valid[pos..end] {
                let off = self.data_start + (ti as u64) * (self.trace_bytes as u64);
                ranges.push((off, self.trace_bytes));
            }
            let bufs = self.store.read_ranges_sync(&ranges)?;
            for (&(col, _), raw) in valid[pos..end].iter().zip(bufs.iter()) {
                tmp_hdrs.clear();
                tmp_samps.clear();
                self.fetch_trace_into(raw, &mut tmp_hdrs, &mut tmp_samps)?;
                headers[col] = tmp_hdrs[0].clone();
                let dst = col * rows;
                data[dst..dst + rows].copy_from_slice(&tmp_samps);
            }
            pos = end;
        }

        Ok((data, headers))
    }

    async fn extract_vertical_traces_async(
        &self,
        trace_indices: &[Option<usize>],
        cancel: &CancelToken,
    ) -> Result<(Vec<f32>, Vec<TraceHeader>), String> {
        let cols = trace_indices.len();
        let rows = self.nz;
        let mut data = vec![0.0f32; cols * rows];
        let mut headers = vec![TraceHeader::default(); cols];

        // Fast contiguous path if indices are strictly sequential
        if let Some(first_ti) = trace_indices.first().copied().flatten() {
            let is_contiguous = trace_indices
                .iter()
                .enumerate()
                .all(|(i, t)| *t == Some(first_ti + i));
            if is_contiguous && cols > 0 {
                let mut hdrs = Vec::with_capacity(cols);
                let mut samps = Vec::with_capacity(cols * rows);
                let batch_traces = if self.store.is_remote() { 256usize } else { cols };
                let mut c0 = 0usize;
                while c0 < cols {
                    if cancel.is_cancelled() {
                        return Err("Slice cancelled".to_string());
                    }
                    let c1 = (c0 + batch_traces).min(cols);
                    let start_off = self.data_start
                        + ((first_ti + c0) as u64) * (self.trace_bytes as u64);
                    let total_bytes = (c1 - c0) * self.trace_bytes;
                    let buf = self.store.read_range(start_off, total_bytes).await?;
                    for c in 0..(c1 - c0) {
                        if cancel.is_cancelled() {
                            return Err("Slice cancelled".to_string());
                        }
                        let off = c * self.trace_bytes;
                        self.fetch_trace_into(
                            &buf[off..off + self.trace_bytes],
                            &mut hdrs,
                            &mut samps,
                        )?;
                    }
                    c0 = c1;
                }
                return Ok((samps, hdrs));
            }
        }

        let valid: Vec<(usize, usize)> = trace_indices
            .iter()
            .enumerate()
            .filter_map(|(c, t)| t.map(|ti| (c, ti)))
            .collect();

        let batch_sz = if self.store.is_remote() { 256usize } else { 512usize };
        let mut pos = 0usize;
        let mut tmp_hdrs = Vec::with_capacity(1);
        let mut tmp_samps = Vec::with_capacity(rows);

        while pos < valid.len() {
            if cancel.is_cancelled() {
                return Err("Slice cancelled".to_string());
            }
            let end = (pos + batch_sz).min(valid.len());
            let mut ranges = Vec::with_capacity(end - pos);
            for &(_, ti) in &valid[pos..end] {
                let off = self.data_start + (ti as u64) * (self.trace_bytes as u64);
                ranges.push((off, self.trace_bytes));
            }
            let bufs = self.store.read_ranges(&ranges).await?;
            for (&(col, _), raw) in valid[pos..end].iter().zip(bufs.iter()) {
                tmp_hdrs.clear();
                tmp_samps.clear();
                self.fetch_trace_into(raw, &mut tmp_hdrs, &mut tmp_samps)?;
                headers[col] = tmp_hdrs[0].clone();
                let dst = col * rows;
                data[dst..dst + rows].copy_from_slice(&tmp_samps);
            }
            pos = end;
        }

        Ok((data, headers))
    }

    #[allow(clippy::too_many_arguments)]
    async fn extract_slice_async(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        stride: usize,
        cancel: &CancelToken,
    ) -> Result<Slice2D, String> {
        let stride = stride.max(1);
        let layout = self.layout.read().unwrap().clone();
        let (nx, ny, _) = layout.dims();
        let il_vals = layout.inline_values();
        let xl_vals = layout.xline_values();

        match axis {
            SliceAxis::Inline => {
                let ix = index.min(nx.saturating_sub(1));
                let cols = ny;
                let rows = self.nz;
                let mut col_labels = Vec::with_capacity(cols);
                for iy in 0..cols {
                    col_labels.push(xl_vals.get(iy).copied().unwrap_or(iy as i32 + 1));
                }
                if stride == 1 {
                    let (data, headers) = if layout.is_grouped_stack() {
                        let cells: Vec<Vec<usize>> = (0..cols)
                            .map(|iy| {
                                let mut v = Vec::new();
                                layout.push_traces_at(ix, iy, &mut v);
                                v
                            })
                            .collect();
                        self.extract_vertical_for_cells_async(&cells, cancel).await?
                    } else {
                        let indices: Vec<Option<usize>> =
                            (0..cols).map(|iy| layout.trace_idx(ix, iy)).collect();
                        self.extract_vertical_traces_async(&indices, cancel).await?
                    };
                    return Ok(Slice2D {
                        cols,
                        rows,
                        data,
                        col_labels,
                        headers,
                        row_start_ms: self.t0_ms,
                        row_step_ms: self.dt_ms,
                        is_time_slice: false,
                        col_axis_title: "Crossline".to_string(),
                        row_axis_title: "Z".to_string(),
                    });
                }

                let sample_iy: Vec<usize> = (0..cols).step_by(stride).collect();
                let (s_data, s_headers) = if layout.is_grouped_stack() {
                    let cells: Vec<Vec<usize>> = sample_iy
                        .iter()
                        .map(|&iy| {
                            let mut v = Vec::new();
                            layout.push_traces_at(ix, iy, &mut v);
                            v
                        })
                        .collect();
                    self.extract_vertical_for_cells_async(&cells, cancel).await?
                } else {
                    let indices: Vec<Option<usize>> =
                        sample_iy.iter().map(|&iy| layout.trace_idx(ix, iy)).collect();
                    self.extract_vertical_traces_async(&indices, cancel).await?
                };
                let mut data = vec![0.0f32; cols * rows];
                let mut headers = vec![TraceHeader::default(); cols];
                for (k, &iy0) in sample_iy.iter().enumerate() {
                    let iy1 = (iy0 + stride).min(cols);
                    let src = &s_data[k * rows..(k + 1) * rows];
                    for iy in iy0..iy1 {
                        headers[iy] = s_headers[k].clone();
                        data[iy * rows..(iy + 1) * rows].copy_from_slice(src);
                    }
                }
                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Crossline".to_string(),
                    row_axis_title: "Z".to_string(),
                })
            }
            SliceAxis::Crossline => {
                let iy = index.min(ny.saturating_sub(1));
                let cols = nx;
                let rows = self.nz;
                let mut col_labels = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(il_vals.get(ix).copied().unwrap_or(ix as i32 + 1));
                }
                if stride == 1 {
                    let (data, headers) = if layout.is_grouped_stack() {
                        let cells: Vec<Vec<usize>> = (0..cols)
                            .map(|ix| {
                                let mut v = Vec::new();
                                layout.push_traces_at(ix, iy, &mut v);
                                v
                            })
                            .collect();
                        self.extract_vertical_for_cells_async(&cells, cancel).await?
                    } else {
                        let indices: Vec<Option<usize>> =
                            (0..cols).map(|ix| layout.trace_idx(ix, iy)).collect();
                        self.extract_vertical_traces_async(&indices, cancel).await?
                    };
                    return Ok(Slice2D {
                        cols,
                        rows,
                        data,
                        col_labels,
                        headers,
                        row_start_ms: self.t0_ms,
                        row_step_ms: self.dt_ms,
                        is_time_slice: false,
                        col_axis_title: "Inline".to_string(),
                        row_axis_title: "Z".to_string(),
                    });
                }

                let sample_ix: Vec<usize> = (0..cols).step_by(stride).collect();
                let (s_data, s_headers) = if layout.is_grouped_stack() {
                    let cells: Vec<Vec<usize>> = sample_ix
                        .iter()
                        .map(|&ix| {
                            let mut v = Vec::new();
                            layout.push_traces_at(ix, iy, &mut v);
                            v
                        })
                        .collect();
                    self.extract_vertical_for_cells_async(&cells, cancel).await?
                } else {
                    let indices: Vec<Option<usize>> =
                        sample_ix.iter().map(|&ix| layout.trace_idx(ix, iy)).collect();
                    self.extract_vertical_traces_async(&indices, cancel).await?
                };
                let mut data = vec![0.0f32; cols * rows];
                let mut headers = vec![TraceHeader::default(); cols];
                for (k, &ix0) in sample_ix.iter().enumerate() {
                    let ix1 = (ix0 + stride).min(cols);
                    let src = &s_data[k * rows..(k + 1) * rows];
                    for ix in ix0..ix1 {
                        headers[ix] = s_headers[k].clone();
                        data[ix * rows..(ix + 1) * rows].copy_from_slice(src);
                    }
                }
                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Inline".to_string(),
                    row_axis_title: "Z".to_string(),
                })
            }
            SliceAxis::TimeSlice => {
                let iz = index.min(self.nz.saturating_sub(1));
                let cols = nx;
                let rows = ny;
                let mut data = vec![0.0f32; cols * rows];
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = vec![TraceHeader::default(); cols];
                for ix in 0..cols {
                    col_labels.push(il_vals.get(ix).copied().unwrap_or(ix as i32 + 1));
                }

                let h_step = if stride > 1 { stride } else { 1 };
                let mut header_queries = Vec::new();
                for ix in (0..cols).step_by(h_step) {
                    if let Some(ti) = layout.trace_idx(ix, 0) {
                        let off = self.data_start + (ti as u64) * (self.trace_bytes as u64);
                        header_queries.push((ix, (off, TRACE_HEADER_BYTES)));
                    }
                }
                if !header_queries.is_empty() {
                    if cancel.is_cancelled() {
                        return Err("Slice cancelled".to_string());
                    }
                    let h_ranges: Vec<(u64, usize)> =
                        header_queries.iter().map(|(_, r)| *r).collect();
                    let h_bufs = self.store.read_ranges(&h_ranges).await?;
                    for ((ix0, _), buf) in header_queries.into_iter().zip(h_bufs) {
                        if let Ok(arr) = <[u8; 240]>::try_from(buf) {
                            let hdr = TraceHeader::from_bytes_with(
                                arr,
                                &self.settings.mapping,
                                self.endian,
                            );
                            let ix1 = if h_step > 1 { (ix0 + h_step).min(cols) } else { ix0 + 1 };
                            for hslot in headers.iter_mut().take(ix1).skip(ix0) {
                                *hslot = hdr.clone();
                            }
                        }
                    }
                }

                if stride == 1 {
                    let grouped = layout.is_grouped_stack();
                    let mut sample_cells = Vec::with_capacity(cols * rows);
                    let mut tmp_tis = Vec::new();
                    for ix in 0..cols {
                        for iy in 0..rows {
                            tmp_tis.clear();
                            layout.push_traces_at(ix, iy, &mut tmp_tis);
                            for &ti in &tmp_tis {
                                let off = self.data_start
                                    + (ti as u64) * (self.trace_bytes as u64)
                                    + TRACE_HEADER_BYTES as u64
                                    + (iz as u64) * (self.bps as u64);
                                sample_cells.push((ix * rows + iy, off));
                            }
                        }
                    }

                    let mut counts = if grouped { vec![0u32; cols * rows] } else { Vec::new() };
                    let batch_sz = if self.store.is_remote() { 4096usize } else { 8192usize };
                    let mut pos = 0usize;
                    while pos < sample_cells.len() {
                        if cancel.is_cancelled() {
                            return Err("Slice cancelled".to_string());
                        }
                        let end = (pos + batch_sz).min(sample_cells.len());
                        let ranges: Vec<(u64, usize)> = sample_cells[pos..end]
                            .iter()
                            .map(|&(_, off)| (off, self.bps))
                            .collect();
                        let bufs = self.store.read_ranges(&ranges).await?;
                        for (&(dst, _), buf) in sample_cells[pos..end].iter().zip(bufs.iter()) {
                            let val = decode_sample_at_endian(buf, self.fmt, self.endian);
                            if grouped {
                                data[dst] += val;
                                counts[dst] += 1;
                            } else {
                                data[dst] = val;
                            }
                        }
                        pos = end;
                    }
                    if grouped {
                        for (d, &cnt) in data.iter_mut().zip(counts.iter()) {
                            if cnt > 1 {
                                *d /= cnt as f32;
                            }
                        }
                    }
                } else {
                    let grouped = layout.is_grouped_stack();
                    let mut sample_cells = Vec::new();
                    let mut tmp_tis = Vec::new();
                    for ix0 in (0..cols).step_by(stride) {
                        for iy0 in (0..rows).step_by(stride) {
                            tmp_tis.clear();
                            layout.push_traces_at(ix0, iy0, &mut tmp_tis);
                            for &ti in &tmp_tis {
                                let off = self.data_start
                                    + (ti as u64) * (self.trace_bytes as u64)
                                    + TRACE_HEADER_BYTES as u64
                                    + (iz as u64) * (self.bps as u64);
                                sample_cells.push((ix0, iy0, off));
                            }
                        }
                    }

                    let mut cell_sums = if grouped { vec![0.0f32; cols * rows] } else { Vec::new() };
                    let mut cell_cnts = if grouped { vec![0u32; cols * rows] } else { Vec::new() };
                    let batch_sz = if self.store.is_remote() { 4096usize } else { 8192usize };
                    let mut pos = 0usize;
                    while pos < sample_cells.len() {
                        if cancel.is_cancelled() {
                            return Err("Slice cancelled".to_string());
                        }
                        let end = (pos + batch_sz).min(sample_cells.len());
                        let ranges: Vec<(u64, usize)> = sample_cells[pos..end]
                            .iter()
                            .map(|&(_, _, off)| (off, self.bps))
                            .collect();
                        let bufs = self.store.read_ranges(&ranges).await?;
                        for (&(ix0, iy0, _), buf) in sample_cells[pos..end].iter().zip(bufs.iter()) {
                            let val = decode_sample_at_endian(buf, self.fmt, self.endian);
                            if grouped {
                                let cell = ix0 * rows + iy0;
                                cell_sums[cell] += val;
                                cell_cnts[cell] += 1;
                            } else {
                                let ix1 = (ix0 + stride).min(cols);
                                let iy1 = (iy0 + stride).min(rows);
                                for ix in ix0..ix1 {
                                    let base = ix * rows;
                                    for iy in iy0..iy1 {
                                        data[base + iy] = val;
                                    }
                                }
                            }
                        }
                        pos = end;
                    }
                    if grouped {
                        for ix0 in (0..cols).step_by(stride) {
                            for iy0 in (0..rows).step_by(stride) {
                                let cell = ix0 * rows + iy0;
                                let cnt = cell_cnts[cell];
                                let val = if cnt > 0 { cell_sums[cell] / cnt as f32 } else { 0.0 };
                                let ix1 = (ix0 + stride).min(cols);
                                let iy1 = (iy0 + stride).min(rows);
                                for ix in ix0..ix1 {
                                    let base = ix * rows;
                                    for iy in iy0..iy1 {
                                        data[base + iy] = val;
                                    }
                                }
                            }
                        }
                    }
                }

                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: xl_vals.first().copied().unwrap_or(1) as f32,
                    row_step_ms: 1.0,
                    is_time_slice: true,
                    col_axis_title: "Inline".to_string(),
                    row_axis_title: "Crossline".to_string(),
                })
            }
            SliceAxis::ArbitraryCut => {
                let cols = nx.max(ny).max(48);
                let rows = self.nz;
                let az = cut_az_deg.to_radians();
                let dip = cut_dip_deg.to_radians();
                let dir_x = az.cos();
                let dir_y = az.sin();
                let norm_x = -dir_y;
                let norm_y = dir_x;
                let off = cut_offset.clamp(-0.45, 0.45);
                let dip_shift = dip.tan() * 0.35;

                if stride > 1 {
                    let sample_cols: Vec<usize> = (0..cols).step_by(stride).collect();
                    let mut needed_coords: BTreeSet<(usize, usize)> = BTreeSet::new();
                    for &c in &sample_cols {
                        let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                        let u_base = 0.5 + s * dir_x + off * norm_x;
                        let v_base = 0.5 + s * dir_y + off * norm_y;
                        let ix_near = ((u_base.clamp(0.0, 1.0) * (nx.saturating_sub(1) as f32))
                            .round() as usize)
                            .min(nx - 1);
                        let iy_near = ((v_base.clamp(0.0, 1.0) * (ny.saturating_sub(1) as f32))
                            .round() as usize)
                            .min(ny - 1);
                        needed_coords.insert((ix_near, iy_near));
                        for r in 0..rows {
                            let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                            let u = u_base + (w - 0.5) * dip_shift * norm_x;
                            let v = v_base + (w - 0.5) * dip_shift * norm_y;
                            if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                                let ix_n = ((u * (nx.saturating_sub(1) as f32)).round() as usize)
                                    .min(nx - 1);
                                let iy_n = ((v * (ny.saturating_sub(1) as f32)).round() as usize)
                                    .min(ny - 1);
                                needed_coords.insert((ix_n, iy_n));
                            }
                        }
                    }

                    let coord_vec: Vec<(usize, usize)> = needed_coords.into_iter().collect();
                    let (fetched_data, fetched_headers) = if layout.is_grouped_stack() {
                        let cells: Vec<Vec<usize>> = coord_vec
                            .iter()
                            .map(|&(ix, iy)| {
                                let mut v = Vec::new();
                                layout.push_traces_at(ix, iy, &mut v);
                                v
                            })
                            .collect();
                        self.extract_vertical_for_cells_async(&cells, cancel).await?
                    } else {
                        let trace_indices: Vec<Option<usize>> = coord_vec
                            .iter()
                            .map(|&(ix, iy)| layout.trace_idx(ix, iy))
                            .collect();
                        self.extract_vertical_traces_async(&trace_indices, cancel).await?
                    };
                    if cancel.is_cancelled() {
                        return Err("Slice cancelled".to_string());
                    }

                    let mut trace_map: HashMap<(usize, usize), usize> =
                        HashMap::with_capacity(coord_vec.len());
                    for (k, coord) in coord_vec.into_iter().enumerate() {
                        trace_map.insert(coord, k);
                    }

                    let mut data = vec![0.0f32; cols * rows];
                    let col_labels: Vec<i32> = (0..cols).map(|c| c as i32 + 1).collect();
                    let mut headers = vec![TraceHeader::default(); cols];

                    for &c0 in &sample_cols {
                        let s = (c0 as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                        let u_base = 0.5 + s * dir_x + off * norm_x;
                        let v_base = 0.5 + s * dir_y + off * norm_y;
                        let ix_near = ((u_base.clamp(0.0, 1.0) * (nx.saturating_sub(1) as f32))
                            .round() as usize)
                            .min(nx - 1);
                        let iy_near = ((v_base.clamp(0.0, 1.0) * (ny.saturating_sub(1) as f32))
                            .round() as usize)
                            .min(ny - 1);
                        let hdr = trace_map
                            .get(&(ix_near, iy_near))
                            .map(|&k| fetched_headers[k].clone())
                            .unwrap_or_default();

                        let mut col_buf = vec![0.0f32; rows];
                        for (r, slot) in col_buf.iter_mut().enumerate() {
                            let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                            let u = u_base + (w - 0.5) * dip_shift * norm_x;
                            let v = v_base + (w - 0.5) * dip_shift * norm_y;
                            if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                                let ix_n = ((u * (nx.saturating_sub(1) as f32)).round() as usize)
                                    .min(nx - 1);
                                let iy_n = ((v * (ny.saturating_sub(1) as f32)).round() as usize)
                                    .min(ny - 1);
                                if let Some(&k) = trace_map.get(&(ix_n, iy_n)) {
                                    *slot = fetched_data[k * rows + r];
                                }
                            }
                        }

                        let c1 = (c0 + stride).min(cols);
                        for c in c0..c1 {
                            headers[c] = hdr.clone();
                            data[c * rows..(c + 1) * rows].copy_from_slice(&col_buf);
                        }
                    }

                    return Ok(Slice2D {
                        cols,
                        rows,
                        data,
                        col_labels,
                        headers,
                        row_start_ms: self.t0_ms,
                        row_step_ms: self.dt_ms,
                        is_time_slice: false,
                        col_axis_title: "Cut Trace".to_string(),
                        row_axis_title: "Z".to_string(),
                    });
                }

                // Full-resolution trilinear ArbitraryCut
                let mut needed_coords: BTreeSet<(usize, usize)> = BTreeSet::new();
                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    let ix_near = (u_base.clamp(0.0, 1.0) * (nx.saturating_sub(1) as f32)).round() as usize;
                    let iy_near = (v_base.clamp(0.0, 1.0) * (ny.saturating_sub(1) as f32)).round() as usize;
                    needed_coords.insert((ix_near.min(nx - 1), iy_near.min(ny - 1)));
                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            let fx = u * (nx.saturating_sub(1) as f32);
                            let fy = v * (ny.saturating_sub(1) as f32);
                            let x0 = (fx.floor() as usize).min(nx - 1);
                            let y0 = (fy.floor() as usize).min(ny - 1);
                            let x1 = (x0 + 1).min(nx - 1);
                            let y1 = (y0 + 1).min(ny - 1);
                            needed_coords.insert((x0, y0));
                            needed_coords.insert((x1, y0));
                            needed_coords.insert((x0, y1));
                            needed_coords.insert((x1, y1));
                        }
                    }
                }

                let coord_vec: Vec<(usize, usize)> = needed_coords.into_iter().collect();
                let (fetched_data, fetched_headers) = if layout.is_grouped_stack() {
                    let cells: Vec<Vec<usize>> = coord_vec
                        .iter()
                        .map(|&(ix, iy)| {
                            let mut v = Vec::new();
                            layout.push_traces_at(ix, iy, &mut v);
                            v
                        })
                        .collect();
                    self.extract_vertical_for_cells_async(&cells, cancel).await?
                } else {
                    let mut trace_indices = Vec::with_capacity(coord_vec.len());
                    for &(ix, iy) in &coord_vec {
                        trace_indices.push(layout.trace_idx(ix, iy));
                    }
                    self.extract_vertical_traces_async(&trace_indices, cancel).await?
                };
                if cancel.is_cancelled() {
                    return Err("Slice cancelled".to_string());
                }
                let mut trace_map: HashMap<(usize, usize), usize> =
                    HashMap::with_capacity(coord_vec.len());
                for (k, coord) in coord_vec.into_iter().enumerate() {
                    trace_map.insert(coord, k);
                }

                let sample_at_cached = |ix: usize, iy: usize, iz: usize| -> f32 {
                    if let Some(&k) = trace_map.get(&(ix, iy)) {
                        fetched_data[k * rows + iz]
                    } else {
                        0.0
                    }
                };

                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);

                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    col_labels.push(c as i32 + 1);
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    let ix_near = ((u_base.clamp(0.0, 1.0) * (nx.saturating_sub(1) as f32)).round() as usize)
                        .min(nx - 1);
                    let iy_near = ((v_base.clamp(0.0, 1.0) * (ny.saturating_sub(1) as f32)).round() as usize)
                        .min(ny - 1);
                    let hdr = trace_map
                        .get(&(ix_near, iy_near))
                        .map(|&k| fetched_headers[k].clone())
                        .unwrap_or_default();
                    headers.push(hdr);

                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        let val = if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            let fx = u * (nx.saturating_sub(1) as f32);
                            let fy = v * (ny.saturating_sub(1) as f32);
                            let fz = w * (rows.saturating_sub(1) as f32);

                            let x0 = (fx.floor() as usize).min(nx - 1);
                            let y0 = (fy.floor() as usize).min(ny - 1);
                            let z0 = (fz.floor() as usize).min(rows - 1);
                            let x1 = (x0 + 1).min(nx - 1);
                            let y1 = (y0 + 1).min(ny - 1);
                            let z1 = (z0 + 1).min(rows - 1);

                            let tx = fx - x0 as f32;
                            let ty = fy - y0 as f32;
                            let tz = fz - z0 as f32;

                            let c000 = sample_at_cached(x0, y0, z0);
                            let c100 = sample_at_cached(x1, y0, z0);
                            let c010 = sample_at_cached(x0, y1, z0);
                            let c110 = sample_at_cached(x1, y1, z0);
                            let c001 = sample_at_cached(x0, y0, z1);
                            let c101 = sample_at_cached(x1, y0, z1);
                            let c011 = sample_at_cached(x0, y1, z1);
                            let c111 = sample_at_cached(x1, y1, z1);

                            let c00 = c000 * (1.0 - tx) + c100 * tx;
                            let c10 = c010 * (1.0 - tx) + c110 * tx;
                            let c01 = c001 * (1.0 - tx) + c101 * tx;
                            let c11 = c011 * (1.0 - tx) + c111 * tx;

                            let c0 = c00 * (1.0 - ty) + c10 * ty;
                            let c1 = c01 * (1.0 - ty) + c11 * ty;

                            c0 * (1.0 - tz) + c1 * tz
                        } else {
                            0.0
                        };
                        data.push(val);
                    }
                }

                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Cut Trace".to_string(),
                    row_axis_title: "Z".to_string(),
                })
            }
        }
    }

    fn extract_slice_impl(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        cancel: &CancelToken,
    ) -> Result<Slice2D, String> {
        let layout = self.layout.read().unwrap().clone();
        let (nx, ny, _) = layout.dims();
        let il_vals = layout.inline_values();
        let xl_vals = layout.xline_values();

        match axis {
            SliceAxis::Inline => {
                let ix = index.min(nx.saturating_sub(1));
                let cols = ny;
                let rows = self.nz;
                let mut col_labels = Vec::with_capacity(cols);
                for iy in 0..cols {
                    col_labels.push(xl_vals.get(iy).copied().unwrap_or(iy as i32 + 1));
                }
                let (data, headers) = if layout.is_grouped_stack() {
                    let cells: Vec<Vec<usize>> = (0..cols)
                        .map(|iy| {
                            let mut v = Vec::new();
                            layout.push_traces_at(ix, iy, &mut v);
                            v
                        })
                        .collect();
                    self.extract_vertical_for_cells(&cells, cancel)?
                } else {
                    let indices: Vec<Option<usize>> =
                        (0..cols).map(|iy| layout.trace_idx(ix, iy)).collect();
                    self.extract_vertical_traces(&indices, cancel)?
                };
                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Crossline".to_string(),
                    row_axis_title: "Z".to_string(),
                })
            }
            SliceAxis::Crossline => {
                let iy = index.min(ny.saturating_sub(1));
                let cols = nx;
                let rows = self.nz;
                let mut col_labels = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(il_vals.get(ix).copied().unwrap_or(ix as i32 + 1));
                }
                let (data, headers) = if layout.is_grouped_stack() {
                    let cells: Vec<Vec<usize>> = (0..cols)
                        .map(|ix| {
                            let mut v = Vec::new();
                            layout.push_traces_at(ix, iy, &mut v);
                            v
                        })
                        .collect();
                    self.extract_vertical_for_cells(&cells, cancel)?
                } else {
                    let indices: Vec<Option<usize>> =
                        (0..cols).map(|ix| layout.trace_idx(ix, iy)).collect();
                    self.extract_vertical_traces(&indices, cancel)?
                };
                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Inline".to_string(),
                    row_axis_title: "Z".to_string(),
                })
            }
            SliceAxis::TimeSlice => {
                let iz = index.min(self.nz.saturating_sub(1));
                let cols = nx;
                let rows = ny;
                let mut data = vec![0.0f32; cols * rows];
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = vec![TraceHeader::default(); cols];

                let mut header_queries = Vec::new();
                for ix in 0..cols {
                    col_labels.push(il_vals.get(ix).copied().unwrap_or(ix as i32 + 1));
                    if let Some(ti) = layout.trace_idx(ix, 0) {
                        let off = self.data_start + (ti as u64) * (self.trace_bytes as u64);
                        header_queries.push((ix, (off, TRACE_HEADER_BYTES)));
                    }
                }
                if !header_queries.is_empty() {
                    let h_ranges: Vec<(u64, usize)> =
                        header_queries.iter().map(|(_, r)| *r).collect();
                    let h_bufs = self.store.read_ranges_sync(&h_ranges)?;
                    for ((ix, _), buf) in header_queries.into_iter().zip(h_bufs) {
                        if let Ok(arr) = <[u8; 240]>::try_from(buf) {
                            headers[ix] = TraceHeader::from_bytes_with(
                                arr,
                                &self.settings.mapping,
                                self.endian,
                            );
                        }
                    }
                }

                let grouped = layout.is_grouped_stack();
                let mut sample_cells = Vec::with_capacity(cols * rows);
                let mut tmp_tis = Vec::new();
                for ix in 0..cols {
                    for iy in 0..rows {
                        tmp_tis.clear();
                        layout.push_traces_at(ix, iy, &mut tmp_tis);
                        for &ti in &tmp_tis {
                            let off = self.data_start
                                + (ti as u64) * (self.trace_bytes as u64)
                                + TRACE_HEADER_BYTES as u64
                                + (iz as u64) * (self.bps as u64);
                            sample_cells.push((ix * rows + iy, off));
                        }
                    }
                }

                let mut counts = if grouped { vec![0u32; cols * rows] } else { Vec::new() };
                let batch_sz = 8192usize;
                let mut pos = 0usize;
                while pos < sample_cells.len() {
                    if cancel.is_cancelled() {
                        return Err("Slice cancelled".to_string());
                    }
                    let end = (pos + batch_sz).min(sample_cells.len());
                    let ranges: Vec<(u64, usize)> = sample_cells[pos..end]
                        .iter()
                        .map(|&(_, off)| (off, self.bps))
                        .collect();
                    let bufs = self.store.read_ranges_sync(&ranges)?;
                    for (&(dst, _), buf) in sample_cells[pos..end].iter().zip(bufs.iter()) {
                        let val = decode_sample_at_endian(buf, self.fmt, self.endian);
                        if grouped {
                            data[dst] += val;
                            counts[dst] += 1;
                        } else {
                            data[dst] = val;
                        }
                    }
                    pos = end;
                }
                if grouped {
                    for (d, &cnt) in data.iter_mut().zip(counts.iter()) {
                        if cnt > 1 {
                            *d /= cnt as f32;
                        }
                    }
                }

                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: xl_vals.first().copied().unwrap_or(1) as f32,
                    row_step_ms: 1.0,
                    is_time_slice: true,
                    col_axis_title: "Inline".to_string(),
                    row_axis_title: "Crossline".to_string(),
                })
            }
            SliceAxis::ArbitraryCut => {
                let cols = nx.max(ny).max(48);
                let rows = self.nz;
                let az = cut_az_deg.to_radians();
                let dip = cut_dip_deg.to_radians();
                let dir_x = az.cos();
                let dir_y = az.sin();
                let norm_x = -dir_y;
                let norm_y = dir_x;
                let off = cut_offset.clamp(-0.45, 0.45);
                let dip_shift = dip.tan() * 0.35;

                // Gather all unique (ix, iy) traces needed across the cut plane
                let mut needed_coords: BTreeSet<(usize, usize)> = BTreeSet::new();
                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    let ix_near = (u_base.clamp(0.0, 1.0) * (nx.saturating_sub(1) as f32)).round() as usize;
                    let iy_near = (v_base.clamp(0.0, 1.0) * (ny.saturating_sub(1) as f32)).round() as usize;
                    needed_coords.insert((ix_near.min(nx - 1), iy_near.min(ny - 1)));
                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            let fx = u * (nx.saturating_sub(1) as f32);
                            let fy = v * (ny.saturating_sub(1) as f32);
                            let x0 = (fx.floor() as usize).min(nx - 1);
                            let y0 = (fy.floor() as usize).min(ny - 1);
                            let x1 = (x0 + 1).min(nx - 1);
                            let y1 = (y0 + 1).min(ny - 1);
                            needed_coords.insert((x0, y0));
                            needed_coords.insert((x1, y0));
                            needed_coords.insert((x0, y1));
                            needed_coords.insert((x1, y1));
                        }
                    }
                }

                let coord_vec: Vec<(usize, usize)> = needed_coords.into_iter().collect();
                let (fetched_data, fetched_headers) = if layout.is_grouped_stack() {
                    let cells: Vec<Vec<usize>> = coord_vec
                        .iter()
                        .map(|&(ix, iy)| {
                            let mut v = Vec::new();
                            layout.push_traces_at(ix, iy, &mut v);
                            v
                        })
                        .collect();
                    self.extract_vertical_for_cells(&cells, cancel)?
                } else {
                    let mut trace_indices = Vec::with_capacity(coord_vec.len());
                    for &(ix, iy) in &coord_vec {
                        trace_indices.push(layout.trace_idx(ix, iy));
                    }
                    self.extract_vertical_traces(&trace_indices, cancel)?
                };
                let mut trace_map: HashMap<(usize, usize), usize> =
                    HashMap::with_capacity(coord_vec.len());
                for (k, coord) in coord_vec.into_iter().enumerate() {
                    trace_map.insert(coord, k);
                }

                let sample_at_cached = |ix: usize, iy: usize, iz: usize| -> f32 {
                    if let Some(&k) = trace_map.get(&(ix, iy)) {
                        fetched_data[k * rows + iz]
                    } else {
                        0.0
                    }
                };

                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);

                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    col_labels.push(c as i32 + 1);
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    let ix_near = ((u_base.clamp(0.0, 1.0) * (nx.saturating_sub(1) as f32)).round() as usize)
                        .min(nx - 1);
                    let iy_near = ((v_base.clamp(0.0, 1.0) * (ny.saturating_sub(1) as f32)).round() as usize)
                        .min(ny - 1);
                    let hdr = trace_map
                        .get(&(ix_near, iy_near))
                        .map(|&k| fetched_headers[k].clone())
                        .unwrap_or_default();
                    headers.push(hdr);

                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        let val = if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            let fx = u * (nx.saturating_sub(1) as f32);
                            let fy = v * (ny.saturating_sub(1) as f32);
                            let fz = w * (rows.saturating_sub(1) as f32);

                            let x0 = (fx.floor() as usize).min(nx - 1);
                            let y0 = (fy.floor() as usize).min(ny - 1);
                            let z0 = (fz.floor() as usize).min(rows - 1);
                            let x1 = (x0 + 1).min(nx - 1);
                            let y1 = (y0 + 1).min(ny - 1);
                            let z1 = (z0 + 1).min(rows - 1);

                            let tx = fx - x0 as f32;
                            let ty = fy - y0 as f32;
                            let tz = fz - z0 as f32;

                            let c000 = sample_at_cached(x0, y0, z0);
                            let c100 = sample_at_cached(x1, y0, z0);
                            let c010 = sample_at_cached(x0, y1, z0);
                            let c110 = sample_at_cached(x1, y1, z0);
                            let c001 = sample_at_cached(x0, y0, z1);
                            let c101 = sample_at_cached(x1, y0, z1);
                            let c011 = sample_at_cached(x0, y1, z1);
                            let c111 = sample_at_cached(x1, y1, z1);

                            let c00 = c000 * (1.0 - tx) + c100 * tx;
                            let c10 = c010 * (1.0 - tx) + c110 * tx;
                            let c01 = c001 * (1.0 - tx) + c101 * tx;
                            let c11 = c011 * (1.0 - tx) + c111 * tx;

                            let c0 = c00 * (1.0 - ty) + c10 * ty;
                            let c1 = c01 * (1.0 - ty) + c11 * ty;

                            c0 * (1.0 - tz) + c1 * tz
                        } else {
                            0.0
                        };
                        data.push(val);
                    }
                }

                Ok(Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Cut Trace".to_string(),
                    row_axis_title: "Z".to_string(),
                })
            }
        }
    }
}

#[async_trait]
impl VolumeSource for SegyOutOfCoreSource {
    fn id(&self) -> u64 {
        self.id
    }

    fn uri(&self) -> &str {
        self.store.uri()
    }

    fn backend_label(&self) -> &'static str {
        self.store.backend_label()
    }

    fn metadata(&self) -> VolumeMetadata {
        let layout = self.layout.read().unwrap().clone();
        let (nx, ny, is_3d) = layout.dims();
        VolumeMetadata {
            name: self.name.clone(),
            uri: self.store.uri().to_string(),
            ebcdic_text: self.ebcdic_text.clone(),
            bin_header: self.bin_header.clone(),
            n_traces: self.n_traces,
            nz: self.nz,
            nx,
            ny,
            inline_values: layout.inline_values(),
            xline_values: layout.xline_values(),
            dt_ms: self.dt_ms,
            t0_ms: self.t0_ms,
            is_3d,
            min_amp: self.min_amp,
            max_amp: self.max_amp,
            rms_amp: self.rms_amp,
            sampled_values: self.sampled_values.clone(),
            geometry_status: layout.geometry_status(),
        }
    }

    fn geometry_status(&self) -> GeometryStatus {
        self.layout.read().unwrap().geometry_status()
    }

    fn geometry_gen(&self) -> u64 {
        self.geom_gen.load(Ordering::Acquire)
    }

    fn is_remote(&self) -> bool {
        self.store.is_remote()
    }

    fn supports_progressive_preview(&self) -> bool {
        self.store.is_remote()
    }

    fn read_slice_sync(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
    ) -> Result<Slice2D, String> {
        let cancel = CancelToken::new();
        self.extract_slice_impl(axis, index, cut_az_deg, cut_dip_deg, cut_offset, &cancel)
    }

    async fn read_slice(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        cancel: CancelToken,
    ) -> Result<Slice2D, String> {
        self.extract_slice_async(axis, index, cut_az_deg, cut_dip_deg, cut_offset, 1, &cancel)
            .await
    }

    async fn read_slice_strided(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        stride: usize,
        cancel: CancelToken,
    ) -> Result<Slice2D, String> {
        self.extract_slice_async(
            axis,
            index,
            cut_az_deg,
            cut_dip_deg,
            cut_offset,
            stride,
            &cancel,
        )
        .await
    }

    fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String> {
        if trace_idx >= self.n_traces {
            return Err(format!("Trace index {trace_idx} out of range ({})", self.n_traces));
        }
        let off = self.data_start + (trace_idx as u64) * (self.trace_bytes as u64);
        let raw = self.store.read_range_sync(off, self.trace_bytes)?;
        let mut hdrs = Vec::with_capacity(1);
        let mut samps = Vec::with_capacity(self.nz);
        self.fetch_trace_into(&raw, &mut hdrs, &mut samps)?;
        Ok((hdrs.pop().unwrap_or_default(), samps))
    }

    fn read_trace_headers_page(&self, start: usize, count: usize) -> Result<Vec<TraceHeader>, String> {
        if start >= self.n_traces || count == 0 {
            return Ok(Vec::new());
        }
        let end = (start + count).min(self.n_traces);
        let mut ranges = Vec::with_capacity(end - start);
        for ti in start..end {
            let off = self.data_start + (ti as u64) * (self.trace_bytes as u64);
            ranges.push((off, TRACE_HEADER_BYTES));
        }
        let bufs = self.store.read_ranges_sync(&ranges)?;
        let mut out = Vec::with_capacity(bufs.len());
        for buf in bufs {
            let arr: [u8; 240] = buf
                .try_into()
                .map_err(|_| "Short trace header page read".to_string())?;
            out.push(TraceHeader::from_bytes_with(
                arr,
                &self.settings.mapping,
                self.endian,
            ));
        }
        Ok(out)
    }

    fn supports_full_index(&self) -> bool {
        true
    }

    fn build_full_index(
        &self,
        progress_permille: Arc<AtomicU32>,
        cancel: CancelToken,
    ) -> Result<VolumeMetadata, String> {
        let new_layout = scan_headers_build_index(
            self.store.as_ref(),
            self.data_start,
            self.trace_bytes,
            self.n_traces,
            &self.cache_key,
            &self.cache,
            &self.settings.mapping,
            self.endian,
            progress_permille,
            cancel,
        )?;
        *self.layout.write().unwrap() = new_layout;
        self.geom_gen.fetch_add(1, Ordering::Release);
        Ok(self.metadata())
    }

    fn dataset_kind(&self) -> DatasetKind {
        DatasetKind::Segy
    }

    fn inspect(&self) -> DatasetInspection {
        let meta = self.metadata();
        let info = self.multidim_info.read().unwrap().clone();
        let filt = self.active_filter.read().unwrap().clone();
        let mut tree = vec![
            ("EBCDIC Header".to_string(), "3200 bytes textual header".to_string()),
            ("Binary Header".to_string(), format!("400 bytes (fmt {}, dt {:.3} ms, nz {})", self.fmt, self.dt_ms, self.nz)),
            ("Trace Pool".to_string(), format!("{} traces ({} bytes/trace)", self.n_traces, self.trace_bytes)),
            ("Active 3D Grid".to_string(), format!("{} ({}) × {} ({}) × {} samples", meta.nx, filt.x_axis.label(), meta.ny, filt.y_axis.label(), meta.nz)),
        ];
        if info.estimated_max_fold > 1 {
            tree.push((
                "Bin Fold".to_string(),
                format!("Up to {} traces/bin ({} / {} traces active)", info.estimated_max_fold, info.matched_traces, info.total_traces),
            ));
        }
        let mut props = vec![
            ("Format".to_string(), "SEG-Y".to_string()),
            ("Backend".to_string(), self.store.backend_label().to_string()),
            ("URI".to_string(), self.store.uri().to_string()),
            ("Grid Size".to_string(), format!("{} × {} × {}", meta.nx, meta.ny, meta.nz)),
            ("Total Traces".to_string(), self.n_traces.to_string()),
            ("Matched Traces".to_string(), info.matched_traces.to_string()),
            ("Est. Max Fold".to_string(), info.estimated_max_fold.to_string()),
            ("Sample Format Code".to_string(), format!("{} ({})", self.fmt, sample_format_name(self.fmt))),
            ("Byte Order".to_string(), format!("{} ({})", self.endian.label(), self.endian_source.label())),
            (
                "Geometry Bytes".to_string(),
                format!(
                    "IL {} ({}), XL {} ({})",
                    self.settings.mapping.inline.byte_1based,
                    self.settings.mapping.inline.kind.label(),
                    self.settings.mapping.crossline.byte_1based,
                    self.settings.mapping.crossline.kind.label()
                ),
            ),
            ("Sample Interval".to_string(), format!("{:.3} ms", self.dt_ms)),
            ("Start Time (t0)".to_string(), format!("{:.3} ms", self.t0_ms)),
            ("Amplitude (Min / Max / RMS)".to_string(), format!("{:.4} / {:.4} / {:.4}", self.min_amp, self.max_amp, self.rms_amp)),
        ];
        for h in &info.varying_headers {
            props.push((
                format!("Header: {}", h.field.label_with(&self.settings.mapping)),
                format!("[{} .. {}] ({} unique{})", h.min_val, h.max_val, h.unique_values.len(), if h.total_unique_capped { "+" } else { "" }),
            ));
        }
        DatasetInspection {
            kind: DatasetKind::Segy,
            format_summary: format!("SEG-Y · {} · {} ({} traces, max fold {})", self.endian.short_label(), self.store.backend_label(), self.n_traces, info.estimated_max_fold),
            structure_tree: tree,
            properties: props,
            raw_metadata_json: None,
        }
    }

    fn segy_filter(&self) -> Option<SegyDimensionFilter> {
        Some(self.active_filter.read().unwrap().clone())
    }

    fn segy_multidim_info(&self) -> Option<SegyMultiDimInfo> {
        Some(self.multidim_info.read().unwrap().clone())
    }

    fn apply_segy_filter(&self, filter: SegyDimensionFilter) -> Result<VolumeMetadata, String> {
        self.apply_segy_filter_impl(filter)
    }

    fn segy_read_settings(&self) -> Option<(SegyReadSettings, Endian, EndianSource)> {
        Some((self.settings, self.endian, self.endian_source))
    }

    fn segy_detected_candidate(&self) -> Option<GeometryCandidate> {
        self.detected_candidate.clone()
    }

    fn segy_preview_settings(&self, settings: SegyReadSettings) -> Result<SettingsPreview, String> {
        settings.validate()?;
        let file_len = self.store.len();
        let (resolved_endian, endian_source) =
            resolve_endian_for_store(self.store.as_ref(), &self.bin_header.raw, settings.endian);
        let bin = BinaryHeader::from_bytes_endian(self.bin_header.raw, resolved_endian);
        let nz = (bin.samples_per_trace.max(1)) as usize;
        let bps = bytes_per_sample_for_format(bin.data_sample_format)?;
        let trace_bytes = TRACE_HEADER_BYTES + nz * bps;
        let data_start = trace_data_start_offset(&bin, file_len);
        let n_traces = ((file_len.saturating_sub(data_start)) as usize) / trace_bytes;
        if n_traces == 0 {
            return Err("No traces found with the selected byte order.".to_string());
        }
        let samples = sample_headers_for_detection(self.store.as_ref(), data_start, trace_bytes, n_traces)?;
        let (rows, grid) =
            summarize_preview_headers(&samples, n_traces, &settings.mapping, resolved_endian);
        Ok(SettingsPreview {
            resolved_endian,
            endian_source,
            n_traces,
            sample_format: bin.data_sample_format,
            extended_headers: bin.extended_textual_headers,
            rows,
            grid,
        })
    }

    fn segy_auto_detect(&self, endian_choice: EndianChoice) -> Result<Vec<GeometryCandidate>, String> {
        let file_len = self.store.len();
        let (resolved_endian, _) =
            resolve_endian_for_store(self.store.as_ref(), &self.bin_header.raw, endian_choice);
        let bin = BinaryHeader::from_bytes_endian(self.bin_header.raw, resolved_endian);
        let nz = (bin.samples_per_trace.max(1)) as usize;
        let bps = bytes_per_sample_for_format(bin.data_sample_format)?;
        let trace_bytes = TRACE_HEADER_BYTES + nz * bps;
        let data_start = trace_data_start_offset(&bin, file_len);
        let n_traces = ((file_len.saturating_sub(data_start)) as usize) / trace_bytes;
        if n_traces < 4 {
            return Ok(Vec::new());
        }
        let samples = sample_headers_for_detection(self.store.as_ref(), data_start, trace_bytes, n_traces)?;
        Ok(detect_geometry_bytes(&samples, n_traces, resolved_endian))
    }

    fn segy_reopen_with_settings(
        &self,
        settings: SegyReadSettings,
    ) -> Result<Arc<dyn VolumeSource>, String> {
        let reopened = Self::open_with_settings(
            self.store.clone(),
            self.name.clone(),
            self.cache.clone(),
            settings,
        )?;
        Ok(Arc::new(reopened))
    }
}

/// In-memory VolumeSource used for synthetic demo cubes, resampled volumes, and tests.
pub struct MemoryVolumeSource {
    id: u64,
    name: String,
    uri: String,
    ebcdic_text: String,
    bin_header: BinaryHeader,
    trace_headers: Vec<TraceHeader>,
    samples: Vec<f32>,
    n_traces: usize,
    nz: usize,
    nx: usize,
    ny: usize,
    inline_values: Vec<i32>,
    xline_values: Vec<i32>,
    grid: Vec<Option<usize>>,
    dt_ms: f32,
    t0_ms: f32,
    is_3d: bool,
    min_amp: f32,
    max_amp: f32,
    rms_amp: f32,
    sampled_values: Vec<f32>,
}

impl MemoryVolumeSource {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: String,
        uri: String,
        ebcdic_text: String,
        bin_header: BinaryHeader,
        trace_headers: Vec<TraceHeader>,
        samples: Vec<f32>,
        nz: usize,
        dt_ms: f32,
        t0_ms: f32,
    ) -> Self {
        let n_traces = trace_headers.len();
        let mut il_set = BTreeSet::new();
        let mut xl_set = BTreeSet::new();
        for h in &trace_headers {
            il_set.insert(h.inline_no);
            xl_set.insert(h.crossline_no);
        }
        let (is_3d, nx, ny, inline_values, xline_values, grid) =
            if il_set.len() > 1 && xl_set.len() > 1 {
                let il_v: Vec<i32> = il_set.into_iter().collect();
                let xl_v: Vec<i32> = xl_set.into_iter().collect();
                let nx = il_v.len();
                let ny = xl_v.len();
                let mut g = vec![None; nx * ny];
                for (ti, h) in trace_headers.iter().enumerate() {
                    if let (Ok(ix), Ok(iy)) = (
                        il_v.binary_search(&h.inline_no),
                        xl_v.binary_search(&h.crossline_no),
                    ) {
                        g[ix * ny + iy] = Some(ti);
                    }
                }
                (true, nx, ny, il_v, xl_v, g)
            } else {
                (
                    false,
                    1,
                    n_traces.max(1),
                    vec![1],
                    (1..=n_traces as i32).collect(),
                    (0..n_traces).map(Some).collect(),
                )
            };

        let mut mn = f32::INFINITY;
        let mut mx = f32::NEG_INFINITY;
        let mut sum_sq = 0.0f64;
        let stride = (samples.len() / 65_536).max(1);
        let mut sampled_values = Vec::with_capacity(samples.len().min(65_536));
        for (i, &v) in samples.iter().enumerate() {
            if v.is_finite() {
                if v < mn {
                    mn = v;
                }
                if v > mx {
                    mx = v;
                }
                sum_sq += (v as f64) * (v as f64);
                if i % stride == 0 && sampled_values.len() < 65_536 {
                    sampled_values.push(v);
                }
            }
        }
        let min_amp = if mn.is_finite() { mn } else { -1.0 };
        let max_amp = if mx.is_finite() { mx } else { 1.0 };
        let rms_amp = if samples.is_empty() {
            0.0
        } else {
            (sum_sq / (samples.len() as f64)).sqrt() as f32
        };

        Self {
            id: next_volume_id(),
            name,
            uri,
            ebcdic_text,
            bin_header,
            trace_headers,
            samples,
            n_traces,
            nz,
            nx,
            ny,
            inline_values,
            xline_values,
            grid,
            dt_ms,
            t0_ms,
            is_3d,
            min_amp,
            max_amp,
            rms_amp,
            sampled_values,
        }
    }

    #[inline]
    fn sample_at(&self, ix: usize, iy: usize, iz: usize) -> f32 {
        if ix >= self.nx || iy >= self.ny || iz >= self.nz {
            return 0.0;
        }
        if let Some(ti) = self.grid[ix * self.ny + iy] {
            self.samples[ti * self.nz + iz]
        } else {
            0.0
        }
    }

    fn sample_trilinear(&self, u: f32, v: f32, w: f32) -> f32 {
        if self.nx == 0 || self.ny == 0 || self.nz == 0 {
            return 0.0;
        }
        let fx = u.clamp(0.0, 1.0) * (self.nx.saturating_sub(1) as f32);
        let fy = v.clamp(0.0, 1.0) * (self.ny.saturating_sub(1) as f32);
        let fz = w.clamp(0.0, 1.0) * (self.nz.saturating_sub(1) as f32);

        let x0 = (fx.floor() as usize).min(self.nx - 1);
        let y0 = (fy.floor() as usize).min(self.ny - 1);
        let z0 = (fz.floor() as usize).min(self.nz - 1);
        let x1 = (x0 + 1).min(self.nx - 1);
        let y1 = (y0 + 1).min(self.ny - 1);
        let z1 = (z0 + 1).min(self.nz - 1);

        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let tz = fz - z0 as f32;

        let c000 = self.sample_at(x0, y0, z0);
        let c100 = self.sample_at(x1, y0, z0);
        let c010 = self.sample_at(x0, y1, z0);
        let c110 = self.sample_at(x1, y1, z0);
        let c001 = self.sample_at(x0, y0, z1);
        let c101 = self.sample_at(x1, y0, z1);
        let c011 = self.sample_at(x0, y1, z1);
        let c111 = self.sample_at(x1, y1, z1);

        let c00 = c000 * (1.0 - tx) + c100 * tx;
        let c10 = c010 * (1.0 - tx) + c110 * tx;
        let c01 = c001 * (1.0 - tx) + c101 * tx;
        let c11 = c011 * (1.0 - tx) + c111 * tx;

        let c0 = c00 * (1.0 - ty) + c10 * ty;
        let c1 = c01 * (1.0 - ty) + c11 * ty;

        c0 * (1.0 - tz) + c1 * tz
    }
}

#[async_trait]
impl VolumeSource for MemoryVolumeSource {
    fn id(&self) -> u64 {
        self.id
    }

    fn uri(&self) -> &str {
        &self.uri
    }

    fn backend_label(&self) -> &'static str {
        "In-Memory"
    }

    fn metadata(&self) -> VolumeMetadata {
        VolumeMetadata {
            name: self.name.clone(),
            uri: self.uri.clone(),
            ebcdic_text: self.ebcdic_text.clone(),
            bin_header: self.bin_header.clone(),
            n_traces: self.n_traces,
            nz: self.nz,
            nx: self.nx,
            ny: self.ny,
            inline_values: self.inline_values.clone(),
            xline_values: self.xline_values.clone(),
            dt_ms: self.dt_ms,
            t0_ms: self.t0_ms,
            is_3d: self.is_3d,
            min_amp: self.min_amp,
            max_amp: self.max_amp,
            rms_amp: self.rms_amp,
            sampled_values: self.sampled_values.clone(),
            geometry_status: GeometryStatus::IndexedExact,
        }
    }

    fn geometry_status(&self) -> GeometryStatus {
        GeometryStatus::IndexedExact
    }

    fn read_slice_sync(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
    ) -> Result<Slice2D, String> {
        let slice = match axis {
            SliceAxis::Inline => {
                let ix = index.min(self.nx.saturating_sub(1));
                let cols = self.ny;
                let rows = self.nz;
                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for iy in 0..cols {
                    col_labels.push(self.xline_values.get(iy).copied().unwrap_or(iy as i32 + 1));
                    if let Some(ti) = self.grid.get(ix * self.ny + iy).copied().flatten() {
                        let start = ti * self.nz;
                        data.extend_from_slice(&self.samples[start..start + self.nz]);
                        headers.push(self.trace_headers[ti].clone());
                    } else {
                        data.resize(data.len() + rows, 0.0);
                        headers.push(TraceHeader::default());
                    }
                }
                Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Crossline".to_string(),
                    row_axis_title: "Z".to_string(),
                }
            }
            SliceAxis::Crossline => {
                let iy = index.min(self.ny.saturating_sub(1));
                let cols = self.nx;
                let rows = self.nz;
                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(self.inline_values.get(ix).copied().unwrap_or(ix as i32 + 1));
                    if let Some(ti) = self.grid.get(ix * self.ny + iy).copied().flatten() {
                        let start = ti * self.nz;
                        data.extend_from_slice(&self.samples[start..start + self.nz]);
                        headers.push(self.trace_headers[ti].clone());
                    } else {
                        data.resize(data.len() + rows, 0.0);
                        headers.push(TraceHeader::default());
                    }
                }
                Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Inline".to_string(),
                    row_axis_title: "Z".to_string(),
                }
            }
            SliceAxis::TimeSlice => {
                let iz = index.min(self.nz.saturating_sub(1));
                let cols = self.nx;
                let rows = self.ny;
                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(self.inline_values.get(ix).copied().unwrap_or(ix as i32 + 1));
                    for iy in 0..rows {
                        data.push(self.sample_at(ix, iy, iz));
                    }
                    if let Some(ti) = self.grid.get(ix * self.ny).copied().flatten() {
                        headers.push(self.trace_headers[ti].clone());
                    } else {
                        headers.push(TraceHeader::default());
                    }
                }
                Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.xline_values.first().copied().unwrap_or(1) as f32,
                    row_step_ms: 1.0,
                    is_time_slice: true,
                    col_axis_title: "Inline".to_string(),
                    row_axis_title: "Crossline".to_string(),
                }
            }
            SliceAxis::ArbitraryCut => {
                let cols = self.nx.max(self.ny).max(48);
                let rows = self.nz;
                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);

                let az = cut_az_deg.to_radians();
                let dip = cut_dip_deg.to_radians();
                let dir_x = az.cos();
                let dir_y = az.sin();
                let norm_x = -dir_y;
                let norm_y = dir_x;
                let off = cut_offset.clamp(-0.45, 0.45);
                let dip_shift = dip.tan() * 0.35;

                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    col_labels.push(c as i32 + 1);
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    let ix_near = (u_base.clamp(0.0, 1.0) * (self.nx.saturating_sub(1) as f32)).round() as usize;
                    let iy_near = (v_base.clamp(0.0, 1.0) * (self.ny.saturating_sub(1) as f32)).round() as usize;
                    let hdr = self
                        .grid
                        .get(ix_near * self.ny + iy_near)
                        .copied()
                        .flatten()
                        .map(|ti| self.trace_headers[ti].clone())
                        .unwrap_or_default();
                    headers.push(hdr);

                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        let val = if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            self.sample_trilinear(u, v, w)
                        } else {
                            0.0
                        };
                        data.push(val);
                    }
                }
                Slice2D {
                    cols,
                    rows,
                    data,
                    col_labels,
                    headers,
                    row_start_ms: self.t0_ms,
                    row_step_ms: self.dt_ms,
                    is_time_slice: false,
                    col_axis_title: "Cut Trace".to_string(),
                    row_axis_title: "Z".to_string(),
                }
            }
        };
        Ok(slice)
    }

    async fn read_slice(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        _cancel: CancelToken,
    ) -> Result<Slice2D, String> {
        self.read_slice_sync(axis, index, cut_az_deg, cut_dip_deg, cut_offset)
    }

    fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String> {
        if trace_idx >= self.n_traces {
            return Err(format!("Trace index {trace_idx} out of range"));
        }
        let start = trace_idx * self.nz;
        Ok((
            self.trace_headers[trace_idx].clone(),
            self.samples[start..start + self.nz].to_vec(),
        ))
    }

    fn read_trace_headers_page(&self, start: usize, count: usize) -> Result<Vec<TraceHeader>, String> {
        if start >= self.n_traces || count == 0 {
            return Ok(Vec::new());
        }
        let end = (start + count).min(self.n_traces);
        Ok(self.trace_headers[start..end].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segy::SeismicVolume;
    use crate::storage::{open_local_store, LocalIoMode};

    fn write_synthetic_segy(
        path: &std::path::Path,
        nx: usize,
        ny: usize,
        nz: usize,
        drop_trace: Option<(usize, usize)>,
    ) {
        // Build custom size volume and write to disk
        let dt_ms = 2.0f32;
        let mut trace_headers = Vec::new();
        let mut samples = Vec::new();
        let mut seq = 1i32;
        for ix in 0..nx {
            for iy in 0..ny {
                if drop_trace == Some((ix, iy)) {
                    continue;
                }
                let mut th = TraceHeader {
                    trace_seq_line: seq,
                    trace_seq_file: seq,
                    inline_no: 100 + ix as i32 * 2,
                    crossline_no: 200 + iy as i32 * 5,
                    sample_count: nz as i16,
                    sample_interval_us: 2000,
                    ..Default::default()
                };
                th.sync_to_raw();
                trace_headers.push(th);
                for iz in 0..nz {
                    samples.push((ix * 100 + iy * 10 + iz) as f32 * 0.1);
                }
                seq += 1;
            }
        }
        let mut bin = BinaryHeader {
            samples_per_trace: nz as i16,
            sample_interval_us: 2000,
            data_sample_format: 5,
            ..Default::default()
        };
        bin.sync_to_raw();
        let src = Arc::new(MemoryVolumeSource::new(
            "test.sgy".to_string(),
            path.to_string_lossy().to_string(),
            "C 1 TEST".to_string(),
            bin,
            trace_headers,
            samples,
            nz,
            dt_ms,
            0.0,
        ));
        let vol = SeismicVolume::from_source(src, None);
        vol.save_to_file(path).unwrap();
    }

    #[test]
    fn regular_segy_o1_probe_and_slices_match_mmap_and_pread() {
        let dir = std::env::temp_dir().join(format!("vp_ooc_reg_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let segy_path = dir.join("reg.sgy");
        write_synthetic_segy(&segy_path, 8, 6, 32, None);

        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.join("cache"), 32 * 1024 * 1024);
        let mmap_store = open_local_store(&segy_path, LocalIoMode::Mmap).unwrap();
        let pread_store = open_local_store(&segy_path, LocalIoMode::ChunkedPread).unwrap();

        let src_mmap = SegyOutOfCoreSource::open(mmap_store, "reg.sgy".into(), cache.clone()).unwrap();
        let src_pread = SegyOutOfCoreSource::open(pread_store, "reg.sgy".into(), cache).unwrap();

        assert_eq!(src_mmap.geometry_status(), GeometryStatus::RegularProbed);
        let meta = src_mmap.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz), (8, 6, 32));
        assert!(meta.is_3d);

        for (axis, idx) in [
            (SliceAxis::Inline, 3),
            (SliceAxis::Crossline, 2),
            (SliceAxis::TimeSlice, 15),
            (SliceAxis::ArbitraryCut, 0),
        ] {
            let s1 = src_mmap.read_slice_sync(axis, idx, 35.0, 5.0, 0.1).unwrap();
            let s2 = src_pread.read_slice_sync(axis, idx, 35.0, 5.0, 0.1).unwrap();
            assert_eq!(s1.cols, s2.cols);
            assert_eq!(s1.rows, s2.rows);
            assert_eq!(s1.data, s2.data);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn irregular_segy_builds_persists_and_reloads_idx() {
        let dir = std::env::temp_dir().join(format!("vp_ooc_irreg_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let segy_path = dir.join("irreg.sgy");
        write_synthetic_segy(&segy_path, 6, 5, 16, Some((2, 3)));

        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.join("cache"), 32 * 1024 * 1024);
        let store1 = open_local_store(&segy_path, LocalIoMode::Mmap).unwrap();
        let src1 = SegyOutOfCoreSource::open(store1, "irreg.sgy".into(), cache.clone()).unwrap();
        assert_eq!(src1.geometry_status(), GeometryStatus::IndexedExact);
        assert_eq!((src1.metadata().nx, src1.metadata().ny), (6, 5));

        // Verify hole at (2, 3) is zeroed cleanly on inline 2
        let il2 = src1.read_slice_sync(SliceAxis::Inline, 2, 0.0, 0.0, 0.0).unwrap();
        let start = 3 * 16;
        assert!(il2.data[start..start + 16].iter().all(|&v| v == 0.0));

        // Reopen and verify .idx hit on disk cache
        let store2 = open_local_store(&segy_path, LocalIoMode::Mmap).unwrap();
        let src2 = SegyOutOfCoreSource::open(store2, "irreg.sgy".into(), cache.clone()).unwrap();
        assert_eq!(src2.geometry_status(), GeometryStatus::IndexedExact);
        assert!(cache.stats().disk_hits >= 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn remote_memory_segy_progressive_strided_preview_and_cancel() {
        use crate::cloud::ObjectStoreByteStore;
        use crate::storage::NetworkTelemetry;
        use object_store::memory::InMemory;
        use object_store::path::Path as ObjPath;
        use object_store::ObjectStoreExt;

        let dir = std::env::temp_dir().join(format!("vp_ooc_rem_prog_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let segy_path = dir.join("rem.sgy");
        write_synthetic_segy(&segy_path, 12, 10, 24, None);
        let raw_bytes = std::fs::read(&segy_path).unwrap();

        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let mem = Arc::new(InMemory::new());
        let obj_path = ObjPath::from("f3_mem.sgy");
        rt.block_on(mem.put(&obj_path, raw_bytes.into())).unwrap();

        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.join("cache"), 32 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let byte_store = Arc::new(
            rt.block_on(ObjectStoreByteStore::open(
                mem,
                obj_path,
                "s3://mem/f3_mem.sgy".to_string(),
                "S3",
                cache.clone(),
                telemetry,
                rt.handle().clone(),
            ))
            .unwrap(),
        );
        let src = SegyOutOfCoreSource::open(byte_store, "f3_mem.sgy".into(), cache).unwrap();
        assert!(src.is_remote());
        assert!(src.supports_progressive_preview());

        rt.block_on(async {
            let xl_full = src
                .read_slice(SliceAxis::Crossline, 3, 0.0, 0.0, 0.0, CancelToken::new())
                .await
                .unwrap();
            let xl_strided = src
                .read_slice_strided(SliceAxis::Crossline, 3, 0.0, 0.0, 0.0, 4, CancelToken::new())
                .await
                .unwrap();
            assert_eq!((xl_full.cols, xl_full.rows), (xl_strided.cols, xl_strided.rows));
            for ix in [0usize, 4, 8] {
                let s = ix * xl_full.rows;
                let e = s + xl_full.rows;
                assert_eq!(xl_full.data[s..e], xl_strided.data[s..e]);
            }

            let ts_full = src
                .read_slice(SliceAxis::TimeSlice, 10, 0.0, 0.0, 0.0, CancelToken::new())
                .await
                .unwrap();
            let ts_strided = src
                .read_slice_strided(SliceAxis::TimeSlice, 10, 0.0, 0.0, 0.0, 4, CancelToken::new())
                .await
                .unwrap();
            assert_eq!((ts_full.cols, ts_full.rows), (ts_strided.cols, ts_strided.rows));
            for ix in [0usize, 4, 8] {
                for iy in [0usize, 4, 8] {
                    assert_eq!(
                        ts_full.data[ix * ts_full.rows + iy],
                        ts_strided.data[ix * ts_strided.rows + iy]
                    );
                }
            }

            let cut_strided = src
                .read_slice_strided(SliceAxis::ArbitraryCut, 0, 35.0, 5.0, 0.1, 4, CancelToken::new())
                .await
                .unwrap();
            assert_eq!(cut_strided.rows, 24);
            assert!(cut_strided.cols >= 48);

            let cancel_tok = CancelToken::new();
            cancel_tok.cancel();
            let err = match src
                .read_slice_strided(SliceAxis::Crossline, 3, 0.0, 0.0, 0.0, 4, cancel_tok)
                .await
            {
                Err(e) => e,
                Ok(_) => panic!("expected cancelled error"),
            };
            assert!(err.to_lowercase().contains("cancelled"));
        });

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn multidim_5d_segy_filter_by_offset_and_custom_header_and_stack() {
        use crate::storage::HeaderValueKind;
        use std::io::Write;

        let dir = std::env::temp_dir().join(format!("vp_ooc_5d_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let segy_path = dir.join("prestack_5d.sgy");

        let nx = 4usize;
        let ny = 3usize;
        let nz = 10usize;
        let offsets = [100i32, 200, 300];
        let azimuths = [10i16, 20];

        {
            let mut f = std::fs::File::create(&segy_path).unwrap();
            let ebcdic = [0x40u8; 3200];
            f.write_all(&ebcdic).unwrap();
            let mut bh = BinaryHeader {
                samples_per_trace: nz as i16,
                sample_interval_us: 2000,
                data_sample_format: 5,
                ..Default::default()
            };
            bh.sync_to_raw();
            f.write_all(&bh.raw).unwrap();

            let mut seq = 1i32;
            for ix in 0..nx {
                for iy in 0..ny {
                    for &off in &offsets {
                        for &az in &azimuths {
                            let mut th = TraceHeader {
                                trace_seq_line: seq,
                                trace_seq_file: seq,
                                inline_no: 1000 + ix as i32,
                                crossline_no: 2000 + iy as i32,
                                offset: off,
                                cdp: (ix * ny + iy + 1) as i32,
                                sample_count: nz as i16,
                                sample_interval_us: 2000,
                                ..Default::default()
                            };
                            th.sync_to_raw();
                            // Write 5D azimuth attribute at 1-based byte offset 205 (0-based 204..206)
                            let az_be = az.to_be_bytes();
                            th.raw[204] = az_be[0];
                            th.raw[205] = az_be[1];
                            f.write_all(&th.raw).unwrap();
                            for iz in 0..nz {
                                let amp = (ix * 1000 + iy * 100 + iz) as f32
                                    + (off as f32) * 0.01
                                    + (az as f32);
                                f.write_all(&amp.to_be_bytes()).unwrap();
                            }
                            seq += 1;
                        }
                    }
                }
            }
        }

        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.join("cache"), 32 * 1024 * 1024);
        let store = open_local_store(&segy_path, LocalIoMode::Mmap).unwrap();
        let src = SegyOutOfCoreSource::open(store, "prestack_5d.sgy".into(), cache).unwrap();

        let info0 = src.segy_multidim_info().unwrap();
        assert!(info0.estimated_max_fold > 1);
        assert_eq!(info0.total_traces, 72);

        let custom_az = SegyHeaderField::Custom {
            name: "Azimuth".to_string(),
            byte_offset_1based: 205,
            kind: HeaderValueKind::I16,
        };

        // 1. Exact filter: Offset == 200 AND Azimuth (byte 205) == 20
        let f1 = SegyDimensionFilter {
            x_axis: SegyHeaderField::Inline,
            y_axis: SegyHeaderField::Crossline,
            rules: vec![
                SegyHeaderFilterRule {
                    enabled: true,
                    field: SegyHeaderField::Offset,
                    op: HeaderFilterOp::Equals(200),
                },
                SegyHeaderFilterRule {
                    enabled: true,
                    field: custom_az.clone(),
                    op: HeaderFilterOp::Equals(20),
                },
            ],
            duplicate_policy: DuplicatePolicy::First,
        };
        let meta1 = src.apply_segy_filter(f1).unwrap();
        assert_eq!((meta1.nx, meta1.ny, meta1.nz), (4, 3, 10));
        let info1 = src.segy_multidim_info().unwrap();
        assert!(info1.header_scanned);
        assert_eq!(info1.estimated_max_fold, 6);
        assert_eq!(info1.matched_traces, 12);

        let il1 = src.read_slice_sync(SliceAxis::Inline, 1, 0.0, 0.0, 0.0).unwrap();
        // ix=1, iy=2, iz=4, off=200, az=20 => 1000 + 200 + 4 + 2.0 + 20.0 = 1226.0
        assert!((il1.data[2 * nz + 4] - 1226.0).abs() < 1e-4);

        // 2. Range + MeanStack filter: Offset in [100, 300] AND Azimuth == 10 (mean over offsets 100, 200, 300 => mean off*0.01 = 2.0)
        let f2 = SegyDimensionFilter {
            x_axis: SegyHeaderField::Inline,
            y_axis: SegyHeaderField::Crossline,
            rules: vec![
                SegyHeaderFilterRule {
                    enabled: true,
                    field: SegyHeaderField::Offset,
                    op: HeaderFilterOp::Range { min: 100, max: 300 },
                },
                SegyHeaderFilterRule {
                    enabled: true,
                    field: custom_az,
                    op: HeaderFilterOp::Equals(10),
                },
            ],
            duplicate_policy: DuplicatePolicy::MeanStack,
        };
        let meta2 = src.apply_segy_filter(f2).unwrap();
        assert_eq!((meta2.nx, meta2.ny), (4, 3));
        assert_eq!(src.segy_multidim_info().unwrap().matched_traces, 36);

        let il_stack = src.read_slice_sync(SliceAxis::Inline, 1, 0.0, 0.0, 0.0).unwrap();
        // ix=1, iy=2, iz=4, mean(off)*0.01=2.0, az=10 => 1000 + 200 + 4 + 2.0 + 10.0 = 1216.0
        assert!((il_stack.data[2 * nz + 4] - 1216.0).abs() < 1e-4);

        let ts_stack = src.read_slice_sync(SliceAxis::TimeSlice, 4, 0.0, 0.0, 0.0).unwrap();
        assert!((ts_stack.data[ny + 2] - 1216.0).abs() < 1e-4);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[allow(clippy::too_many_arguments)]
    fn write_custom_segy_file(
        path: &std::path::Path,
        nx: usize,
        ny: usize,
        nz: usize,
        endian: Endian,
        fmt: i16,
        il_byte_1based: u16,
        xl_byte_1based: u16,
        ext_textual_headers: i16,
    ) {
        use crate::segy::ieee_to_ibm;
        use std::io::Write;

        let mut f = std::fs::File::create(path).unwrap();
        f.write_all(&[0x40u8; 3200]).unwrap();

        let mut bin = [0u8; 400];
        let write_i16 = |buf: &mut [u8], off: usize, v: i16| {
            let b = match endian {
                Endian::Big => v.to_be_bytes(),
                Endian::Little => v.to_le_bytes(),
            };
            buf[off..off + 2].copy_from_slice(&b);
        };
        write_i16(&mut bin, 16, 2000);
        write_i16(&mut bin, 20, nz as i16);
        write_i16(&mut bin, 24, fmt);
        write_i16(&mut bin, 54, 1);
        write_i16(&mut bin, 304, ext_textual_headers);
        f.write_all(&bin).unwrap();

        for _ in 0..ext_textual_headers.max(0) {
            f.write_all(&[0x40u8; 3200]).unwrap();
        }

        let write_i32 = |buf: &mut [u8], off: usize, v: i32| {
            let b = match endian {
                Endian::Big => v.to_be_bytes(),
                Endian::Little => v.to_le_bytes(),
            };
            buf[off..off + 4].copy_from_slice(&b);
        };

        let mut seq = 1i32;
        for ix in 0..nx {
            for iy in 0..ny {
                let mut th = [0u8; 240];
                write_i32(&mut th, 0, seq);
                write_i16(&mut th, 114, nz as i16);
                write_i16(&mut th, 116, 2000);
                write_i32(&mut th, (il_byte_1based - 1) as usize, 100 + ix as i32);
                write_i32(&mut th, (xl_byte_1based - 1) as usize, 200 + iy as i32);
                f.write_all(&th).unwrap();

                for iz in 0..nz {
                    let val = (ix * 100 + iy * 10 + iz) as f32;
                    match (fmt, endian) {
                        (5, Endian::Big) => f.write_all(&val.to_be_bytes()).unwrap(),
                        (5, Endian::Little) => f.write_all(&val.to_le_bytes()).unwrap(),
                        (1, Endian::Big) => f.write_all(&ieee_to_ibm(val).to_be_bytes()).unwrap(),
                        (1, Endian::Little) => f.write_all(&ieee_to_ibm(val).to_le_bytes()).unwrap(),
                        _ => panic!("unsupported test fmt"),
                    }
                }
                seq += 1;
            }
        }
    }

    #[test]
    fn decode_all_sample_formats_big_and_little_endian() {
        // Known IBM float vector: 0x42640000 == 100.0
        let ibm_be = 0x4264_0000u32.to_be_bytes();
        let ibm_le = 0x4264_0000u32.to_le_bytes();
        assert!((decode_sample_at_endian(&ibm_be, 1, Endian::Big) - 100.0).abs() < 1e-4);
        assert!((decode_sample_at_endian(&ibm_le, 1, Endian::Little) - 100.0).abs() < 1e-4);

        // i32 (2), i16 (3), f32 (5), f64 (6), i8 (8), i64 (9), u32 (10), u16 (11), u64 (12), u8 (16)
        assert_eq!(decode_sample_at_endian(&(-42i32).to_le_bytes(), 2, Endian::Little), -42.0);
        assert_eq!(decode_sample_at_endian(&(-123i16).to_le_bytes(), 3, Endian::Little), -123.0);
        assert!((decode_sample_at_endian(&3.25f32.to_le_bytes(), 5, Endian::Little) - 3.25).abs() < 1e-6);
        assert!((decode_sample_at_endian(&(-7.5f64).to_be_bytes(), 6, Endian::Big) + 7.5).abs() < 1e-6);
        assert!((decode_sample_at_endian(&(-7.5f64).to_le_bytes(), 6, Endian::Little) + 7.5).abs() < 1e-6);
        assert_eq!(decode_sample_at_endian(&[(-5i8) as u8], 8, Endian::Little), -5.0);
        assert_eq!(decode_sample_at_endian(&500i64.to_le_bytes(), 9, Endian::Little), 500.0);
        assert_eq!(decode_sample_at_endian(&70000u32.to_le_bytes(), 10, Endian::Little), 70000.0);
        assert_eq!(decode_sample_at_endian(&40000u16.to_le_bytes(), 11, Endian::Little), 40000.0);
        assert_eq!(decode_sample_at_endian(&900u64.to_be_bytes(), 12, Endian::Big), 900.0);
        assert_eq!(decode_sample_at_endian(&[200u8], 16, Endian::Big), 200.0);
    }

    #[test]
    fn little_endian_ieee_and_ibm_open_auto_and_match_big_endian() {
        let tmp = std::env::temp_dir().join(format!(
            "ssv_le_test_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::create_dir_all(&tmp);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, tmp.join("cache"), 32 * 1024 * 1024);

        for fmt in [5i16, 1i16] {
            let p_be = tmp.join(format!("be_fmt{fmt}.sgy"));
            let p_le = tmp.join(format!("le_fmt{fmt}.sgy"));
            write_custom_segy_file(&p_be, 6, 8, 12, Endian::Big, fmt, 189, 193, 0);
            write_custom_segy_file(&p_le, 6, 8, 12, Endian::Little, fmt, 189, 193, 0);

            let s_be = SegyOutOfCoreSource::open(
                open_local_store(&p_be, LocalIoMode::Auto).unwrap(),
                "be.sgy".into(),
                cache.clone(),
            )
            .unwrap();
            let s_le = SegyOutOfCoreSource::open(
                open_local_store(&p_le, LocalIoMode::Auto).unwrap(),
                "le.sgy".into(),
                cache.clone(),
            )
            .unwrap();

            assert_eq!(s_be.segy_read_settings().unwrap().1, Endian::Big);
            assert_eq!(s_le.segy_read_settings().unwrap().1, Endian::Little);
            assert_eq!(s_be.metadata().nx, 6);
            assert_eq!(s_le.metadata().nx, 6);
            assert_eq!(s_le.metadata().ny, 8);

            let sl_be = s_be.read_slice_sync(SliceAxis::Inline, 3, 0.0, 0.0, 0.0).unwrap();
            let sl_le = s_le.read_slice_sync(SliceAxis::Inline, 3, 0.0, 0.0, 0.0).unwrap();
            assert_eq!(sl_be.data.len(), sl_le.data.len());
            for (a, b) in sl_be.data.iter().zip(sl_le.data.iter()) {
                assert!((a - b).abs() < 1e-2, "fmt {fmt} mismatch: {a} vs {b}");
            }
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn nonstandard_bytes_9_21_auto_detect_and_reopen() {
        let tmp = std::env::temp_dir().join(format!(
            "ssv_bytes921_test_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::create_dir_all(&tmp);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, tmp.join("cache"), 32 * 1024 * 1024);

        let p = tmp.join("nonstd_9_21.sgy");
        write_custom_segy_file(&p, 8, 10, 12, Endian::Big, 5, 9, 21, 0);

        let src = SegyOutOfCoreSource::open(
            open_local_store(&p, LocalIoMode::Auto).unwrap(),
            "nonstd.sgy".into(),
            cache.clone(),
        )
        .unwrap();
        // Standard 189/193 are zero -> detected as 2D line, and auto-detect finds 9/21
        assert!(!src.metadata().is_3d);
        let cand = src.segy_detected_candidate().expect("expected auto-detected candidate");
        assert_eq!(cand.inline.byte_1based, 9);
        assert_eq!(cand.crossline.byte_1based, 21);

        let mut next = SegyReadSettings::default();
        next.mapping = cand.apply_to(next.mapping);
        let reopened = src.segy_reopen_with_settings(next).unwrap();
        let meta = reopened.metadata();
        assert!(meta.is_3d);
        assert_eq!((meta.nx, meta.ny, meta.nz), (8, 10, 12));
        assert_eq!(meta.geometry_status, GeometryStatus::RegularProbed);

        let sl = reopened.read_slice_sync(SliceAxis::Inline, 2, 0.0, 0.0, 0.0).unwrap();
        // ix=2, iy=5, iz=7 => 200 + 50 + 7 = 257.0
        assert!((sl.data[5 * 12 + 7] - 257.0).abs() < 1e-4);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn extended_textual_headers_offset_handled() {
        let tmp = std::env::temp_dir().join(format!(
            "ssv_exthdr_test_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::create_dir_all(&tmp);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, tmp.join("cache"), 32 * 1024 * 1024);

        let p = tmp.join("ext2.sgy");
        write_custom_segy_file(&p, 5, 6, 10, Endian::Big, 5, 189, 193, 2);

        let src = SegyOutOfCoreSource::open(
            open_local_store(&p, LocalIoMode::Auto).unwrap(),
            "ext2.sgy".into(),
            cache.clone(),
        )
        .unwrap();
        let meta = src.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz, meta.n_traces), (5, 6, 10, 30));
        let sl = src.read_slice_sync(SliceAxis::Inline, 4, 0.0, 0.0, 0.0).unwrap();
        // ix=4, iy=3, iz=2 => 400 + 30 + 2 = 432.0
        assert!((sl.data[3 * 10 + 2] - 432.0).abs() < 1e-4);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
