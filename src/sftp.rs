use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::SeekFrom;
use std::ops::Range;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use bytes::{Bytes, BytesMut};
use futures::stream::{self, BoxStream};
use futures::StreamExt;
use object_store::path::Path as ObjPath;
use object_store::{
    CopyOptions, GetOptions, GetRange, GetResult, GetResultPayload, ListResult, MultipartUpload,
    ObjectMeta, ObjectStore, PutMultipartOptions, PutOptions, PutPayload, PutResult,
};
use openssh_sftp_client::error::{Error as SftpClientError, SftpErrorKind};
use openssh_sftp_client::file::File as SftpFile;
use openssh_sftp_client::{Sftp, SftpOptions};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, Semaphore};
use url::Url;

use crate::cache::CacheManager;
use crate::cloud::{RemoteBrowserEntry, RemoteDiscoveredItem, RemoteFormatHint};
use crate::storage::{ByteStore, NetworkTelemetry};

const SFTP_CACHE_BLOCK_SIZE: u64 = 512 * 1024; // 512 KiB Lustre-friendly block alignment
const MAX_SFTP_COALESCED_FETCH_BYTES: usize = 2 * 1024 * 1024; // 2 MiB
const MAX_SFTP_DISK_CACHE_OBJECT_BYTES: usize = 32 * 1024 * 1024; // 32 MiB
const SFTP_CONCURRENCY: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SftpAuthConfig {
    pub host: String,
    pub user: String,
    pub port: Option<u16>,
    pub identity_file: String,
    pub proxy_jump: String,
    pub ssh_config_path: String,
    pub remote_path: String,
}

impl SftpAuthConfig {
    pub fn normalized_remote_path(&self) -> String {
        let p = self.remote_path.trim();
        if p.is_empty() || p == "/" {
            "/".to_string()
        } else if p.starts_with('/') {
            p.to_string()
        } else {
            format!("/{p}")
        }
    }

    fn authority(&self) -> String {
        let h = self.host.trim();
        let u = self.user.trim();
        let mut out = if u.is_empty() {
            h.to_string()
        } else {
            format!("{u}@{h}")
        };
        if let Some(port) = self.port {
            out.push_str(&format!(":{port}"));
        }
        out
    }

    pub fn folder_uri(&self) -> String {
        let p = self.normalized_remote_path();
        let p_trimmed = p.trim_end_matches('/');
        if p_trimmed.is_empty() {
            format!("sftp://{}/", self.authority())
        } else {
            format!("sftp://{}{p_trimmed}/", self.authority())
        }
    }

    pub fn file_uri(&self, remote_file_path: &str) -> String {
        let clean = if remote_file_path.starts_with('/') {
            remote_file_path.to_string()
        } else {
            format!("/{remote_file_path}")
        };
        format!("sftp://{}{clean}", self.authority())
    }

    pub fn parse_sftp_uri(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("SFTP URI is empty".to_string());
        }
        let url =
            Url::parse(trimmed).map_err(|e| format!("Invalid SFTP URI '{trimmed}': {e}"))?;
        if url.scheme() != "sftp" {
            return Err(format!(
                "Invalid scheme '{}' (expected sftp://)",
                url.scheme()
            ));
        }
        let host = url
            .host_str()
            .filter(|h| !h.is_empty())
            .ok_or_else(|| "Missing SSH host in SFTP URI".to_string())?
            .to_string();
        let path = url.path();
        let remote_path = if path.is_empty() {
            "/".to_string()
        } else {
            path.to_string()
        };
        Ok(Self {
            host,
            user: url.username().to_string(),
            port: url.port(),
            remote_path,
            ..Default::default()
        })
    }

    pub fn extract_remote_path(uri_or_path: &str) -> String {
        let t = uri_or_path.trim();
        if t.starts_with("sftp://") {
            if let Ok(parsed) = Self::parse_sftp_uri(t) {
                return parsed.remote_path;
            }
        }
        t.to_string()
    }
}

/// Parses a pasted OpenSSH CLI string (e.g. `ssh user@host -p 2222 -J bastion -i key:/path`)
/// or `sftp://...` URI into an `SftpAuthConfig`.
pub fn parse_ssh_command_line(input: &str) -> SftpAuthConfig {
    let trimmed = input.trim();
    if trimmed.starts_with("sftp://") {
        if let Ok(cfg) = SftpAuthConfig::parse_sftp_uri(trimmed) {
            return cfg;
        }
    }
    let mut tokens: Vec<&str> = trimmed.split_whitespace().collect();
    if tokens.first().is_some_and(|t| t.eq_ignore_ascii_case("ssh") || t.eq_ignore_ascii_case("sftp")) {
        tokens.remove(0);
    }

    let mut cfg = SftpAuthConfig::default();
    let mut i = 0usize;
    while i < tokens.len() {
        let tok = tokens[i];
        match tok {
            "-p" | "-P" => {
                if i + 1 < tokens.len() {
                    cfg.port = tokens[i + 1].parse::<u16>().ok();
                    i += 2;
                    continue;
                }
            }
            "-l" => {
                if i + 1 < tokens.len() {
                    cfg.user = tokens[i + 1].to_string();
                    i += 2;
                    continue;
                }
            }
            "-i" => {
                if i + 1 < tokens.len() {
                    cfg.identity_file = tokens[i + 1].to_string();
                    i += 2;
                    continue;
                }
            }
            "-J" => {
                if i + 1 < tokens.len() {
                    cfg.proxy_jump = tokens[i + 1].to_string();
                    i += 2;
                    continue;
                }
            }
            "-F" => {
                if i + 1 < tokens.len() {
                    cfg.ssh_config_path = tokens[i + 1].to_string();
                    i += 2;
                    continue;
                }
            }
            "-o" => {
                i += 2;
                continue;
            }
            t if t.starts_with('-') => {
                i += 1;
                continue;
            }
            target => {
                if cfg.host.is_empty() {
                    let (user_host, rpath) = match target.split_once(':') {
                        Some((uh, p)) if !p.is_empty() && !p.chars().all(|c| c.is_ascii_digit()) => {
                            (uh, Some(p))
                        }
                        Some((uh, port_s)) if port_s.chars().all(|c| c.is_ascii_digit()) => {
                            if cfg.port.is_none() {
                                cfg.port = port_s.parse::<u16>().ok();
                            }
                            (uh, None)
                        }
                        _ => (target, None),
                    };
                    if let Some((u, h)) = user_host.split_once('@') {
                        if cfg.user.is_empty() {
                            cfg.user = u.to_string();
                        }
                        cfg.host = h.to_string();
                    } else {
                        cfg.host = user_host.to_string();
                    }
                    if let Some(p) = rpath {
                        cfg.remote_path = p.to_string();
                    }
                } else if cfg.remote_path.is_empty() && target.starts_with('/') {
                    cfg.remote_path = target.to_string();
                }
            }
        }
        i += 1;
    }
    cfg
}

pub fn parse_ssh_config_hosts(custom_path: Option<&Path>) -> Vec<String> {
    let path = match custom_path.filter(|p| !p.as_os_str().is_empty()) {
        Some(p) => p.to_path_buf(),
        None => {
            let Some(home) = std::env::var_os("HOME") else {
                return Vec::new();
            };
            Path::new(&home).join(".ssh").join("config")
        }
    };
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut hosts = Vec::new();
    for raw_line in content.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(kw) = parts.next() else {
            continue;
        };
        if kw.eq_ignore_ascii_case("host") {
            for pat in parts {
                if pat.contains('*') || pat.contains('?') || pat.starts_with('!') {
                    continue;
                }
                if seen.insert(pat.to_string()) {
                    hosts.push(pat.to_string());
                }
            }
        }
    }
    hosts
}

fn sftp_err_to_obj_err(err: SftpClientError, path: &ObjPath, op: &str) -> object_store::Error {
    if matches!(err, SftpClientError::SftpError(SftpErrorKind::NoSuchFile, _)) {
        object_store::Error::NotFound {
            path: path.to_string(),
            source: Box::new(err),
        }
    } else {
        object_store::Error::Generic {
            store: "SFTP",
            source: Box::new(std::io::Error::other(format!("{op} {path}: {err}"))),
        }
    }
}

fn resolve_ssh_config_for_cli(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.chars().any(char::is_whitespace) {
        return trimmed.to_string();
    }
    let p = Path::new(trimmed);
    if let Ok(cwd) = std::env::current_dir() {
        if let Ok(rel) = p.strip_prefix(&cwd) {
            let rel_s = rel.to_string_lossy();
            if !rel_s.is_empty() && !rel_s.chars().any(char::is_whitespace) {
                return rel_s.into_owned();
            }
        }
    }
    #[cfg(unix)]
    {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let target = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let mut hasher = DefaultHasher::new();
        target.hash(&mut hasher);
        let link = std::env::temp_dir().join(format!("vp_ssh_cfg_{:016x}", hasher.finish()));
        if !link.to_string_lossy().chars().any(char::is_whitespace) {
            let _ = std::fs::remove_file(&link);
            if std::os::unix::fs::symlink(&target, &link).is_ok() {
                return link.to_string_lossy().into_owned();
            }
        }
    }
    trimmed.to_string()
}

pub struct SftpSession {
    sftp: Sftp,
    _child: Mutex<Child>,
}

impl fmt::Debug for SftpSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SftpSession").finish()
    }
}

impl SftpSession {
    pub async fn connect(cfg: &SftpAuthConfig) -> Result<Arc<Self>, String> {
        let host = cfg.host.trim();
        if host.is_empty() {
            return Err("SSH Host cannot be empty.".to_string());
        }
        let mut cmd = Command::new("ssh");
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        cmd.args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=15"]);

        let ssh_cfg = cfg.ssh_config_path.trim();
        if !ssh_cfg.is_empty() {
            let resolved_cfg = resolve_ssh_config_for_cli(ssh_cfg);
            cmd.args(["-F", &resolved_cfg]);
        }
        if let Some(port) = cfg.port {
            cmd.args(["-p", &port.to_string()]);
        }
        let user = cfg.user.trim();
        if !user.is_empty() {
            cmd.args(["-l", user]);
        }
        let id_file = cfg.identity_file.trim();
        if !id_file.is_empty() {
            cmd.args(["-i", id_file]);
        }
        let jump = cfg.proxy_jump.trim();
        if !jump.is_empty() {
            cmd.args(["-J", jump]);
        }
        cmd.args(["-s", "--", host, "sftp"]);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to spawn system `ssh` for host '{host}': {e}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Failed to attach stdin to ssh child process".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Failed to attach stdout to ssh child process".to_string())?;
        let mut stderr = child.stderr.take();

        match Sftp::new(stdin, stdout, SftpOptions::default()).await {
            Ok(sftp) => Ok(Arc::new(Self {
                sftp,
                _child: Mutex::new(child),
            })),
            Err(e) => {
                let mut stderr_txt = String::new();
                if let Some(ref mut err_pipe) = stderr {
                    let mut buf = Vec::new();
                    let _ = tokio::time::timeout(
                        Duration::from_millis(500),
                        err_pipe.read_to_end(&mut buf),
                    )
                    .await;
                    stderr_txt = String::from_utf8_lossy(&buf).trim().to_string();
                }
                let _ = child.kill().await;
                if stderr_txt.is_empty() {
                    Err(format!("SSH/SFTP connection to '{host}' failed: {e}"))
                } else {
                    Err(format!(
                        "SSH/SFTP connection to '{host}' failed: {e} ({stderr_txt})"
                    ))
                }
            }
        }
    }

    pub fn sftp(&self) -> &Sftp {
        &self.sftp
    }
}

pub struct SftpByteStore {
    session: Arc<SftpSession>,
    remote_path: String,
    uri: String,
    len: u64,
    mtime_secs: u64,
    cache: Arc<CacheManager>,
    telemetry: Arc<NetworkTelemetry>,
    rt_handle: tokio::runtime::Handle,
    handle_pool: Arc<Mutex<Vec<SftpFile>>>,
    pool_sem: Arc<Semaphore>,
}

impl SftpByteStore {
    pub async fn open(
        session: Arc<SftpSession>,
        remote_path: String,
        uri: String,
        cache: Arc<CacheManager>,
        telemetry: Arc<NetworkTelemetry>,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        telemetry.begin_request();
        let open_res = session.sftp().open(&remote_path).await;
        let mut file = match open_res {
            Ok(f) => f,
            Err(e) => {
                telemetry.end_request(0);
                return Err(format!("SFTP open failed for {remote_path}: {e}"));
            }
        };
        let meta_res = file.metadata().await;
        telemetry.end_request(0);
        let meta = meta_res
            .map_err(|e| format!("SFTP metadata failed for {remote_path}: {e}"))?;
        let len = meta
            .len()
            .ok_or_else(|| format!("SFTP file {remote_path} did not report a file length"))?;
        let mtime_secs = meta.modified().map(|t| t.into_raw() as u64).unwrap_or(0);

        Ok(Self {
            session,
            remote_path,
            uri,
            len,
            mtime_secs,
            cache,
            telemetry,
            rt_handle,
            handle_pool: Arc::new(Mutex::new(vec![file])),
            pool_sem: Arc::new(Semaphore::new(SFTP_CONCURRENCY)),
        })
    }

    fn block_cache_key(&self, block_idx: u64) -> String {
        format!(
            "sftp_blk:{}:{}:{}:{block_idx}",
            self.uri, self.len, self.mtime_secs
        )
    }

    async fn read_range_uncached(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let _permit = self
            .pool_sem
            .acquire()
            .await
            .map_err(|_| "SFTP semaphore closed".to_string())?;
        let mut file = {
            let mut guard = self.handle_pool.lock().await;
            guard.pop()
        };
        if file.is_none() {
            file = Some(
                self.session
                    .sftp()
                    .open(&self.remote_path)
                    .await
                    .map_err(|e| format!("SFTP open handle failed for {}: {e}", self.remote_path))?,
            );
        }
        let mut file = file.expect("handle ensured");

        self.telemetry.begin_request();
        let seek_res = file.seek(SeekFrom::Start(offset)).await;
        if let Err(e) = seek_res {
            self.telemetry.end_request(0);
            return Err(format!("SFTP seek failed ({} @ {offset}): {e}", self.uri));
        }

        let buf_res = file.read_all(len, BytesMut::with_capacity(len)).await;
        match buf_res {
            Ok(bytes) => {
                let out = bytes.to_vec();
                self.telemetry.end_request(out.len() as u64);
                let mut guard = self.handle_pool.lock().await;
                if guard.len() < SFTP_CONCURRENCY {
                    guard.push(file);
                }
                Ok(out)
            }
            Err(e) => {
                self.telemetry.end_request(0);
                Err(format!(
                    "SFTP read failed ({} @ {offset}+{len}): {e}",
                    self.uri
                ))
            }
        }
    }

    async fn read_range_async(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let end = offset
            .checked_add(len as u64)
            .ok_or_else(|| "Offset overflow".to_string())?;
        if end > self.len {
            return Err(format!(
                "SFTP read out of bounds: offset={offset} len={len} file_len={}",
                self.len
            ));
        }

        if len > MAX_SFTP_COALESCED_FETCH_BYTES {
            let range_key = format!(
                "sftp_rng:{}:{}:{}:{offset}:{len}",
                self.uri, self.len, self.mtime_secs
            );
            if let Some(cached) = self.cache.disk.read_chunk(&range_key) {
                if cached.len() == len {
                    return Ok(cached);
                }
            }
            let v = self.read_range_uncached(offset, len).await?;
            if v.len() <= MAX_SFTP_DISK_CACHE_OBJECT_BYTES {
                let _ = self.cache.disk.write_chunk(&range_key, &v);
            }
            return Ok(v);
        }

        let first_blk = offset / SFTP_CACHE_BLOCK_SIZE;
        let last_blk = (end - 1) / SFTP_CACHE_BLOCK_SIZE;
        let num_blks = (last_blk - first_blk + 1) as usize;
        let mut block_bufs: Vec<Option<Vec<u8>>> = vec![None; num_blks];
        let mut missing: Vec<(usize, u64, usize)> = Vec::new();

        for (bi, slot) in block_bufs.iter_mut().enumerate() {
            let blk_idx = first_blk + bi as u64;
            let key = self.block_cache_key(blk_idx);
            let blk_start = blk_idx * SFTP_CACHE_BLOCK_SIZE;
            let blk_end = (blk_start + SFTP_CACHE_BLOCK_SIZE).min(self.len);
            let expected_len = (blk_end - blk_start) as usize;
            if let Some(cached) = self.cache.disk.read_chunk(&key) {
                if cached.len() == expected_len {
                    *slot = Some(cached);
                    continue;
                }
            }
            missing.push((bi, blk_start, expected_len));
        }

        if !missing.is_empty() {
            let fetched: Vec<(usize, Result<Vec<u8>, String>)> =
                stream::iter(missing.into_iter().map(|(bi, blk_start, blen)| async move {
                    let res = self.read_range_uncached(blk_start, blen).await;
                    (bi, res)
                }))
                .buffer_unordered(SFTP_CONCURRENCY)
                .collect()
                .await;

            for (bi, res) in fetched {
                let v = res?;
                let blk_idx = first_blk + bi as u64;
                let key = self.block_cache_key(blk_idx);
                let _ = self.cache.disk.write_chunk(&key, &v);
                block_bufs[bi] = Some(v);
            }
        }

        let mut out = Vec::with_capacity(len);
        for (bi, maybe_blk) in block_bufs.into_iter().enumerate() {
            let blk = maybe_blk.ok_or_else(|| "Missing SFTP block after fetch".to_string())?;
            let blk_start = (first_blk + bi as u64) * SFTP_CACHE_BLOCK_SIZE;
            let blk_end = blk_start + blk.len() as u64;
            let copy_start = offset.max(blk_start);
            let copy_end = end.min(blk_end);
            if copy_start < copy_end {
                let rel_s = (copy_start - blk_start) as usize;
                let rel_e = (copy_end - blk_start) as usize;
                out.extend_from_slice(&blk[rel_s..rel_e]);
            }
        }
        Ok(out)
    }

    async fn read_ranges_async(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        if ranges.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = vec![Vec::new(); ranges.len()];
        let mut large_ranges: Vec<(usize, u64, usize)> = Vec::new();
        let mut small_ranges: Vec<(usize, u64, usize)> = Vec::new();
        let mut needed_blocks: HashMap<u64, Option<Vec<u8>>> = HashMap::new();

        for (idx, &(off, len)) in ranges.iter().enumerate() {
            if len == 0 {
                continue;
            }
            let end = off
                .checked_add(len as u64)
                .ok_or_else(|| "Offset overflow".to_string())?;
            if end > self.len {
                return Err(format!(
                    "SFTP read out of bounds: offset={off} len={len} file_len={}",
                    self.len
                ));
            }
            if len > MAX_SFTP_COALESCED_FETCH_BYTES {
                large_ranges.push((idx, off, len));
            } else {
                let first_blk = off / SFTP_CACHE_BLOCK_SIZE;
                let last_blk = (end - 1) / SFTP_CACHE_BLOCK_SIZE;
                for blk_idx in first_blk..=last_blk {
                    needed_blocks.entry(blk_idx).or_insert(None);
                }
                small_ranges.push((idx, off, len));
            }
        }

        if !needed_blocks.is_empty() {
            let mut missing_blks: Vec<(u64, u64, usize)> = Vec::new();
            for (&blk_idx, slot) in &mut needed_blocks {
                let key = self.block_cache_key(blk_idx);
                let blk_start = blk_idx * SFTP_CACHE_BLOCK_SIZE;
                let blk_end = (blk_start + SFTP_CACHE_BLOCK_SIZE).min(self.len);
                let expected = (blk_end - blk_start) as usize;
                if let Some(cached) = self.cache.disk.read_chunk(&key) {
                    if cached.len() == expected {
                        *slot = Some(cached);
                        continue;
                    }
                }
                missing_blks.push((blk_idx, blk_start, expected));
            }
            missing_blks.sort_unstable_by_key(|(b, _, _)| *b);

            if !missing_blks.is_empty() {
                let fetched: Vec<(u64, Result<Vec<u8>, String>)> =
                    stream::iter(missing_blks.into_iter().map(|(blk_idx, blk_start, blen)| async move {
                        let res = self.read_range_uncached(blk_start, blen).await;
                        (blk_idx, res)
                    }))
                    .buffer_unordered(SFTP_CONCURRENCY)
                    .collect()
                    .await;

                for (blk_idx, res) in fetched {
                    let v = res?;
                    let key = self.block_cache_key(blk_idx);
                    let _ = self.cache.disk.write_chunk(&key, &v);
                    needed_blocks.insert(blk_idx, Some(v));
                }
            }

            for (idx, off, len) in small_ranges {
                let end = off + len as u64;
                let first_blk = off / SFTP_CACHE_BLOCK_SIZE;
                let last_blk = (end - 1) / SFTP_CACHE_BLOCK_SIZE;
                let mut buf = Vec::with_capacity(len);
                for blk_idx in first_blk..=last_blk {
                    let blk = needed_blocks
                        .get(&blk_idx)
                        .and_then(|v| v.as_ref())
                        .ok_or_else(|| "Missing SFTP block after fetch".to_string())?;
                    let blk_start = blk_idx * SFTP_CACHE_BLOCK_SIZE;
                    let blk_end = blk_start + blk.len() as u64;
                    let copy_start = off.max(blk_start);
                    let copy_end = end.min(blk_end);
                    if copy_start < copy_end {
                        let rel_s = (copy_start - blk_start) as usize;
                        let rel_e = (copy_end - blk_start) as usize;
                        buf.extend_from_slice(&blk[rel_s..rel_e]);
                    }
                }
                out[idx] = buf;
            }
        }

        for (idx, off, len) in large_ranges {
            out[idx] = self.read_range_async(off, len).await?;
        }

        Ok(out)
    }
}

#[async_trait]
impl ByteStore for SftpByteStore {
    fn len(&self) -> u64 {
        self.len
    }

    fn uri(&self) -> &str {
        &self.uri
    }

    fn backend_label(&self) -> &'static str {
        "SFTP"
    }

    fn is_remote(&self) -> bool {
        true
    }

    fn mtime_secs(&self) -> u64 {
        self.mtime_secs
    }

    fn read_range_sync(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        let fut = self.read_range_async(offset, len);
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| self.rt_handle.block_on(fut))
        } else {
            self.rt_handle.block_on(fut)
        }
    }

    fn read_ranges_sync(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        let fut = self.read_ranges_async(ranges);
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| self.rt_handle.block_on(fut))
        } else {
            self.rt_handle.block_on(fut)
        }
    }

    async fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        self.read_range_async(offset, len).await
    }

    async fn read_ranges(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        self.read_ranges_async(ranges).await
    }
}

#[derive(Clone)]
pub struct SftpObjectStore {
    session: Arc<SftpSession>,
    root_dir: String,
    sem: Arc<Semaphore>,
}

impl SftpObjectStore {
    pub fn new(session: Arc<SftpSession>, root_dir: String) -> Self {
        let trimmed = root_dir.trim_end_matches('/').to_string();
        let root_dir = if trimmed.is_empty() {
            "/".to_string()
        } else {
            trimmed
        };
        Self {
            session,
            root_dir,
            sem: Arc::new(Semaphore::new(SFTP_CONCURRENCY)),
        }
    }

    fn resolve_path(&self, location: &ObjPath) -> String {
        let rel = location.as_ref().trim_start_matches('/');
        if rel.is_empty() {
            self.root_dir.clone()
        } else if self.root_dir == "/" {
            format!("/{rel}")
        } else {
            format!("{}/{rel}", self.root_dir)
        }
    }

    fn obj_path_from_full(&self, full_path: &str) -> Option<ObjPath> {
        let rel = if self.root_dir == "/" {
            full_path.trim_start_matches('/')
        } else {
            full_path
                .strip_prefix(&self.root_dir)
                .map(|s| s.trim_start_matches('/'))
                .unwrap_or(full_path.trim_start_matches('/'))
        };
        ObjPath::parse(rel).ok()
    }
}

impl fmt::Debug for SftpObjectStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SftpObjectStore({})", self.root_dir)
    }
}

impl fmt::Display for SftpObjectStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SftpObjectStore({})", self.root_dir)
    }
}

#[async_trait]
impl ObjectStore for SftpObjectStore {
    async fn put_opts(
        &self,
        _location: &ObjPath,
        _payload: PutPayload,
        _opts: PutOptions,
    ) -> object_store::Result<PutResult> {
        Err(object_store::Error::NotSupported {
            source: Box::new(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "SFTP store is read-only",
            )),
        })
    }

    async fn put_multipart_opts(
        &self,
        _location: &ObjPath,
        _opts: PutMultipartOptions,
    ) -> object_store::Result<Box<dyn MultipartUpload>> {
        Err(object_store::Error::NotSupported {
            source: Box::new(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "SFTP store is read-only",
            )),
        })
    }

    async fn get_opts(
        &self,
        location: &ObjPath,
        options: GetOptions,
    ) -> object_store::Result<GetResult> {
        let _permit = self.sem.acquire().await.map_err(|e| object_store::Error::Generic {
            store: "SFTP",
            source: Box::new(e),
        })?;
        let full = self.resolve_path(location);
        let mut fs = self.session.sftp().fs();
        let meta_raw = fs
            .metadata(&full)
            .await
            .map_err(|e| sftp_err_to_obj_err(e, location, "metadata"))?;
        let file_len = meta_raw.len().unwrap_or(0);
        let obj_meta = ObjectMeta {
            location: location.clone(),
            last_modified: meta_raw
                .modified()
                .map(|t| t.as_system_time().into())
                .unwrap_or_default(),
            size: file_len,
            e_tag: None,
            version: None,
        };

        if options.head {
            return Ok(GetResult {
                payload: GetResultPayload::Stream(futures::stream::empty().boxed()),
                meta: obj_meta,
                range: 0..0,
                attributes: Default::default(),
                extensions: Default::default(),
            });
        }

        let range: Range<u64> = match options.range {
            Some(GetRange::Bounded(r)) => {
                let s = r.start.min(file_len);
                let e = r.end.min(file_len);
                s..e
            }
            Some(GetRange::Offset(off)) => off.min(file_len)..file_len,
            Some(GetRange::Suffix(suf)) => file_len.saturating_sub(suf)..file_len,
            None => 0..file_len,
        };

        let want_len = (range.end - range.start) as usize;
        let data = if want_len == 0 {
            Bytes::new()
        } else {
            let mut file = self
                .session
                .sftp()
                .open(&full)
                .await
                .map_err(|e| sftp_err_to_obj_err(e, location, "open"))?;
            if range.start > 0 {
                file.seek(SeekFrom::Start(range.start)).await.map_err(|e| {
                    object_store::Error::Generic {
                        store: "SFTP",
                        source: Box::new(e),
                    }
                })?;
            }
            let buf = file
                .read_all(want_len, BytesMut::with_capacity(want_len))
                .await
                .map_err(|e| sftp_err_to_obj_err(e, location, "read"))?;
            buf.freeze()
        };

        let payload =
            GetResultPayload::Stream(futures::stream::once(async move { Ok(data) }).boxed());
        Ok(GetResult {
            payload,
            meta: obj_meta,
            range,
            attributes: Default::default(),
            extensions: Default::default(),
        })
    }

    fn delete_stream(
        &self,
        _locations: BoxStream<'static, object_store::Result<ObjPath>>,
    ) -> BoxStream<'static, object_store::Result<ObjPath>> {
        futures::stream::once(async {
            Err(object_store::Error::NotSupported {
                source: Box::new(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "SFTP store is read-only",
                )),
            })
        })
        .boxed()
    }

    fn list(&self, prefix: Option<&ObjPath>) -> BoxStream<'static, object_store::Result<ObjectMeta>> {
        let store = self.clone();
        let start_dir = match prefix {
            Some(p) => store.resolve_path(p),
            None => store.root_dir.clone(),
        };
        futures::stream::once(async move {
            let mut results = Vec::new();
            let mut stack = vec![start_dir];
            while let Some(dir) = stack.pop() {
                let mut fs = store.session.sftp().fs();
                let Ok(dir_handle) = fs.open_dir(&dir).await else {
                    continue;
                };
                let rd = dir_handle.read_dir();
                tokio::pin!(rd);
                while let Some(entry_res) = rd.next().await {
                    let Ok(entry) = entry_res else {
                        continue;
                    };
                    let name = entry.filename().to_string_lossy().to_string();
                    if name == "." || name == ".." {
                        continue;
                    }
                    let full = if dir == "/" {
                        format!("/{name}")
                    } else {
                        format!("{dir}/{name}")
                    };
                    let mut meta = entry.metadata();
                    if meta.file_type().map(|ft| ft.is_symlink()).unwrap_or(false) {
                        if let Ok(resolved) = store.session.sftp().fs().metadata(&full).await {
                            meta = resolved;
                        }
                    }
                    if meta.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                        stack.push(full);
                    } else if let Some(loc) = store.obj_path_from_full(&full) {
                        results.push(Ok(ObjectMeta {
                            location: loc,
                            last_modified: meta
                                .modified()
                                .map(|t| t.as_system_time().into())
                                .unwrap_or_default(),
                            size: meta.len().unwrap_or(0),
                            e_tag: None,
                            version: None,
                        }));
                    }
                }
            }
            futures::stream::iter(results)
        })
        .flatten()
        .boxed()
    }

    async fn list_with_delimiter(&self, prefix: Option<&ObjPath>) -> object_store::Result<ListResult> {
        let dir = match prefix {
            Some(p) => self.resolve_path(p),
            None => self.root_dir.clone(),
        };
        let mut fs = self.session.sftp().fs();
        let dir_handle = fs
            .open_dir(&dir)
            .await
            .map_err(|e| {
                let empty = ObjPath::from("");
                sftp_err_to_obj_err(e, prefix.unwrap_or(&empty), "open_dir")
            })?;
        let rd = dir_handle.read_dir();
        tokio::pin!(rd);
        let mut common_prefixes = Vec::new();
        let mut objects = Vec::new();

        while let Some(entry_res) = rd.next().await {
            let entry = entry_res.map_err(|e| object_store::Error::Generic {
                store: "SFTP",
                source: Box::new(e),
            })?;
            let name = entry.filename().to_string_lossy().to_string();
            if name == "." || name == ".." {
                continue;
            }
            let full = if dir == "/" {
                format!("/{name}")
            } else {
                format!("{dir}/{name}")
            };
            let mut meta = entry.metadata();
            if meta.file_type().map(|ft| ft.is_symlink()).unwrap_or(false) {
                if let Ok(resolved) = self.session.sftp().fs().metadata(&full).await {
                    meta = resolved;
                }
            }
            let Some(loc) = self.obj_path_from_full(&full) else {
                continue;
            };
            if meta.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                common_prefixes.push(loc);
            } else {
                objects.push(ObjectMeta {
                    location: loc,
                    last_modified: meta
                        .modified()
                        .map(|t| t.as_system_time().into())
                        .unwrap_or_default(),
                    size: meta.len().unwrap_or(0),
                    e_tag: None,
                    version: None,
                });
            }
        }
        Ok(ListResult {
            common_prefixes,
            objects,
            extensions: Default::default(),
        })
    }

    async fn copy_opts(
        &self,
        _from: &ObjPath,
        _to: &ObjPath,
        _options: CopyOptions,
    ) -> object_store::Result<()> {
        Err(object_store::Error::NotSupported {
            source: Box::new(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "SFTP store is read-only",
            )),
        })
    }
}

async fn has_sftp_zarr_marker(session: &SftpSession, dir: &str) -> bool {
    let base = dir.trim_end_matches('/');
    let mut fs = session.sftp().fs();
    for marker in ["zarr.json", ".zgroup", ".zarray"] {
        let p = if base.is_empty() {
            format!("/{marker}")
        } else {
            format!("{base}/{marker}")
        };
        if fs.metadata(&p).await.is_ok() {
            return true;
        }
    }
    false
}

async fn read_sftp_dir_resolved(
    session: &SftpSession,
    base: &str,
) -> Result<Vec<(String, String, openssh_sftp_client::metadata::MetaData)>, String> {
    let mut fs = session.sftp().fs();
    let dir_handle = fs
        .open_dir(base)
        .await
        .map_err(|e| format!("Failed to open remote directory '{base}': {e}"))?;
    let rd = dir_handle.read_dir();
    tokio::pin!(rd);
    let mut raw_entries = Vec::new();
    while let Some(entry_res) = rd.next().await {
        let entry = entry_res.map_err(|e| format!("SFTP readdir error in '{base}': {e}"))?;
        let name = entry.filename().to_string_lossy().to_string();
        if name == "." || name == ".." {
            continue;
        }
        raw_entries.push((name, entry.metadata()));
    }

    let mut out = Vec::with_capacity(raw_entries.len());
    for (name, mut meta) in raw_entries {
        let full = if base == "/" {
            format!("/{name}")
        } else {
            format!("{base}/{name}")
        };
        if meta.file_type().map(|ft| ft.is_symlink()).unwrap_or(false) {
            if let Ok(resolved) = session.sftp().fs().metadata(&full).await {
                meta = resolved;
            }
        }
        out.push((name, full, meta));
    }
    Ok(out)
}

pub async fn browse_sftp_dir(
    cfg: &SftpAuthConfig,
    dir_override: Option<&str>,
) -> Result<Vec<RemoteBrowserEntry>, String> {
    let session = SftpSession::connect(cfg).await?;
    let dir = dir_override
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| cfg.normalized_remote_path());
    let base = if dir == "/" {
        "/".to_string()
    } else {
        dir.trim_end_matches('/').to_string()
    };

    let entries = read_sftp_dir_resolved(&session, &base).await?;
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for (name, full, meta) in entries {
        if meta.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
            let is_zarr = has_sftp_zarr_marker(&session, &full).await;
            dirs.push(RemoteBrowserEntry {
                name,
                uri: full,
                is_dir: true,
                size_bytes: None,
                format: if is_zarr {
                    Some(RemoteFormatHint::ZarrMdio)
                } else {
                    None
                },
            });
        } else {
            let lower = name.to_ascii_lowercase();
            let fmt = if lower.ends_with(".sgy") || lower.ends_with(".segy") {
                Some(RemoteFormatHint::Segy)
            } else {
                None
            };
            if fmt.is_some() {
                files.push(RemoteBrowserEntry {
                    name,
                    uri: full,
                    is_dir: false,
                    size_bytes: meta.len(),
                    format: fmt,
                });
            }
        }
    }

    dirs.sort_by_key(|e| e.name.to_ascii_lowercase());
    files.sort_by_key(|e| e.name.to_ascii_lowercase());
    dirs.extend(files);
    Ok(dirs)
}

pub async fn discover_sftp_folder(
    session: &Arc<SftpSession>,
    cfg: &SftpAuthConfig,
) -> Result<Vec<RemoteDiscoveredItem>, String> {
    let dir = cfg.normalized_remote_path();
    let base = if dir == "/" {
        "/".to_string()
    } else {
        dir.trim_end_matches('/').to_string()
    };

    if has_sftp_zarr_marker(session, &base).await {
        let name = base
            .rsplit('/')
            .find(|s| !s.is_empty())
            .unwrap_or("dataset.zarr")
            .to_string();
        return Ok(vec![RemoteDiscoveredItem {
            name,
            uri: cfg.file_uri(&base),
            format: RemoteFormatHint::ZarrMdio,
        }]);
    }

    let entries = read_sftp_dir_resolved(session, &base).await?;
    let mut items = Vec::new();

    for (name, full, meta) in entries {
        if meta.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
            if has_sftp_zarr_marker(session, &full).await {
                items.push(RemoteDiscoveredItem {
                    name,
                    uri: cfg.file_uri(&full),
                    format: RemoteFormatHint::ZarrMdio,
                });
            }
        } else {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".sgy") || lower.ends_with(".segy") {
                items.push(RemoteDiscoveredItem {
                    name,
                    uri: cfg.file_uri(&full),
                    format: RemoteFormatHint::Segy,
                });
            }
        }
    }

    items.sort_by_key(|i| i.name.to_ascii_lowercase());
    if items.is_empty() {
        return Err(format!(
            "No supported datasets (.sgy/.segy or Zarr/MDIO) found in {}",
            cfg.folder_uri()
        ));
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segy::SliceAxis;
    use crate::segy_ooc::SegyOutOfCoreSource;
    use crate::storage::VolumeSource;

    #[test]
    fn parse_sftp_uri_and_folder_uri() {
        let cfg = SftpAuthConfig::parse_sftp_uri("sftp://hpcuser@cluster.example.org:2222/lustre/seismic/f3.sgy").unwrap();
        assert_eq!(cfg.host, "cluster.example.org");
        assert_eq!(cfg.user, "hpcuser");
        assert_eq!(cfg.port, Some(2222));
        assert_eq!(cfg.remote_path, "/lustre/seismic/f3.sgy");

        let folder = SftpAuthConfig {
            host: "viscopuppy-hpc".to_string(),
            remote_path: "lustre/seismic".to_string(),
            ..Default::default()
        };
        assert_eq!(folder.folder_uri(), "sftp://viscopuppy-hpc/lustre/seismic/");
        assert_eq!(
            folder.file_uri("/lustre/seismic/f3.sgy"),
            "sftp://viscopuppy-hpc/lustre/seismic/f3.sgy"
        );
        assert_eq!(
            SftpAuthConfig::extract_remote_path("sftp://viscopuppy-hpc/lustre/seismic/f3.sgy"),
            "/lustre/seismic/f3.sgy"
        );
    }

    #[test]
    fn parse_ssh_config_hosts_skips_wildcards() {
        let dir = std::env::temp_dir().join(format!("vp_ssh_cfg_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg_path = dir.join("config");
        std::fs::write(
            &cfg_path,
            "# Comment line\nHost bastion hpc-login\n  HostName 10.0.0.1\n\nHost *.internal !excluded bastion\n  User alice\n",
        )
        .unwrap();
        let hosts = parse_ssh_config_hosts(Some(&cfg_path));
        assert_eq!(hosts, vec!["bastion", "hpc-login"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "Requires local test-infra vp-test-hpc-node at 127.0.0.1:2224"]
    fn live_sftp_direct_15gb_sparse_segy() {
        let dir = std::env::temp_dir().join(format!("vp_sftp_15gb_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 64 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let cfg = SftpAuthConfig {
            host: "viscopuppy-hpc-direct".to_string(),
            ssh_config_path: "test-infra/ssh/config".to_string(),
            remote_path: "/lustre/seismic".to_string(),
            ..Default::default()
        };
        let session = rt.block_on(SftpSession::connect(&cfg)).unwrap();
        let discovered = rt.block_on(discover_sftp_folder(&session, &cfg)).unwrap();
        let sparse_item = discovered
            .iter()
            .find(|i| i.name == "synth_15gb_sparse.sgy")
            .expect("synth_15gb_sparse.sgy must be discovered in /lustre/seismic");

        let rpath = SftpAuthConfig::extract_remote_path(&sparse_item.uri);
        let bs = Arc::new(
            rt.block_on(SftpByteStore::open(
                session,
                rpath,
                sparse_item.uri.clone(),
                cache.clone(),
                telemetry.clone(),
                rt.handle().clone(),
            ))
            .unwrap(),
        );
        assert!(bs.len() > 15_000_000_000);
        let segy = SegyOutOfCoreSource::open(bs, sparse_item.name.clone(), cache).unwrap();
        let meta = segy.metadata();
        assert_eq!(meta.n_traces, 1606 * 1606);
        assert_eq!(meta.nz, 1500);

        // Deep 64-bit (>7 GiB) random seek+read without downloading the 15 GiB file
        let (_hdr, tr) = segy.read_trace(1_234_567).unwrap();
        assert_eq!(tr.len(), 1500);
        assert!(tr.iter().all(|v| v.is_finite()));
        let dl = telemetry.snapshot().bytes_downloaded;
        assert!(
            dl > 0 && dl < 64 * 1024 * 1024,
            "expected < 64 MiB downloaded for 15 GiB O(1) open + trace seek, got {dl}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "Requires local test-infra vp-test-hpc-bastion (2223) + vp-test-hpc-node"]
    fn live_sftp_proxyjump_discover_and_slice() {
        let dir = std::env::temp_dir().join(format!("vp_sftp_jump_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 64 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let cfg = SftpAuthConfig {
            host: "viscopuppy-hpc".to_string(),
            ssh_config_path: "test-infra/ssh/config".to_string(),
            remote_path: "/lustre/seismic/s3".to_string(),
            ..Default::default()
        };
        let session = rt.block_on(SftpSession::connect(&cfg)).unwrap();
        let discovered = rt.block_on(discover_sftp_folder(&session, &cfg)).unwrap();
        let names: Vec<&str> = discovered.iter().map(|i| i.name.as_str()).collect();
        assert!(names.contains(&"f3.sgy"), "missing f3.sgy in {names:?}");
        assert!(
            names.contains(&"synth_50mb.sgy"),
            "missing synth_50mb.sgy in {names:?}"
        );

        let synth = discovered.iter().find(|i| i.name == "synth_50mb.sgy").unwrap();
        let rpath = SftpAuthConfig::extract_remote_path(&synth.uri);
        let bs = Arc::new(
            rt.block_on(SftpByteStore::open(
                session,
                rpath,
                synth.uri.clone(),
                cache.clone(),
                telemetry.clone(),
                rt.handle().clone(),
            ))
            .unwrap(),
        );
        let segy = SegyOutOfCoreSource::open(bs, synth.name.clone(), cache).unwrap();
        let meta = segy.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz), (100, 100, 1200));

        let sl = segy.read_slice_sync(SliceAxis::Inline, 50, 0.0, 0.0, 0.0).unwrap();
        assert_eq!((sl.cols, sl.rows), (100, 1200));
        assert!(sl.data.iter().any(|&v| v != 0.0 && v.is_finite()));
        let bytes_after_first = telemetry.snapshot().bytes_downloaded;
        assert!(bytes_after_first > 0);

        // Repeat slice with fresh SegyOutOfCoreSource should hit DiskCache for block reads
        let bs2 = segy.read_slice_sync(SliceAxis::Inline, 50, 0.0, 0.0, 0.0).unwrap();
        assert_eq!(bs2.data.len(), sl.data.len());
        assert_eq!(telemetry.snapshot().bytes_downloaded, bytes_after_first);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_ssh_command_line_extracts_flags_and_user_host() {
        let parsed = parse_ssh_command_line(
            "ssh testuser@hpc-login.example.org:/lustre/seismic -p 2222 -J bastion.example.org -i ~/.ssh/id_ed25519 -F test-infra/ssh/config",
        );
        assert_eq!(parsed.host, "hpc-login.example.org");
        assert_eq!(parsed.user, "testuser");
        assert_eq!(parsed.port, Some(2222));
        assert_eq!(parsed.proxy_jump, "bastion.example.org");
        assert_eq!(parsed.identity_file, "~/.ssh/id_ed25519");
        assert_eq!(parsed.ssh_config_path, "test-infra/ssh/config");
        assert_eq!(parsed.remote_path, "/lustre/seismic");

        let from_uri = parse_ssh_command_line("sftp://alice@node1:2200/data/cubes");
        assert_eq!(from_uri.host, "node1");
        assert_eq!(from_uri.user, "alice");
        assert_eq!(from_uri.port, Some(2200));
        assert_eq!(from_uri.remote_path, "/data/cubes");
    }

    #[test]
    fn resolve_ssh_config_handles_spaces_in_path() {
        let dir = std::env::temp_dir().join(format!("vp ssh dir_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg_file = dir.join("ssh config");
        std::fs::write(&cfg_file, "Host hpc-space-test\n  HostName 127.0.0.1\n").unwrap();

        let resolved = resolve_ssh_config_for_cli(&cfg_file.to_string_lossy());
        #[cfg(unix)]
        {
            assert!(!resolved.chars().any(char::is_whitespace), "resolved={resolved}");
            let hosts = parse_ssh_config_hosts(Some(Path::new(&resolved)));
            assert_eq!(hosts, vec!["hpc-space-test".to_string()]);
            let _ = std::fs::remove_file(&resolved);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
