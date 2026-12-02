use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use eframe::egui;
use memmap2::Mmap;

use crate::cache::CacheManager;
use crate::segy::{BinaryHeader, Slice2D, SliceAxis, TraceHeader};

static NEXT_VOLUME_ID: AtomicU64 = AtomicU64::new(1);

pub fn next_volume_id() -> u64 {
    NEXT_VOLUME_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LocalIoMode {
    Auto,
    Mmap,
    ChunkedPread,
}

impl LocalIoMode {
    pub const ALL: [LocalIoMode; 3] = [
        LocalIoMode::Auto,
        LocalIoMode::Mmap,
        LocalIoMode::ChunkedPread,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LocalIoMode::Auto => "Auto (mmap)",
            LocalIoMode::Mmap => "mmap",
            LocalIoMode::ChunkedPread => "Chunked pread (Lustre/NFS)",
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GeometryStatus {
    RegularProbed,
    IndexedExact,
    IrregularUnindexed,
    #[allow(dead_code)]
    Indexing(f32),
}

impl GeometryStatus {
    pub fn label(self) -> String {
        match self {
            GeometryStatus::RegularProbed => "Regular O(1)".to_string(),
            GeometryStatus::IndexedExact => "Indexed (.idx)".to_string(),
            GeometryStatus::IrregularUnindexed => "Irregular (2D fallback)".to_string(),
            GeometryStatus::Indexing(p) => format!("Indexing {:.0}%", (p * 100.0).clamp(0.0, 100.0)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct VolumeMetadata {
    pub name: String,
    pub uri: String,
    pub ebcdic_text: String,
    pub bin_header: BinaryHeader,
    pub n_traces: usize,
    pub nz: usize,
    pub nx: usize,
    pub ny: usize,
    pub inline_values: Vec<i32>,
    pub xline_values: Vec<i32>,
    pub dt_ms: f32,
    pub t0_ms: f32,
    pub is_3d: bool,
    pub min_amp: f32,
    pub max_amp: f32,
    pub rms_amp: f32,
    pub sampled_values: Vec<f32>,
    pub geometry_status: GeometryStatus,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SliceRequestKey {
    pub vol_id: u64,
    pub geom_gen: u64,
    pub axis: SliceAxis,
    pub index: usize,
    pub cut_az_bits: u32,
    pub cut_dip_bits: u32,
    pub cut_off_bits: u32,
    pub stride: usize,
}

impl SliceRequestKey {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        vol_id: u64,
        geom_gen: u64,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        stride: usize,
    ) -> Self {
        let (az, dip, off) = if axis == SliceAxis::ArbitraryCut {
            (cut_az_deg.to_bits(), cut_dip_deg.to_bits(), cut_offset.to_bits())
        } else {
            (0, 0, 0)
        };
        Self {
            vol_id,
            geom_gen,
            axis,
            index,
            cut_az_bits: az,
            cut_dip_bits: dip,
            cut_off_bits: off,
            stride: stride.max(1),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SliceSlotId {
    pub win_id: usize,
    pub vol_id: u64,
    pub plane_tag: u8,
}

#[async_trait]
pub trait ByteStore: Send + Sync {
    fn uri(&self) -> &str;
    fn len(&self) -> u64;
    #[allow(dead_code)]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[allow(dead_code)]
    fn is_remote(&self) -> bool;
    fn backend_label(&self) -> &'static str;
    fn mtime_secs(&self) -> u64 {
        0
    }
    fn read_range_sync(&self, offset: u64, len: usize) -> Result<Vec<u8>, String>;

    fn read_ranges_sync(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        read_ranges_coalesced(ranges, 64 * 1024, 4 * 1024 * 1024, |off, len| {
            self.read_range_sync(off, len)
        })
    }

    #[allow(dead_code)]
    async fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, String>;
    #[allow(dead_code)]
    async fn read_ranges(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String>;
}

/// Coalesces sorted nearby byte ranges into larger contiguous reads, preserving input order.
pub fn read_ranges_coalesced<F>(
    ranges: &[(u64, usize)],
    max_gap: u64,
    max_span: usize,
    mut fetch: F,
) -> Result<Vec<Vec<u8>>, String>
where
    F: FnMut(u64, usize) -> Result<Vec<u8>, String>,
{
    if ranges.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = vec![Vec::new(); ranges.len()];
    let mut indexed: Vec<(usize, u64, usize)> = ranges
        .iter()
        .enumerate()
        .filter(|&(_, &(_, len))| len > 0)
        .map(|(i, &(off, len))| (i, off, len))
        .collect();
    if indexed.is_empty() {
        return Ok(out);
    }
    indexed.sort_unstable_by_key(|&(i, off, len)| (off, len, i));

    let mut group_start = 0usize;
    while group_start < indexed.len() {
        let base_off = indexed[group_start].1;
        let mut group_end_off = base_off.saturating_add(indexed[group_start].2 as u64);
        let mut group_end_idx = group_start + 1;

        while group_end_idx < indexed.len() {
            let (_, next_off, next_len) = indexed[group_end_idx];
            let next_end_off = next_off.saturating_add(next_len as u64);
            let merged_end = group_end_off.max(next_end_off);
            let span = merged_end.saturating_sub(base_off);
            if next_off <= group_end_off.saturating_add(max_gap) && span <= max_span as u64 {
                group_end_off = merged_end;
                group_end_idx += 1;
            } else {
                break;
            }
        }

        let span = (group_end_off - base_off) as usize;
        let buf = fetch(base_off, span)?;
        for &(orig_i, off, len) in &indexed[group_start..group_end_idx] {
            let rel = (off - base_off) as usize;
            let end = rel.saturating_add(len);
            if end > buf.len() {
                return Err(format!(
                    "Short coalesced read at offset {off} len {len} (buffer len {})",
                    buf.len()
                ));
            }
            out[orig_i] = buf[rel..end].to_vec();
        }
        group_start = group_end_idx;
    }

    Ok(out)
}

pub struct LocalMmapStore {
    uri: String,
    len: u64,
    mtime_secs: u64,
    mmap: Option<Mmap>,
}

impl LocalMmapStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Failed to open {}: {e}", path.display()))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("Failed to stat {}: {e}", path.display()))?;
        let len = meta.len();
        let mtime_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mmap = if len > 0 {
            // SAFETY: File is opened read-only and bounds-checked on every slice read.
            let m = unsafe { Mmap::map(&file) }
                .map_err(|e| format!("mmap failed for {}: {e}", path.display()))?;
            Some(m)
        } else {
            None
        };
        Ok(Self {
            uri: path.to_string_lossy().to_string(),
            len,
            mtime_secs,
            mmap,
        })
    }
}

#[async_trait]
impl ByteStore for LocalMmapStore {
    fn uri(&self) -> &str {
        &self.uri
    }

    fn len(&self) -> u64 {
        self.len
    }

    fn is_remote(&self) -> bool {
        false
    }

    fn backend_label(&self) -> &'static str {
        "Local mmap"
    }

    fn mtime_secs(&self) -> u64 {
        self.mtime_secs
    }

    fn read_range_sync(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let end = offset
            .checked_add(len as u64)
            .ok_or_else(|| "Offset overflow".to_string())?;
        if end > self.len {
            return Err(format!(
                "Read out of bounds: offset={offset} len={len} file_len={}",
                self.len
            ));
        }
        let Some(ref m) = self.mmap else {
            return Err("Empty mmap".to_string());
        };
        Ok(m[offset as usize..end as usize].to_vec())
    }

    fn read_ranges_sync(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        let mut out = Vec::with_capacity(ranges.len());
        for &(off, len) in ranges {
            out.push(self.read_range_sync(off, len)?);
        }
        Ok(out)
    }

    async fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        self.read_range_sync(offset, len)
    }

    async fn read_ranges(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        self.read_ranges_sync(ranges)
    }
}

pub struct LocalPreadStore {
    uri: String,
    len: u64,
    mtime_secs: u64,
    file: Arc<File>,
    max_gap: u64,
    max_span: usize,
}

impl LocalPreadStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Failed to open {}: {e}", path.display()))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("Failed to stat {}: {e}", path.display()))?;
        let len = meta.len();
        let mtime_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Ok(Self {
            uri: path.to_string_lossy().to_string(),
            len,
            mtime_secs,
            file: Arc::new(file),
            max_gap: 64 * 1024,
            max_span: 4 * 1024 * 1024,
        })
    }

    fn pread_exact(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let end = offset
            .checked_add(len as u64)
            .ok_or_else(|| "Offset overflow".to_string())?;
        if end > self.len {
            return Err(format!(
                "Read out of bounds: offset={offset} len={len} file_len={}",
                self.len
            ));
        }
        let mut buf = vec![0u8; len];
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            self.file
                .read_exact_at(&mut buf, offset)
                .map_err(|e| format!("pread failed at {offset}: {e}"))?;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            let mut read_total = 0usize;
            while read_total < len {
                let n = self
                    .file
                    .seek_read(&mut buf[read_total..], offset + read_total as u64)
                    .map_err(|e| format!("seek_read failed at {offset}: {e}"))?;
                if n == 0 {
                    return Err(format!("Unexpected EOF at {}", offset + read_total as u64));
                }
                read_total += n;
            }
        }
        Ok(buf)
    }
}

#[async_trait]
impl ByteStore for LocalPreadStore {
    fn uri(&self) -> &str {
        &self.uri
    }

    fn len(&self) -> u64 {
        self.len
    }

    fn is_remote(&self) -> bool {
        false
    }

    fn backend_label(&self) -> &'static str {
        "Local pread"
    }

    fn mtime_secs(&self) -> u64 {
        self.mtime_secs
    }

    fn read_range_sync(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        self.pread_exact(offset, len)
    }

    fn read_ranges_sync(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        read_ranges_coalesced(ranges, self.max_gap, self.max_span, |off, len| {
            self.pread_exact(off, len)
        })
    }

    async fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        let file = self.file.clone();
        let file_len = self.len;
        let max_gap = self.max_gap;
        let max_span = self.max_span;
        let uri = self.uri.clone();
        let mtime_secs = self.mtime_secs;
        tokio::task::spawn_blocking(move || {
            let store = LocalPreadStore {
                uri,
                len: file_len,
                mtime_secs,
                file,
                max_gap,
                max_span,
            };
            store.pread_exact(offset, len)
        })
        .await
        .map_err(|e| format!("pread task failed: {e}"))?
    }

    async fn read_ranges(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        let ranges_owned = ranges.to_vec();
        let file = self.file.clone();
        let file_len = self.len;
        let max_gap = self.max_gap;
        let max_span = self.max_span;
        let uri = self.uri.clone();
        let mtime_secs = self.mtime_secs;
        tokio::task::spawn_blocking(move || {
            let store = LocalPreadStore {
                uri,
                len: file_len,
                mtime_secs,
                file,
                max_gap,
                max_span,
            };
            store.read_ranges_sync(&ranges_owned)
        })
        .await
        .map_err(|e| format!("pread ranges task failed: {e}"))?
    }
}

pub fn open_local_store(path: &Path, mode: LocalIoMode) -> Result<Arc<dyn ByteStore>, String> {
    match mode {
        LocalIoMode::Mmap => Ok(Arc::new(LocalMmapStore::open(path)?)),
        LocalIoMode::ChunkedPread => Ok(Arc::new(LocalPreadStore::open(path)?)),
        LocalIoMode::Auto => match LocalMmapStore::open(path) {
            Ok(s) => Ok(Arc::new(s)),
            Err(_) => Ok(Arc::new(LocalPreadStore::open(path)?)),
        },
    }
}

#[async_trait]
pub trait VolumeSource: Send + Sync {
    fn id(&self) -> u64;
    #[allow(dead_code)]
    fn uri(&self) -> &str;
    fn backend_label(&self) -> &'static str;
    fn metadata(&self) -> VolumeMetadata;
    fn geometry_status(&self) -> GeometryStatus;
    fn geometry_gen(&self) -> u64 {
        0
    }

    fn read_slice_sync(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
    ) -> Result<Slice2D, String>;

    async fn read_slice(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
        cancel: CancelToken,
    ) -> Result<Slice2D, String>;

    fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String>;
    fn read_trace_headers_page(&self, start: usize, count: usize) -> Result<Vec<TraceHeader>, String>;

    fn supports_full_index(&self) -> bool {
        false
    }

    fn build_full_index(
        &self,
        _progress_permille: Arc<AtomicU32>,
        _cancel: CancelToken,
    ) -> Result<VolumeMetadata, String> {
        Err("Indexing not supported for this volume".to_string())
    }
}

pub struct IndexJobHandle {
    pub progress_permille: Arc<AtomicU32>,
    pub cancel: CancelToken,
    pub result: Arc<Mutex<Option<Result<VolumeMetadata, String>>>>,
}

pub struct SliceScheduler {
    rt: tokio::runtime::Runtime,
    in_flight: Arc<Mutex<HashMap<SliceSlotId, (SliceRequestKey, CancelToken)>>>,
    active_count: Arc<AtomicUsize>,
    errors: Arc<Mutex<Vec<String>>>,
}

impl SliceScheduler {
    pub fn new() -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .thread_name("viscopuppy-io")
            .enable_all()
            .build()
            .expect("Failed to create tokio runtime");
        Self {
            rt,
            in_flight: Arc::new(Mutex::new(HashMap::new())),
            active_count: Arc::new(AtomicUsize::new(0)),
            errors: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn request_slice(
        &self,
        slot: SliceSlotId,
        key: SliceRequestKey,
        source: Arc<dyn VolumeSource>,
        cache: Arc<CacheManager>,
        repaint_ctx: Option<egui::Context>,
    ) {
        if cache.get_slice(&key).is_some() {
            return;
        }
        let token = {
            let mut guard = self.in_flight.lock().unwrap();
            if let Some((cur_key, cur_tok)) = guard.get(&slot) {
                if *cur_key == key && !cur_tok.is_cancelled() {
                    return;
                }
                cur_tok.cancel();
            }
            let tok = CancelToken::new();
            guard.insert(slot, (key, tok.clone()));
            tok
        };

        self.active_count.fetch_add(1, Ordering::Relaxed);
        let in_flight = self.in_flight.clone();
        let active_count = self.active_count.clone();
        let errors = self.errors.clone();

        self.rt.spawn(async move {
            let cut_az = f32::from_bits(key.cut_az_bits);
            let cut_dip = f32::from_bits(key.cut_dip_bits);
            let cut_off = f32::from_bits(key.cut_off_bits);
            let res = source
                .read_slice(key.axis, key.index, cut_az, cut_dip, cut_off, token.clone())
                .await;

            match res {
                Ok(slice) if !token.is_cancelled() => {
                    cache.put_slice(key, Arc::new(slice));
                }
                Ok(_) => {}
                Err(e) if !token.is_cancelled() => {
                    let mut eg = errors.lock().unwrap();
                    if eg.len() >= 32 {
                        eg.remove(0);
                    }
                    eg.push(e);
                }
                Err(_) => {}
            }

            {
                let mut guard = in_flight.lock().unwrap();
                if let Some((cur_key, _)) = guard.get(&slot) {
                    if *cur_key == key {
                        guard.remove(&slot);
                    }
                }
            }
            active_count.fetch_sub(1, Ordering::Relaxed);
            if let Some(ctx) = repaint_ctx {
                ctx.request_repaint();
            }
        });
    }

    #[allow(dead_code)]
    pub fn is_slot_loading(&self, slot: SliceSlotId) -> bool {
        self.in_flight.lock().unwrap().contains_key(&slot)
    }

    pub fn active_requests(&self) -> usize {
        self.active_count.load(Ordering::Relaxed)
    }

    pub fn drain_errors(&self) -> Vec<String> {
        let mut guard = self.errors.lock().unwrap();
        std::mem::take(&mut *guard)
    }

    pub fn cancel_all(&self) {
        let mut guard = self.in_flight.lock().unwrap();
        for (_, (_, tok)) in guard.drain() {
            tok.cancel();
        }
    }

    pub fn spawn_index_job(
        &self,
        source: Arc<dyn VolumeSource>,
        repaint_ctx: Option<egui::Context>,
    ) -> IndexJobHandle {
        let progress_permille = Arc::new(AtomicU32::new(0));
        let cancel = CancelToken::new();
        let result = Arc::new(Mutex::new(None));

        let p_clone = progress_permille.clone();
        let c_clone = cancel.clone();
        let r_clone = result.clone();

        self.rt.spawn_blocking(move || {
            let res = source.build_full_index(p_clone, c_clone);
            *r_clone.lock().unwrap() = Some(res);
            if let Some(ctx) = repaint_ctx {
                ctx.request_repaint();
            }
        });

        IndexJobHandle {
            progress_permille,
            cancel,
            result,
        }
    }
}

impl Default for SliceScheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn coalesced_ranges_merge_nearby_and_preserve_order() {
        let data: Vec<u8> = (0..=255).collect();
        let ranges = vec![(20, 5), (0, 4), (10, 4), (200, 10)];
        let mut call_count = 0usize;
        let out = read_ranges_coalesced(&ranges, 8, 64, |off, len| {
            call_count += 1;
            Ok(data[off as usize..off as usize + len].to_vec())
        })
        .unwrap();

        assert_eq!(call_count, 2);
        assert_eq!(out[0], &data[20..25]);
        assert_eq!(out[1], &data[0..4]);
        assert_eq!(out[2], &data[10..14]);
        assert_eq!(out[3], &data[200..210]);
    }

    #[test]
    fn mmap_and_pread_stores_match_identically() {
        let dir = std::env::temp_dir().join(format!("vp_store_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("sample.bin");
        let payload: Vec<u8> = (0..16_384).map(|i| ((i * 31) % 251) as u8).collect();
        {
            let mut f = File::create(&path).unwrap();
            f.write_all(&payload).unwrap();
        }

        let mmap_store = LocalMmapStore::open(&path).unwrap();
        let pread_store = LocalPreadStore::open(&path).unwrap();
        assert_eq!(mmap_store.len(), payload.len() as u64);
        assert_eq!(pread_store.len(), payload.len() as u64);

        let queries = vec![(128, 64), (4096, 512), (4600, 128), (15000, 1000)];
        let a = mmap_store.read_ranges_sync(&queries).unwrap();
        let b = pread_store.read_ranges_sync(&queries).unwrap();
        assert_eq!(a, b);
        assert_eq!(a[0], &payload[128..192]);
        assert_eq!(a[3], &payload[15000..16000]);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scheduler_fetches_slice_into_cache() {
        let dir = std::env::temp_dir().join(format!("vp_sched_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 16 * 1024 * 1024);
        let scheduler = SliceScheduler::new();
        let vol = crate::segy::SeismicVolume::generate_demo_cube();
        let key = SliceRequestKey::new(
            vol.source.id(),
            vol.source.geometry_gen(),
            SliceAxis::Inline,
            10,
            0.0,
            0.0,
            0.0,
            1,
        );
        let slot = SliceSlotId {
            win_id: 1,
            vol_id: vol.source.id(),
            plane_tag: 0,
        };
        assert!(cache.get_slice(&key).is_none());
        scheduler.request_slice(slot, key, vol.source.clone(), cache.clone(), None);

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let mut hit = None;
        while std::time::Instant::now() < deadline {
            if let Some(s) = cache.get_slice(&key) {
                hit = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let slice = hit.expect("scheduler should populate cache asynchronously");
        assert_eq!(slice.cols, vol.ny);
        assert_eq!(slice.rows, vol.nz);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
