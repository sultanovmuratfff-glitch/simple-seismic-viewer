use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use async_trait::async_trait;

use crate::cache::CacheManager;
use crate::segy::{ebcdic_to_ascii, ibm_to_ieee, BinaryHeader, Slice2D, SliceAxis, TraceHeader};
use crate::storage::{
    next_volume_id, ByteStore, CancelToken, GeometryStatus, VolumeMetadata, VolumeSource,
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
    IrregularFallback2D {
        n_traces: usize,
    },
}

impl GridLayout {
    pub fn dims(&self) -> (usize, usize, bool) {
        match self {
            GridLayout::RegularInlineMajor { nx, ny, .. }
            | GridLayout::RegularXlineMajor { nx, ny, .. }
            | GridLayout::IndexedExact { nx, ny, .. } => (*nx, *ny, *nx > 1 && *ny > 1),
            GridLayout::Line2D { n_traces } | GridLayout::IrregularFallback2D { n_traces } => {
                (1, (*n_traces).max(1), false)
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
            GridLayout::IndexedExact { inline_values, .. } => inline_values.clone(),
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
            GridLayout::IndexedExact { xline_values, .. } => xline_values.clone(),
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
            GridLayout::IndexedExact { .. } => GeometryStatus::IndexedExact,
            GridLayout::IrregularFallback2D { .. } => GeometryStatus::IrregularUnindexed,
        }
    }
}

pub fn bytes_per_sample_for_format(fmt: i16) -> Result<usize, String> {
    match fmt {
        1 | 2 | 5 => Ok(4),
        3 => Ok(2),
        8 => Ok(1),
        _ => Err(format!("Unsupported SEG-Y sample format code: {fmt}")),
    }
}

#[inline]
pub fn decode_sample_at(bytes: &[u8], fmt: i16) -> f32 {
    match fmt {
        1 => {
            let u = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            ibm_to_ieee(u)
        }
        2 => i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32,
        3 => i16::from_be_bytes([bytes[0], bytes[1]]) as f32,
        5 => f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        8 => (bytes[0] as i8) as f32,
        _ => 0.0,
    }
}

pub fn decode_samples_into(raw: &[u8], fmt: i16, out: &mut Vec<f32>) {
    match fmt {
        1 => {
            for c in raw.as_chunks::<4>().0 {
                let u = u32::from_be_bytes(*c);
                out.push(ibm_to_ieee(u));
            }
        }
        2 => {
            for c in raw.as_chunks::<4>().0 {
                out.push(i32::from_be_bytes(*c) as f32);
            }
        }
        3 => {
            for c in raw.as_chunks::<2>().0 {
                out.push(i16::from_be_bytes(*c) as f32);
            }
        }
        5 => {
            for c in raw.as_chunks::<4>().0 {
                out.push(f32::from_be_bytes(*c));
            }
        }
        8 => {
            for &b in raw {
                out.push((b as i8) as f32);
            }
        }
        _ => {}
    }
}

fn read_trace_header_at(store: &dyn ByteStore, trace_bytes: usize, ti: usize) -> Result<TraceHeader, String> {
    let off = SEGY_FILE_HEADER_BYTES + (ti as u64) * (trace_bytes as u64);
    let bytes = store.read_range_sync(off, TRACE_HEADER_BYTES)?;
    let arr: [u8; 240] = bytes
        .try_into()
        .map_err(|_| "Short trace header read".to_string())?;
    Ok(TraceHeader::from_bytes(arr))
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
    trace_bytes: usize,
    nx: usize,
    ny: usize,
    il0: i32,
    il_step: i32,
    xl0: i32,
    xl_step: i32,
    inline_major: bool,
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
        let off = SEGY_FILE_HEADER_BYTES + (ti as u64) * (trace_bytes as u64);
        ranges.push((off, TRACE_HEADER_BYTES));
    }
    let bufs = store.read_ranges_sync(&ranges)?;
    for ((ix, iy), buf) in coords.into_iter().zip(bufs) {
        let arr: [u8; 240] = buf
            .try_into()
            .map_err(|_| "Short probe header read".to_string())?;
        let th = TraceHeader::from_bytes(arr);
        let exp_il = il0.wrapping_add((ix as i32).wrapping_mul(il_step));
        let exp_xl = xl0.wrapping_add((iy as i32).wrapping_mul(xl_step));
        if th.inline_no != exp_il || th.crossline_no != exp_xl {
            return Ok(false);
        }
    }
    Ok(true)
}

fn probe_geometry(
    store: &dyn ByteStore,
    trace_bytes: usize,
    n_traces: usize,
    cache_key: &str,
    cache: &CacheManager,
) -> Result<GridLayout, String> {
    if n_traces <= 1 {
        return Ok(GridLayout::Line2D { n_traces });
    }

    let h0 = read_trace_header_at(store, trace_bytes, 0)?;
    let h1 = read_trace_header_at(store, trace_bytes, 1)?;
    let il0 = h0.inline_no;
    let xl0 = h0.crossline_no;

    // 1. Try Inline-major regular grid via binary search for first inline change
    if h1.inline_no == il0 && h1.crossline_no != xl0 {
        let mut lo = 1usize;
        let mut hi = n_traces;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let hm = read_trace_header_at(store, trace_bytes, mid)?;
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
                let h_next_il = read_trace_header_at(store, trace_bytes, ny_cand)?;
                let il_step = h_next_il.inline_no.wrapping_sub(il0);
                let xl_step = h1.crossline_no.wrapping_sub(xl0);
                if verify_regular_probes(
                    store,
                    trace_bytes,
                    nx_cand,
                    ny_cand,
                    il0,
                    il_step,
                    xl0,
                    xl_step,
                    true,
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
            let hm = read_trace_header_at(store, trace_bytes, mid)?;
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
                let h_next_xl = read_trace_header_at(store, trace_bytes, nx_cand)?;
                let il_step = h1.inline_no.wrapping_sub(il0);
                let xl_step = h_next_xl.crossline_no.wrapping_sub(xl0);
                if verify_regular_probes(
                    store,
                    trace_bytes,
                    nx_cand,
                    ny_cand,
                    il0,
                    il_step,
                    xl0,
                    xl_step,
                    false,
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
    let mut probe_ranges = Vec::with_capacity(24);
    let step = (n_traces / 24).max(1);
    let mut ti = 0usize;
    while ti < n_traces && probe_ranges.len() < 24 {
        probe_ranges.push((
            SEGY_FILE_HEADER_BYTES + (ti as u64) * (trace_bytes as u64),
            TRACE_HEADER_BYTES,
        ));
        ti += step;
    }
    let last_off = SEGY_FILE_HEADER_BYTES + ((n_traces - 1) as u64) * (trace_bytes as u64);
    probe_ranges.push((last_off, TRACE_HEADER_BYTES));
    let probe_bufs = store.read_ranges_sync(&probe_ranges)?;
    let mut same_il = true;
    for buf in probe_bufs {
        let arr: [u8; 240] = buf
            .try_into()
            .map_err(|_| "Short 2D probe header read".to_string())?;
        let th = TraceHeader::from_bytes(arr);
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
            trace_bytes,
            n_traces,
            cache_key,
            cache,
            progress,
            cancel,
        )?;
        return Ok(layout);
    }

    // 6. Large irregular survey -> instant 2D fallback until user/background builds .idx
    Ok(GridLayout::IrregularFallback2D { n_traces })
}

fn scan_headers_build_index(
    store: &dyn ByteStore,
    trace_bytes: usize,
    n_traces: usize,
    cache_key: &str,
    cache: &CacheManager,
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
            let off = SEGY_FILE_HEADER_BYTES + ((ti + k) as u64) * (trace_bytes as u64);
            ranges.push((off, TRACE_HEADER_BYTES));
        }
        let bufs = store.read_ranges_sync(&ranges)?;
        for buf in bufs {
            let arr: [u8; 240] = buf
                .try_into()
                .map_err(|_| "Short trace header during indexing".to_string())?;
            let th = TraceHeader::from_bytes(arr);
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
                grid[ix * ny + iy] = idx as u32;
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

fn sample_amplitude_stats(
    store: &dyn ByteStore,
    trace_bytes: usize,
    n_traces: usize,
    nz: usize,
    fmt: i16,
    bps: usize,
) -> Result<(f32, f32, f32, Vec<f32>), String> {
    if n_traces == 0 || nz == 0 {
        return Ok((-1.0, 1.0, 0.0, Vec::new()));
    }
    let sample_trace_count = n_traces.min(256);
    let data_bytes = nz * bps;
    let mut ranges = Vec::with_capacity(sample_trace_count);
    for s in 0..sample_trace_count {
        let ti = if sample_trace_count <= 1 {
            0
        } else {
            (s * (n_traces - 1)) / (sample_trace_count - 1)
        };
        let off =
            SEGY_FILE_HEADER_BYTES + (ti as u64) * (trace_bytes as u64) + TRACE_HEADER_BYTES as u64;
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
        decode_samples_into(&raw, fmt, &mut trace_buf);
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
    layout: RwLock<GridLayout>,
    geom_gen: AtomicU64,
}

impl SegyOutOfCoreSource {
    pub fn open(
        store: Arc<dyn ByteStore>,
        name: String,
        cache: Arc<CacheManager>,
    ) -> Result<Self, String> {
        let file_len = store.len();
        if file_len < SEGY_FILE_HEADER_BYTES {
            return Err("File is smaller than 3600-byte SEG-Y header.".to_string());
        }
        let hdr_bytes = store.read_range_sync(0, SEGY_FILE_HEADER_BYTES as usize)?;
        let ebcdic_text = ebcdic_to_ascii(&hdr_bytes[0..3200]);
        let bin_raw: [u8; 400] = hdr_bytes[3200..3600]
            .try_into()
            .map_err(|_| "Short binary header read".to_string())?;
        let bin_header = BinaryHeader::from_bytes(bin_raw);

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
        let n_traces = ((file_len - SEGY_FILE_HEADER_BYTES) as usize) / trace_bytes;
        if n_traces == 0 {
            return Err("No traces found in SEG-Y file.".to_string());
        }

        let h0 = read_trace_header_at(store.as_ref(), trace_bytes, 0)?;
        let t0_ms = h0.delay_recording_ms as f32;
        let cache_key = format!("segy:{}:{}:{}", store.uri(), file_len, store.mtime_secs());

        let layout = probe_geometry(store.as_ref(), trace_bytes, n_traces, &cache_key, &cache)?;
        let (min_amp, max_amp, rms_amp, sampled_values) =
            sample_amplitude_stats(store.as_ref(), trace_bytes, n_traces, nz, fmt, bps)?;

        Ok(Self {
            id: next_volume_id(),
            name,
            store,
            cache,
            cache_key,
            ebcdic_text,
            bin_header,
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
            layout: RwLock::new(layout),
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
        headers_out.push(TraceHeader::from_bytes(arr));
        decode_samples_into(&raw[TRACE_HEADER_BYTES..self.trace_bytes], self.fmt, samples_out);
        Ok(())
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
                let start_off = SEGY_FILE_HEADER_BYTES + (first_ti as u64) * (self.trace_bytes as u64);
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
                let off = SEGY_FILE_HEADER_BYTES + (ti as u64) * (self.trace_bytes as u64);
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
                let mut indices = Vec::with_capacity(cols);
                for iy in 0..cols {
                    col_labels.push(xl_vals.get(iy).copied().unwrap_or(iy as i32 + 1));
                    indices.push(layout.trace_idx(ix, iy));
                }
                let (data, headers) = self.extract_vertical_traces(&indices, cancel)?;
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
                let mut indices = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(il_vals.get(ix).copied().unwrap_or(ix as i32 + 1));
                    indices.push(layout.trace_idx(ix, iy));
                }
                let (data, headers) = self.extract_vertical_traces(&indices, cancel)?;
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
                        let off = SEGY_FILE_HEADER_BYTES + (ti as u64) * (self.trace_bytes as u64);
                        header_queries.push((ix, (off, TRACE_HEADER_BYTES)));
                    }
                }
                if !header_queries.is_empty() {
                    let h_ranges: Vec<(u64, usize)> =
                        header_queries.iter().map(|(_, r)| *r).collect();
                    let h_bufs = self.store.read_ranges_sync(&h_ranges)?;
                    for ((ix, _), buf) in header_queries.into_iter().zip(h_bufs) {
                        if let Ok(arr) = <[u8; 240]>::try_from(buf) {
                            headers[ix] = TraceHeader::from_bytes(arr);
                        }
                    }
                }

                let mut sample_cells = Vec::with_capacity(cols * rows);
                for ix in 0..cols {
                    for iy in 0..rows {
                        if let Some(ti) = layout.trace_idx(ix, iy) {
                            let off = SEGY_FILE_HEADER_BYTES
                                + (ti as u64) * (self.trace_bytes as u64)
                                + TRACE_HEADER_BYTES as u64
                                + (iz as u64) * (self.bps as u64);
                            sample_cells.push((ix * rows + iy, off));
                        }
                    }
                }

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
                        data[dst] = decode_sample_at(buf, self.fmt);
                    }
                    pos = end;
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
                let mut trace_indices = Vec::with_capacity(coord_vec.len());
                for &(ix, iy) in &coord_vec {
                    trace_indices.push(layout.trace_idx(ix, iy));
                }
                let (fetched_data, fetched_headers) =
                    self.extract_vertical_traces(&trace_indices, cancel)?;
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
        self.extract_slice_impl(axis, index, cut_az_deg, cut_dip_deg, cut_offset, &cancel)
    }

    fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String> {
        if trace_idx >= self.n_traces {
            return Err(format!("Trace index {trace_idx} out of range ({})", self.n_traces));
        }
        let off = SEGY_FILE_HEADER_BYTES + (trace_idx as u64) * (self.trace_bytes as u64);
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
            let off = SEGY_FILE_HEADER_BYTES + (ti as u64) * (self.trace_bytes as u64);
            ranges.push((off, TRACE_HEADER_BYTES));
        }
        let bufs = self.store.read_ranges_sync(&ranges)?;
        let mut out = Vec::with_capacity(bufs.len());
        for buf in bufs {
            let arr: [u8; 240] = buf
                .try_into()
                .map_err(|_| "Short trace header page read".to_string())?;
            out.push(TraceHeader::from_bytes(arr));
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
            self.trace_bytes,
            self.n_traces,
            &self.cache_key,
            &self.cache,
            progress_permille,
            cancel,
        )?;
        *self.layout.write().unwrap() = new_layout;
        self.geom_gen.fetch_add(1, Ordering::Release);
        Ok(self.metadata())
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
}
