use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::segy::Slice2D;
use crate::storage::SliceRequestKey;

const DEFAULT_RAM_BUDGET_BYTES: usize = 1024 * 1024 * 1024; // 1024 MiB
const DEFAULT_DISK_BUDGET_BYTES: u64 = 10 * 1024 * 1024 * 1024; // 10 GiB

#[derive(Clone, Debug)]
pub struct CacheStats {
    pub ram_used_bytes: usize,
    pub ram_budget_bytes: usize,
    pub ram_entries: usize,
    pub ram_hits: u64,
    pub ram_misses: u64,
    pub ram_evictions: u64,
    pub disk_used_bytes: u64,
    pub disk_budget_bytes: u64,
    pub disk_entries: usize,
    pub disk_hits: u64,
    pub disk_misses: u64,
    pub disk_evictions: u64,
}

impl CacheStats {
    pub fn ram_hit_ratio(&self) -> f32 {
        let total = self.ram_hits + self.ram_misses;
        if total == 0 {
            0.0
        } else {
            (self.ram_hits as f32 / total as f32) * 100.0
        }
    }
}

pub fn slice_approx_bytes(slice: &Slice2D) -> usize {
    slice.data.len() * std::mem::size_of::<f32>()
        + slice.headers.len() * std::mem::size_of::<crate::segy::TraceHeader>()
        + slice.col_labels.len() * std::mem::size_of::<i32>()
        + 256
}

struct RamEntry {
    slice: Arc<Slice2D>,
    bytes: usize,
    gen: u64,
}

pub struct RamSliceCache {
    entries: HashMap<SliceRequestKey, RamEntry>,
    lru_queue: VecDeque<(SliceRequestKey, u64)>,
    clock: u64,
    used_bytes: usize,
    budget_bytes: usize,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl RamSliceCache {
    pub fn new(budget_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            lru_queue: VecDeque::new(),
            clock: 0,
            used_bytes: 0,
            budget_bytes: budget_bytes.max(1024 * 1024),
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    pub fn get(&mut self, key: &SliceRequestKey) -> Option<Arc<Slice2D>> {
        if let Some(entry) = self.entries.get_mut(key) {
            self.clock = self.clock.wrapping_add(1);
            entry.gen = self.clock;
            self.lru_queue.push_back((*key, self.clock));
            self.hits += 1;
            Some(entry.slice.clone())
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn put(&mut self, key: SliceRequestKey, slice: Arc<Slice2D>) {
        let bytes = slice_approx_bytes(&slice);
        if let Some(old) = self.entries.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(old.bytes);
        }
        self.evict_until_fits(bytes);
        self.clock = self.clock.wrapping_add(1);
        let gen = self.clock;
        self.used_bytes += bytes;
        self.entries.insert(key, RamEntry { slice, bytes, gen });
        self.lru_queue.push_back((key, gen));
    }

    fn evict_until_fits(&mut self, incoming_bytes: usize) {
        while !self.entries.is_empty() && self.used_bytes.saturating_add(incoming_bytes) > self.budget_bytes {
            let Some((k, gen)) = self.lru_queue.pop_front() else {
                break;
            };
            let is_live = self.entries.get(&k).map(|e| e.gen == gen).unwrap_or(false);
            if is_live {
                if let Some(removed) = self.entries.remove(&k) {
                    self.used_bytes = self.used_bytes.saturating_sub(removed.bytes);
                    self.evictions += 1;
                }
            }
        }
    }

    pub fn set_budget_bytes(&mut self, budget_bytes: usize) {
        self.budget_bytes = budget_bytes.max(1024 * 1024);
        self.evict_until_fits(0);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.lru_queue.clear();
        self.used_bytes = 0;
    }
}

#[cfg_attr(not(target_os = "windows"), allow(unused_variables))]
fn disk_cache_dir_for(win_name: &str, unix_name: &str, tmp_name: &str) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA")) {
            return PathBuf::from(local).join(win_name).join("cache");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(xdg).join(unix_name);
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache").join(unix_name);
    }
    std::env::temp_dir().join(tmp_name)
}

pub fn default_disk_cache_dir() -> PathBuf {
    disk_cache_dir_for(
        "SimpleSeismicViewer",
        "simple-seismic-viewer",
        "simple-seismic-viewer-cache",
    )
}

fn legacy_disk_cache_dir() -> PathBuf {
    disk_cache_dir_for("ViscopuppyViewer", "viscopuppy", "viscopuppy-cache")
}

fn migrate_legacy_cache_if_needed(target: &Path) {
    let legacy = legacy_disk_cache_dir();
    if target.exists() || !legacy.exists() {
        return;
    }
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::rename(&legacy, target);
}

/// Deterministic 128-bit FNV-1a hex key for filesystem-safe cache entries.
pub fn stable_cache_hash(input: &str) -> String {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for &b in input.as_bytes() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x100000001b3);
        h2 ^= (b as u64).wrapping_add(0x9e);
        h2 = h2.wrapping_mul(0x100000001b3);
    }
    format!("{h1:016x}{h2:016x}")
}

pub struct DiskCache {
    root: PathBuf,
    indices_dir: PathBuf,
    chunks_dir: PathBuf,
    budget_bytes: AtomicU64,
    used_bytes: AtomicU64,
    entries_count: AtomicU64,
    hits: AtomicU64,
    misses: AtomicU64,
    evictions: AtomicU64,
    io_lock: Mutex<()>,
}

impl DiskCache {
    pub fn new(root: PathBuf, budget_bytes: u64) -> Self {
        let indices_dir = root.join("indices");
        let chunks_dir = root.join("chunks");
        let _ = fs::create_dir_all(&indices_dir);
        let _ = fs::create_dir_all(&chunks_dir);
        let cache = Self {
            root,
            indices_dir,
            chunks_dir,
            budget_bytes: AtomicU64::new(budget_bytes.max(1024 * 1024)),
            used_bytes: AtomicU64::new(0),
            entries_count: AtomicU64::new(0),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            evictions: AtomicU64::new(0),
            io_lock: Mutex::new(()),
        };
        cache.rescan_usage();
        cache
    }

    pub fn default_native() -> Self {
        let dir = default_disk_cache_dir();
        migrate_legacy_cache_if_needed(&dir);
        Self::new(dir, DEFAULT_DISK_BUDGET_BYTES)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn index_path_for(&self, key: &str) -> PathBuf {
        self.indices_dir.join(format!("{}.idx", stable_cache_hash(key)))
    }

    pub fn chunk_path_for(&self, key: &str) -> PathBuf {
        self.chunks_dir.join(format!("{}.chk", stable_cache_hash(key)))
    }

    pub fn read_index(&self, key: &str) -> Option<Vec<u8>> {
        self.read_file_entry(&self.index_path_for(key))
    }

    pub fn write_index(&self, key: &str, bytes: &[u8]) -> Result<(), String> {
        self.write_file_entry(&self.index_path_for(key), bytes)
    }

    #[allow(dead_code)]
    pub fn read_chunk(&self, key: &str) -> Option<Vec<u8>> {
        self.read_file_entry(&self.chunk_path_for(key))
    }

    #[allow(dead_code)]
    pub fn write_chunk(&self, key: &str, bytes: &[u8]) -> Result<(), String> {
        self.write_file_entry(&self.chunk_path_for(key), bytes)
    }

    fn read_file_entry(&self, path: &Path) -> Option<Vec<u8>> {
        match fs::read(path) {
            Ok(data) => {
                self.hits.fetch_add(1, Ordering::Relaxed);
                let _ = Self::touch_mtime(path);
                Some(data)
            }
            Err(_) => {
                self.misses.fetch_add(1, Ordering::Relaxed);
                None
            }
        }
    }

    fn write_file_entry(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        let _guard = self.io_lock.lock().unwrap();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create cache dir: {e}"))?;
        }
        let tmp_name = format!(
            "{}.{}.tmp",
            path.file_name().and_then(|n| n.to_str()).unwrap_or("entry"),
            std::process::id()
        );
        let tmp_path = path.with_file_name(tmp_name);
        fs::write(&tmp_path, bytes).map_err(|e| format!("Failed to write cache temp file: {e}"))?;
        fs::rename(&tmp_path, path).map_err(|e| format!("Failed to commit cache file: {e}"))?;
        drop(_guard);
        self.enforce_budget();
        Ok(())
    }

    fn touch_mtime(path: &Path) -> std::io::Result<()> {
        let file = fs::OpenOptions::new().write(true).open(path)?;
        file.set_modified(SystemTime::now())
    }

    fn collect_entries(&self) -> Vec<(PathBuf, u64, SystemTime)> {
        let mut files = Vec::new();
        for dir in [&self.chunks_dir, &self.indices_dir] {
            if let Ok(rd) = fs::read_dir(dir) {
                for ent in rd.flatten() {
                    let p = ent.path();
                    if p.is_file() && p.extension().and_then(|s| s.to_str()) != Some("tmp") {
                        if let Ok(meta) = ent.metadata() {
                            let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                            files.push((p, meta.len(), mtime));
                        }
                    }
                }
            }
        }
        files
    }

    pub fn rescan_usage(&self) {
        let _guard = self.io_lock.lock().unwrap();
        let files = self.collect_entries();
        let total: u64 = files.iter().map(|(_, sz, _)| *sz).sum();
        self.used_bytes.store(total, Ordering::Relaxed);
        self.entries_count.store(files.len() as u64, Ordering::Relaxed);
    }

    pub fn enforce_budget(&self) {
        let _guard = self.io_lock.lock().unwrap();
        let mut files = self.collect_entries();
        let mut total: u64 = files.iter().map(|(_, sz, _)| *sz).sum();
        let budget = self.budget_bytes.load(Ordering::Relaxed);
        if total > budget {
            let target = (budget * 9) / 10;
            files.sort_by_key(|(_, _, mt)| *mt);
            for (path, sz, _) in &files {
                if total <= target {
                    break;
                }
                if fs::remove_file(path).is_ok() {
                    total = total.saturating_sub(*sz);
                    self.evictions.fetch_add(1, Ordering::Relaxed);
                }
            }
            let remaining = self.collect_entries();
            self.used_bytes
                .store(remaining.iter().map(|(_, sz, _)| *sz).sum(), Ordering::Relaxed);
            self.entries_count.store(remaining.len() as u64, Ordering::Relaxed);
        } else {
            self.used_bytes.store(total, Ordering::Relaxed);
            self.entries_count.store(files.len() as u64, Ordering::Relaxed);
        }
    }

    pub fn set_budget_bytes(&self, budget_bytes: u64) {
        self.budget_bytes
            .store(budget_bytes.max(1024 * 1024), Ordering::Relaxed);
        self.enforce_budget();
    }

    pub fn clear(&self) {
        let _guard = self.io_lock.lock().unwrap();
        for (path, _, _) in self.collect_entries() {
            let _ = fs::remove_file(path);
        }
        self.used_bytes.store(0, Ordering::Relaxed);
        self.entries_count.store(0, Ordering::Relaxed);
    }
}

pub struct CacheManager {
    ram: Mutex<RamSliceCache>,
    pub disk: DiskCache,
}

impl CacheManager {
    pub fn new_default() -> Arc<Self> {
        Arc::new(Self {
            ram: Mutex::new(RamSliceCache::new(DEFAULT_RAM_BUDGET_BYTES)),
            disk: DiskCache::default_native(),
        })
    }

    pub fn new_with_dirs(ram_budget_bytes: usize, disk_dir: PathBuf, disk_budget_bytes: u64) -> Arc<Self> {
        Arc::new(Self {
            ram: Mutex::new(RamSliceCache::new(ram_budget_bytes)),
            disk: DiskCache::new(disk_dir, disk_budget_bytes),
        })
    }

    pub fn get_slice(&self, key: &SliceRequestKey) -> Option<Arc<Slice2D>> {
        self.ram.lock().unwrap().get(key)
    }

    pub fn put_slice(&self, key: SliceRequestKey, slice: Arc<Slice2D>) {
        self.ram.lock().unwrap().put(key, slice);
    }

    pub fn set_ram_budget_mb(&self, mb: usize) {
        self.ram
            .lock()
            .unwrap()
            .set_budget_bytes(mb.saturating_mul(1024 * 1024));
    }

    pub fn set_disk_budget_mb(&self, mb: u64) {
        self.disk.set_budget_bytes(mb.saturating_mul(1024 * 1024));
    }

    pub fn clear_ram(&self) {
        self.ram.lock().unwrap().clear();
    }

    pub fn clear_disk(&self) {
        self.disk.clear();
    }

    pub fn clear_all(&self) {
        self.clear_ram();
        self.clear_disk();
    }

    pub fn disk_cache_dir(&self) -> &Path {
        self.disk.root()
    }

    pub fn stats(&self) -> CacheStats {
        let ram = self.ram.lock().unwrap();
        CacheStats {
            ram_used_bytes: ram.used_bytes,
            ram_budget_bytes: ram.budget_bytes,
            ram_entries: ram.entries.len(),
            ram_hits: ram.hits,
            ram_misses: ram.misses,
            ram_evictions: ram.evictions,
            disk_used_bytes: self.disk.used_bytes.load(Ordering::Relaxed),
            disk_budget_bytes: self.disk.budget_bytes.load(Ordering::Relaxed),
            disk_entries: self.disk.entries_count.load(Ordering::Relaxed) as usize,
            disk_hits: self.disk.hits.load(Ordering::Relaxed),
            disk_misses: self.disk.misses.load(Ordering::Relaxed),
            disk_evictions: self.disk.evictions.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segy::SliceAxis;

    fn dummy_slice(cols: usize, rows: usize) -> Arc<Slice2D> {
        Arc::new(Slice2D {
            cols,
            rows,
            data: vec![1.0; cols * rows],
            col_labels: (1..=cols as i32).collect(),
            headers: Vec::new(),
            row_start_ms: 0.0,
            row_step_ms: 2.0,
            is_time_slice: false,
            col_axis_title: "X".to_string(),
            row_axis_title: "Z".to_string(),
        })
    }

    #[test]
    fn ram_lru_evicts_oldest_and_keeps_mru() {
        // Each slice ~ 250_000 * 4 + 1000 * 4 + 256 ~= 1_004_256 bytes (< 1.05 MB)
        // Budget 2.2 MB holds 2 slices, forcing eviction on 3rd.
        let mut cache = RamSliceCache::new(2_200_000);
        let k1 = SliceRequestKey::new(1, 0, SliceAxis::Inline, 0, 0.0, 0.0, 0.0, 1);
        let k2 = SliceRequestKey::new(1, 0, SliceAxis::Inline, 1, 0.0, 0.0, 0.0, 1);
        let k3 = SliceRequestKey::new(1, 0, SliceAxis::Inline, 2, 0.0, 0.0, 0.0, 1);

        cache.put(k1, dummy_slice(500, 500));
        cache.put(k2, dummy_slice(500, 500));
        // Touch k1 so k2 becomes LRU
        assert!(cache.get(&k1).is_some());
        cache.put(k3, dummy_slice(500, 500));

        assert!(cache.get(&k1).is_some(), "MRU key k1 should stay cached");
        assert!(cache.get(&k3).is_some(), "Newly inserted k3 should stay cached");
        assert!(cache.get(&k2).is_none(), "LRU key k2 should be evicted");
        assert_eq!(cache.evictions, 1);
    }

    #[test]
    fn disk_cache_writes_reads_evicts_and_clears() {
        let dir = std::env::temp_dir().join(format!("vp_disk_cache_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let disk = DiskCache::new(dir.clone(), 1_100_000);

        let payload_a = vec![7u8; 500_000];
        let payload_b = vec![8u8; 500_000];
        let payload_c = vec![9u8; 500_000];

        disk.write_index("idx_a", &payload_a).unwrap();
        assert_eq!(disk.read_index("idx_a").as_deref(), Some(payload_a.as_slice()));

        std::thread::sleep(std::time::Duration::from_millis(20));
        disk.write_chunk("chk_b", &payload_b).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        disk.write_chunk("chk_c", &payload_c).unwrap();

        assert!(disk.used_bytes.load(Ordering::Relaxed) <= 1_100_000);
        assert!(disk.evictions.load(Ordering::Relaxed) >= 1);

        disk.clear();
        assert_eq!(disk.used_bytes.load(Ordering::Relaxed), 0);
        assert!(disk.read_chunk("chk_c").is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
