use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use futures::stream::BoxStream;
use futures::StreamExt;
use object_store::aws::AmazonS3Builder;
use object_store::gcp::GoogleCloudStorageBuilder;
use object_store::http::HttpBuilder;
use object_store::path::Path as ObjPath;
use object_store::{
    ClientOptions, CopyOptions, GetOptions, GetRange, GetResult, GetResultPayload, HeaderMap,
    HeaderValue, ListResult, MultipartUpload, ObjectMeta, ObjectStore, ObjectStoreExt,
    PutMultipartOptions, PutOptions, PutPayload, PutResult,
};
use url::Url;

use crate::cache::CacheManager;
use crate::storage::{read_ranges_coalesced, ByteStore, NetworkTelemetry};

const REMOTE_CACHE_BLOCK_SIZE: u64 = 256 * 1024; // 256 KiB
const MAX_COALESCED_BLOCK_FETCH_BYTES: usize = 2 * 1024 * 1024; // 2 MiB
const MAX_DISK_CACHE_OBJECT_BYTES: usize = 32 * 1024 * 1024; // 32 MiB

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RemoteFormatHint {
    #[default]
    Auto,
    Segy,
    ZarrMdio,
}

#[allow(dead_code)]
impl RemoteFormatHint {
    pub const ALL: [RemoteFormatHint; 3] = [
        RemoteFormatHint::Auto,
        RemoteFormatHint::Segy,
        RemoteFormatHint::ZarrMdio,
    ];

    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            RemoteFormatHint::Auto => "Auto",
            RemoteFormatHint::Segy => "SEG-Y",
            RemoteFormatHint::ZarrMdio => "Zarr / MDIO",
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct CloudAuthConfig {
    pub uri: String,
    pub format: RemoteFormatHint,
    pub endpoint: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub service_account_path: String,
    pub allow_http: bool,
    pub skip_signature: bool,
    pub virtual_hosted_style: bool,
}

impl CloudAuthConfig {
    #[allow(dead_code)]
    pub fn resolved_format(&self) -> RemoteFormatHint {
        if self.format != RemoteFormatHint::Auto {
            return self.format;
        }
        let lower = self.uri.trim().to_ascii_lowercase();
        if lower.ends_with(".sgy") || lower.ends_with(".segy") {
            RemoteFormatHint::Segy
        } else {
            RemoteFormatHint::ZarrMdio
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteScheme {
    S3,
    Gcs,
    Http,
    Https,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedRemoteUri {
    pub scheme: RemoteScheme,
    pub bucket_or_origin: String,
    pub object_path: String,
}

pub fn parse_remote_uri(raw: &str) -> Result<ParsedRemoteUri, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Remote URI is empty".to_string());
    }
    let url = Url::parse(trimmed).map_err(|e| format!("Invalid remote URI '{trimmed}': {e}"))?;
    match url.scheme() {
        "s3" | "s3a" => {
            let bucket = url
                .host_str()
                .filter(|h| !h.is_empty())
                .ok_or_else(|| "Missing S3 bucket name in URI".to_string())?
                .to_string();
            let path = url.path().trim_start_matches('/').to_string();
            Ok(ParsedRemoteUri {
                scheme: RemoteScheme::S3,
                bucket_or_origin: bucket,
                object_path: path,
            })
        }
        "gs" | "gcs" => {
            let bucket = url
                .host_str()
                .filter(|h| !h.is_empty())
                .ok_or_else(|| "Missing GCS bucket name in URI".to_string())?
                .to_string();
            let path = url.path().trim_start_matches('/').to_string();
            Ok(ParsedRemoteUri {
                scheme: RemoteScheme::Gcs,
                bucket_or_origin: bucket,
                object_path: path,
            })
        }
        "http" | "https" => {
            let host = url
                .host_str()
                .filter(|h| !h.is_empty())
                .ok_or_else(|| "Missing host in HTTP(S) URI".to_string())?;
            let origin = if let Some(port) = url.port() {
                format!("{}://{host}:{port}", url.scheme())
            } else {
                format!("{}://{host}", url.scheme())
            };
            let path = url.path().trim_start_matches('/').to_string();
            Ok(ParsedRemoteUri {
                scheme: if url.scheme() == "http" {
                    RemoteScheme::Http
                } else {
                    RemoteScheme::Https
                },
                bucket_or_origin: origin,
                object_path: path,
            })
        }
        other => Err(format!(
            "Unsupported remote URI scheme '{other}' (expected s3://, gs://, http://, or https://)"
        )),
    }
}

fn is_ip_or_localhost(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Ipv4(_)) | Some(url::Host::Ipv6(_)) => true,
        Some(url::Host::Domain(d)) => d.eq_ignore_ascii_case("localhost"),
        None => false,
    }
}

fn resolve_s3_endpoint_and_style(ep: &str, bucket: &str, virtual_hosted: bool) -> (Option<String>, bool) {
    let trimmed = ep.trim();
    if trimmed.is_empty() {
        return (None, virtual_hosted);
    }
    match Url::parse(trimmed) {
        Ok(mut parsed_ep) => {
            if is_ip_or_localhost(&parsed_ep) {
                return (
                    Some(parsed_ep.as_str().trim_end_matches('/').to_string()),
                    false,
                );
            }
            if virtual_hosted {
                if let Some(url::Host::Domain(d)) = parsed_ep.host() {
                    let prefix = format!("{}.", bucket.to_ascii_lowercase());
                    if !d.to_ascii_lowercase().starts_with(&prefix) {
                        let new_host = format!("{bucket}.{d}");
                        let _ = parsed_ep.set_host(Some(&new_host));
                    }
                }
            }
            (
                Some(parsed_ep.as_str().trim_end_matches('/').to_string()),
                virtual_hosted,
            )
        }
        Err(_) => (Some(trimmed.trim_end_matches('/').to_string()), virtual_hosted),
    }
}

pub fn build_object_store(
    cfg: &CloudAuthConfig,
) -> Result<(Arc<dyn ObjectStore>, ObjPath, &'static str), String> {
    let parsed = parse_remote_uri(&cfg.uri)?;
    let obj_path = ObjPath::from(parsed.object_path.as_str());

    match parsed.scheme {
        RemoteScheme::S3 => {
            let mut builder = AmazonS3Builder::from_env().with_bucket_name(&parsed.bucket_or_origin);
            let ep = cfg.endpoint.trim();
            let mut allow_http = cfg.allow_http;
            let (resolved_ep, effective_virtual_hosted) =
                resolve_s3_endpoint_and_style(ep, &parsed.bucket_or_origin, cfg.virtual_hosted_style);
            if let Some(ref endpoint_url) = resolved_ep {
                builder = builder.with_endpoint(endpoint_url);
                if endpoint_url.starts_with("http://") {
                    allow_http = true;
                }
            }
            let region = cfg.region.trim();
            if !region.is_empty() {
                builder = builder.with_region(region);
            } else if ep.contains("yandexcloud.net") {
                builder = builder.with_region("ru-central1");
            } else if std::env::var("AWS_REGION").is_err()
                && std::env::var("AWS_DEFAULT_REGION").is_err()
            {
                builder = builder.with_region("us-east-1");
            }
            let has_explicit_creds =
                !cfg.access_key_id.trim().is_empty() && !cfg.secret_access_key.trim().is_empty();
            if !cfg.access_key_id.trim().is_empty() {
                builder = builder.with_access_key_id(cfg.access_key_id.trim());
            }
            if !cfg.secret_access_key.trim().is_empty() {
                builder = builder.with_secret_access_key(cfg.secret_access_key.trim());
            }
            if allow_http {
                builder = builder.with_allow_http(true);
            }
            builder = builder.with_skip_signature(cfg.skip_signature && !has_explicit_creds);
            builder = builder.with_virtual_hosted_style_request(effective_virtual_hosted);
            let store = builder
                .build()
                .map_err(|e| format!("Failed to initialize S3 store: {e}"))?;
            let label = if ep.contains("yandexcloud.net") {
                "Yandex S3"
            } else {
                "S3"
            };
            Ok((Arc::new(store), obj_path, label))
        }
        RemoteScheme::Gcs => {
            let mut builder =
                GoogleCloudStorageBuilder::from_env().with_bucket_name(&parsed.bucket_or_origin);
            let env_emul = std::env::var("STORAGE_EMULATOR_HOST").ok();
            let custom_ep = if !cfg.endpoint.trim().is_empty() {
                Some(cfg.endpoint.trim().to_string())
            } else {
                env_emul.filter(|s| !s.trim().is_empty())
            };
            if let Some(ep) = custom_ep {
                let ep_clean = ep.trim_end_matches('/');
                let mut opts = ClientOptions::new();
                if cfg.allow_http || ep_clean.starts_with("http://") {
                    opts = opts.with_allow_http(true);
                }
                if Url::parse(ep_clean)
                    .ok()
                    .is_some_and(|u| is_ip_or_localhost(&u))
                {
                    let mut headers = HeaderMap::new();
                    headers.insert("host", HeaderValue::from_static("storage.googleapis.com"));
                    opts = opts.with_default_headers(headers);
                }
                builder = builder
                    .with_base_url(ep_clean)
                    .with_client_options(opts)
                    .with_skip_signature(true);
            } else {
                let has_sa = !cfg.service_account_path.trim().is_empty();
                if has_sa {
                    builder = builder.with_service_account_path(cfg.service_account_path.trim());
                }
                builder = builder.with_skip_signature(cfg.skip_signature && !has_sa);
                if cfg.allow_http {
                    builder = builder.with_client_options(ClientOptions::new().with_allow_http(true));
                }
            }
            let store = builder
                .build()
                .map_err(|e| format!("Failed to initialize GCS store: {e}"))?;
            Ok((Arc::new(store), obj_path, "GCS"))
        }
        RemoteScheme::Http | RemoteScheme::Https => {
            let mut opts = ClientOptions::new();
            if parsed.scheme == RemoteScheme::Http || cfg.allow_http {
                opts = opts.with_allow_http(true);
            }
            let store = HttpBuilder::new()
                .with_url(&parsed.bucket_or_origin)
                .with_client_options(opts)
                .build()
                .map_err(|e| format!("Failed to initialize HTTP store: {e}"))?;
            Ok((Arc::new(store), obj_path, "HTTP"))
        }
    }
}

pub struct ObjectStoreByteStore {
    store: Arc<dyn ObjectStore>,
    path: ObjPath,
    uri: String,
    len: u64,
    mtime_secs: u64,
    backend_label: &'static str,
    cache: Arc<CacheManager>,
    telemetry: Arc<NetworkTelemetry>,
    rt_handle: tokio::runtime::Handle,
}

impl ObjectStoreByteStore {
    pub async fn open(
        store: Arc<dyn ObjectStore>,
        path: ObjPath,
        uri: String,
        backend_label: &'static str,
        cache: Arc<CacheManager>,
        telemetry: Arc<NetworkTelemetry>,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        telemetry.begin_request();
        let head_res = store.head(&path).await;
        telemetry.end_request(0);
        let meta = head_res.map_err(|e| format!("HEAD failed for {uri}: {e}"))?;
        let mtime_secs = meta.last_modified.timestamp().max(0) as u64;
        Ok(Self {
            store,
            path,
            uri,
            len: meta.size,
            mtime_secs,
            backend_label,
            cache,
            telemetry,
            rt_handle,
        })
    }

    fn block_cache_key(&self, block_idx: u64) -> String {
        format!(
            "objblk:{}:{}:{}:{block_idx}",
            self.uri, self.len, self.mtime_secs
        )
    }

    fn run_sync<T, F>(&self, fut: F) -> T
    where
        F: std::future::Future<Output = T>,
    {
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| self.rt_handle.block_on(fut))
        } else {
            self.rt_handle.block_on(fut)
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
                "Remote read out of bounds: offset={offset} len={len} file_len={}",
                self.len
            ));
        }

        // Large contiguous fetch (e.g., wide Inline slice > 2 MiB): direct range read + object cache if small enough
        if len > MAX_COALESCED_BLOCK_FETCH_BYTES {
            let range_key = format!(
                "objrng:{}:{}:{}:{offset}:{len}",
                self.uri, self.len, self.mtime_secs
            );
            if let Some(cached) = self.cache.disk.read_chunk(&range_key) {
                if cached.len() == len {
                    return Ok(cached);
                }
            }
            self.telemetry.begin_request();
            let res = self.store.get_range(&self.path, offset..end).await;
            let bytes = match res {
                Ok(b) => {
                    self.telemetry.end_request(b.len() as u64);
                    b
                }
                Err(e) => {
                    self.telemetry.end_request(0);
                    return Err(format!("Remote range read failed ({}): {e}", self.uri));
                }
            };
            let v = bytes.to_vec();
            if v.len() <= MAX_DISK_CACHE_OBJECT_BYTES {
                let _ = self.cache.disk.write_chunk(&range_key, &v);
            }
            return Ok(v);
        }

        // Block-aligned Disk LRU path (256 KiB blocks)
        let first_blk = offset / REMOTE_CACHE_BLOCK_SIZE;
        let last_blk = (end - 1) / REMOTE_CACHE_BLOCK_SIZE;
        let num_blks = (last_blk - first_blk + 1) as usize;
        let mut block_bufs: Vec<Option<Vec<u8>>> = vec![None; num_blks];
        let mut missing_ranges: Vec<(usize, Range<u64>)> = Vec::new();

        for (bi, slot) in block_bufs.iter_mut().enumerate() {
            let blk_idx = first_blk + bi as u64;
            let key = self.block_cache_key(blk_idx);
            let blk_start = blk_idx * REMOTE_CACHE_BLOCK_SIZE;
            let blk_end = (blk_start + REMOTE_CACHE_BLOCK_SIZE).min(self.len);
            let expected_len = (blk_end - blk_start) as usize;
            if let Some(cached) = self.cache.disk.read_chunk(&key) {
                if cached.len() == expected_len {
                    *slot = Some(cached);
                    continue;
                }
            }
            missing_ranges.push((bi, blk_start..blk_end));
        }

        if !missing_ranges.is_empty() {
            let fetch_ranges: Vec<Range<u64>> =
                missing_ranges.iter().map(|(_, r)| r.clone()).collect();
            self.telemetry.begin_request();
            let fetched = match self.store.get_ranges(&self.path, &fetch_ranges).await {
                Ok(v) => {
                    let total_b: u64 = v.iter().map(|b| b.len() as u64).sum();
                    self.telemetry.end_request(total_b);
                    v
                }
                Err(e) => {
                    self.telemetry.end_request(0);
                    return Err(format!("Remote block fetch failed ({}): {e}", self.uri));
                }
            };

            for ((bi, _), bytes) in missing_ranges.into_iter().zip(fetched) {
                let blk_idx = first_blk + bi as u64;
                let key = self.block_cache_key(blk_idx);
                let v = bytes.to_vec();
                let _ = self.cache.disk.write_chunk(&key, &v);
                block_bufs[bi] = Some(v);
            }
        }

        let mut out = Vec::with_capacity(len);
        for (bi, maybe_blk) in block_bufs.into_iter().enumerate() {
            let blk = maybe_blk.ok_or_else(|| "Missing block after fetch".to_string())?;
            let blk_start = (first_blk + bi as u64) * REMOTE_CACHE_BLOCK_SIZE;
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
        // Coalesce nearby ranges first, then satisfy each coalesced span through block-cached reads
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

        // Group into coalesced spans up to 1 MiB with max gap 64 KiB
        let max_gap = 64 * 1024u64;
        let max_span = 1024 * 1024usize;
        let mut coalesced: Vec<(u64, usize, usize, usize)> = Vec::new();
        let mut gs = 0usize;
        while gs < indexed.len() {
            let base = indexed[gs].1;
            let mut end_off = base.saturating_add(indexed[gs].2 as u64);
            let mut ge = gs + 1;
            while ge < indexed.len() {
                let (_, noff, nlen) = indexed[ge];
                let nend = noff.saturating_add(nlen as u64);
                let mend = end_off.max(nend);
                if noff <= end_off.saturating_add(max_gap)
                    && mend.saturating_sub(base) <= max_span as u64
                {
                    end_off = mend;
                    ge += 1;
                } else {
                    break;
                }
            }
            coalesced.push((base, (end_off - base) as usize, gs, ge));
            gs = ge;
        }

        // Map all needed blocks across coalesced spans to avoid duplicate S3/GCS calls
        let mut needed_blocks: HashMap<u64, Option<Vec<u8>>> = HashMap::new();
        let mut direct_spans: HashMap<usize, Vec<u8>> = HashMap::new();
        for (ci, &(base, span, _, _)) in coalesced.iter().enumerate() {
            if span > MAX_COALESCED_BLOCK_FETCH_BYTES {
                let buf = self.read_range_async(base, span).await?;
                direct_spans.insert(ci, buf);
            } else if span > 0 {
                let fb = base / REMOTE_CACHE_BLOCK_SIZE;
                let lb = (base + span as u64 - 1) / REMOTE_CACHE_BLOCK_SIZE;
                for blk in fb..=lb {
                    needed_blocks.entry(blk).or_insert(None);
                }
            }
        }

        if !needed_blocks.is_empty() {
            let mut missing_blks: Vec<(u64, Range<u64>)> = Vec::new();
            for (&blk_idx, slot) in &mut needed_blocks {
                let key = self.block_cache_key(blk_idx);
                let blk_start = blk_idx * REMOTE_CACHE_BLOCK_SIZE;
                let blk_end = (blk_start + REMOTE_CACHE_BLOCK_SIZE).min(self.len);
                let expected = (blk_end - blk_start) as usize;
                if let Some(cached) = self.cache.disk.read_chunk(&key) {
                    if cached.len() == expected {
                        *slot = Some(cached);
                        continue;
                    }
                }
                missing_blks.push((blk_idx, blk_start..blk_end));
            }
            missing_blks.sort_unstable_by_key(|(b, _)| *b);

            if !missing_blks.is_empty() {
                let req_ranges: Vec<Range<u64>> =
                    missing_blks.iter().map(|(_, r)| r.clone()).collect();
                self.telemetry.begin_request();
                let fetched = match self.store.get_ranges(&self.path, &req_ranges).await {
                    Ok(v) => {
                        let total_b: u64 = v.iter().map(|b| b.len() as u64).sum();
                        self.telemetry.end_request(total_b);
                        v
                    }
                    Err(e) => {
                        self.telemetry.end_request(0);
                        return Err(format!("Remote batch fetch failed ({}): {e}", self.uri));
                    }
                };
                for ((blk_idx, _), bytes) in missing_blks.into_iter().zip(fetched) {
                    let key = self.block_cache_key(blk_idx);
                    let v = bytes.to_vec();
                    let _ = self.cache.disk.write_chunk(&key, &v);
                    needed_blocks.insert(blk_idx, Some(v));
                }
            }
        }

        for (ci, &(base, span, g_start, g_end)) in coalesced.iter().enumerate() {
            if let Some(span_buf) = direct_spans.get(&ci) {
                for &(orig_i, off, len) in &indexed[g_start..g_end] {
                    let rel = (off - base) as usize;
                    out[orig_i] = span_buf[rel..rel + len].to_vec();
                }
            } else {
                let span_end = base + span as u64;
                for &(orig_i, off, len) in &indexed[g_start..g_end] {
                    let end = off + len as u64;
                    let fb = off / REMOTE_CACHE_BLOCK_SIZE;
                    let lb = (end - 1) / REMOTE_CACHE_BLOCK_SIZE;
                    let mut buf = Vec::with_capacity(len);
                    for blk_idx in fb..=lb {
                        let blk = needed_blocks
                            .get(&blk_idx)
                            .and_then(|o| o.as_ref())
                            .ok_or_else(|| "Missing block in coalesced assembly".to_string())?;
                        let blk_start = blk_idx * REMOTE_CACHE_BLOCK_SIZE;
                        let blk_end = (blk_start + blk.len() as u64).min(span_end.max(end));
                        let cs = off.max(blk_start);
                        let ce = end.min(blk_end);
                        let rs = (cs - blk_start) as usize;
                        let re = (ce - blk_start) as usize;
                        buf.extend_from_slice(&blk[rs..re]);
                    }
                    out[orig_i] = buf;
                }
            }
        }

        Ok(out)
    }
}

#[async_trait]
impl ByteStore for ObjectStoreByteStore {
    fn uri(&self) -> &str {
        &self.uri
    }

    fn len(&self) -> u64 {
        self.len
    }

    fn is_remote(&self) -> bool {
        true
    }

    fn backend_label(&self) -> &'static str {
        self.backend_label
    }

    fn mtime_secs(&self) -> u64 {
        self.mtime_secs
    }

    fn read_range_sync(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        self.run_sync(self.read_range_async(offset, len))
    }

    fn read_ranges_sync(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        // Keep coalescing helper available for explicit sync callers; use async block-cached path
        let _ = read_ranges_coalesced::<fn(u64, usize) -> Result<Vec<u8>, String>>;
        self.run_sync(self.read_ranges_async(ranges))
    }

    async fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        self.read_range_async(offset, len).await
    }

    async fn read_ranges(&self, ranges: &[(u64, usize)]) -> Result<Vec<Vec<u8>>, String> {
        self.read_ranges_async(ranges).await
    }
}

/// Caching + telemetry wrapper around any `object_store::ObjectStore` for `zarrs_object_store`.
#[derive(Clone)]
pub struct CachedObjectStore {
    inner: Arc<dyn ObjectStore>,
    root_uri: String,
    cache: Arc<CacheManager>,
    telemetry: Arc<NetworkTelemetry>,
    head_sizes: Arc<std::sync::Mutex<HashMap<String, ObjectMeta>>>,
}

impl CachedObjectStore {
    pub fn new(
        inner: Arc<dyn ObjectStore>,
        root_uri: String,
        cache: Arc<CacheManager>,
        telemetry: Arc<NetworkTelemetry>,
    ) -> Self {
        Self {
            inner,
            root_uri,
            cache,
            telemetry,
            head_sizes: Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    fn object_cache_key(&self, location: &ObjPath) -> String {
        format!("zobj:{}:{}", self.root_uri, location.as_ref())
    }

    fn range_cache_key(&self, location: &ObjPath, r: &Range<u64>) -> String {
        format!(
            "zrng:{}:{}:{}-{}",
            self.root_uri,
            location.as_ref(),
            r.start,
            r.end
        )
    }

    fn cached_get_result(location: &ObjPath, range: Range<u64>, data: Vec<u8>) -> GetResult {
        let len = data.len() as u64;
        let meta = ObjectMeta {
            location: location.clone(),
            last_modified: Default::default(),
            size: range.start.saturating_add(len),
            e_tag: None,
            version: None,
        };
        let payload = GetResultPayload::Stream(
            futures::stream::once(async move { Ok(Bytes::from(data)) }).boxed(),
        );
        GetResult {
            payload,
            meta,
            range,
            attributes: Default::default(),
            extensions: Default::default(),
        }
    }

    async fn fetch_and_cache_get(
        &self,
        location: &ObjPath,
        options: GetOptions,
        cache_key: &str,
        save_head: bool,
    ) -> object_store::Result<GetResult> {
        self.telemetry.begin_request();
        let res = self.inner.get_opts(location, options).await;
        let got = match res {
            Ok(g) => g,
            Err(e) => {
                self.telemetry.end_request(0);
                return Err(e);
            }
        };
        let meta = got.meta.clone();
        let range = got.range.clone();
        let attributes = got.attributes.clone();
        let extensions = got.extensions.clone();
        let bytes = match got.bytes().await {
            Ok(b) => {
                self.telemetry.end_request(b.len() as u64);
                b
            }
            Err(e) => {
                self.telemetry.end_request(0);
                return Err(e);
            }
        };
        if save_head {
            self.head_sizes
                .lock()
                .unwrap()
                .insert(cache_key.to_string(), meta.clone());
        }
        if bytes.len() <= MAX_DISK_CACHE_OBJECT_BYTES {
            let _ = self.cache.disk.write_chunk(cache_key, bytes.as_ref());
        }
        let payload = GetResultPayload::Stream(
            futures::stream::once(async move { Ok(bytes) }).boxed(),
        );
        Ok(GetResult {
            payload,
            meta,
            range,
            attributes,
            extensions,
        })
    }
}

impl fmt::Debug for CachedObjectStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CachedObjectStore({})", self.root_uri)
    }
}

impl fmt::Display for CachedObjectStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CachedObjectStore({})", self.root_uri)
    }
}

#[async_trait]
impl ObjectStore for CachedObjectStore {
    async fn put_opts(
        &self,
        location: &ObjPath,
        payload: PutPayload,
        opts: PutOptions,
    ) -> object_store::Result<PutResult> {
        self.inner.put_opts(location, payload, opts).await
    }

    async fn put_multipart_opts(
        &self,
        location: &ObjPath,
        opts: PutMultipartOptions,
    ) -> object_store::Result<Box<dyn MultipartUpload>> {
        self.inner.put_multipart_opts(location, opts).await
    }

    async fn get_opts(
        &self,
        location: &ObjPath,
        options: GetOptions,
    ) -> object_store::Result<GetResult> {
        let base_no_cond = options.if_match.is_none()
            && options.if_none_match.is_none()
            && options.if_modified_since.is_none()
            && options.if_unmodified_since.is_none()
            && options.version.is_none();

        let is_head_only = options.head && options.range.is_none() && base_no_cond;
        if is_head_only {
            let ckey = self.object_cache_key(location);
            if let Some(meta) = self.head_sizes.lock().unwrap().get(&ckey).cloned() {
                return Ok(GetResult {
                    payload: GetResultPayload::Stream(futures::stream::empty().boxed()),
                    meta,
                    range: 0..0,
                    attributes: Default::default(),
                    extensions: Default::default(),
                });
            }
            self.telemetry.begin_request();
            match self.inner.get_opts(location, options).await {
                Ok(got) => {
                    self.telemetry.end_request(0);
                    self.head_sizes
                        .lock()
                        .unwrap()
                        .insert(ckey, got.meta.clone());
                    return Ok(got);
                }
                Err(e) => {
                    self.telemetry.end_request(0);
                    return Err(e);
                }
            }
        }

        let no_conditionals = !options.head && base_no_cond;
        let can_cache_full = options.range.is_none() && no_conditionals;

        if can_cache_full {
            let ckey = self.object_cache_key(location);
            if let Some(cached) = self.cache.disk.read_chunk(&ckey) {
                let len = cached.len() as u64;
                return Ok(Self::cached_get_result(location, 0..len, cached));
            }
            return self
                .fetch_and_cache_get(location, options, &ckey, true)
                .await;
        }

        if no_conditionals {
            if let Some(GetRange::Bounded(ref r)) = options.range {
                let ckey = self.object_cache_key(location);
                if let Some(full) = self.cache.disk.read_chunk(&ckey) {
                    let s = (r.start as usize).min(full.len());
                    let e = (r.end as usize).min(full.len());
                    if s <= e {
                        return Ok(Self::cached_get_result(
                            location,
                            r.clone(),
                            full[s..e].to_vec(),
                        ));
                    }
                }
                let rkey = self.range_cache_key(location, r);
                if let Some(cached) = self.cache.disk.read_chunk(&rkey) {
                    return Ok(Self::cached_get_result(location, r.clone(), cached));
                }
                return self
                    .fetch_and_cache_get(location, options, &rkey, false)
                    .await;
            }
        }

        let is_head = options.head;
        self.telemetry.begin_request();
        match self.inner.get_opts(location, options).await {
            Ok(got) => {
                let est = if is_head {
                    0
                } else {
                    got.range.end.saturating_sub(got.range.start)
                };
                self.telemetry.end_request(est);
                Ok(got)
            }
            Err(e) => {
                self.telemetry.end_request(0);
                Err(e)
            }
        }
    }

    async fn get_ranges(
        &self,
        location: &ObjPath,
        ranges: &[Range<u64>],
    ) -> object_store::Result<Vec<Bytes>> {
        if ranges.is_empty() {
            return Ok(Vec::new());
        }
        let ckey = self.object_cache_key(location);
        if let Some(full) = self.cache.disk.read_chunk(&ckey) {
            let out = ranges
                .iter()
                .map(|r| {
                    let s = (r.start as usize).min(full.len());
                    let e = (r.end as usize).min(full.len());
                    Bytes::copy_from_slice(&full[s..e])
                })
                .collect();
            return Ok(out);
        }

        let mut out: Vec<Option<Bytes>> = vec![None; ranges.len()];
        let mut missing_idx = Vec::new();
        let mut missing_ranges = Vec::new();
        for (i, r) in ranges.iter().enumerate() {
            let rkey = self.range_cache_key(location, r);
            if let Some(cached) = self.cache.disk.read_chunk(&rkey) {
                out[i] = Some(Bytes::from(cached));
            } else {
                missing_idx.push(i);
                missing_ranges.push(r.clone());
            }
        }
        if missing_ranges.is_empty() {
            return Ok(out.into_iter().map(|o| o.unwrap_or_default()).collect());
        }

        self.telemetry.begin_request();
        match self.inner.get_ranges(location, &missing_ranges).await {
            Ok(v) => {
                let total: u64 = v.iter().map(|b| b.len() as u64).sum();
                self.telemetry.end_request(total);
                for (orig_i, bytes) in missing_idx.into_iter().zip(v) {
                    if bytes.len() <= MAX_DISK_CACHE_OBJECT_BYTES {
                        let rkey = self.range_cache_key(location, &ranges[orig_i]);
                        let _ = self.cache.disk.write_chunk(&rkey, bytes.as_ref());
                    }
                    out[orig_i] = Some(bytes);
                }
                Ok(out.into_iter().map(|o| o.unwrap_or_default()).collect())
            }
            Err(e) => {
                self.telemetry.end_request(0);
                Err(e)
            }
        }
    }

    fn delete_stream(
        &self,
        locations: BoxStream<'static, object_store::Result<ObjPath>>,
    ) -> BoxStream<'static, object_store::Result<ObjPath>> {
        self.inner.delete_stream(locations)
    }

    fn list(&self, prefix: Option<&ObjPath>) -> BoxStream<'static, object_store::Result<ObjectMeta>> {
        self.inner.list(prefix)
    }

    async fn list_with_delimiter(&self, prefix: Option<&ObjPath>) -> object_store::Result<ListResult> {
        self.inner.list_with_delimiter(prefix).await
    }

    async fn copy_opts(
        &self,
        from: &ObjPath,
        to: &ObjPath,
        options: CopyOptions,
    ) -> object_store::Result<()> {
        self.inner.copy_opts(from, to, options).await
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteDiscoveredItem {
    pub name: String,
    pub uri: String,
    pub format: RemoteFormatHint,
}

fn build_child_uri(parsed: &ParsedRemoteUri, child_key: &str, is_dir: bool) -> String {
    let trimmed = child_key.trim_matches('/');
    let suffix = if is_dir && !trimmed.is_empty() { "/" } else { "" };
    match parsed.scheme {
        RemoteScheme::S3 => {
            if trimmed.is_empty() {
                format!("s3://{}/", parsed.bucket_or_origin)
            } else {
                format!("s3://{}/{trimmed}{suffix}", parsed.bucket_or_origin)
            }
        }
        RemoteScheme::Gcs => {
            if trimmed.is_empty() {
                format!("gs://{}/", parsed.bucket_or_origin)
            } else {
                format!("gs://{}/{trimmed}{suffix}", parsed.bucket_or_origin)
            }
        }
        RemoteScheme::Http | RemoteScheme::Https => {
            let base = parsed.bucket_or_origin.trim_end_matches('/');
            if trimmed.is_empty() {
                format!("{base}/")
            } else {
                format!("{base}/{trimmed}{suffix}")
            }
        }
    }
}

async fn has_zarr_marker(store: &dyn ObjectStore, prefix: &str) -> bool {
    let clean = prefix.trim_matches('/');
    for marker in ["zarr.json", ".zgroup", ".zarray"] {
        let key = if clean.is_empty() {
            marker.to_string()
        } else {
            format!("{clean}/{marker}")
        };
        let p = ObjPath::from(key.as_str());
        if store.head(&p).await.is_ok() {
            return true;
        }
    }
    false
}

pub async fn discover_remote_folder_in_store(
    store: &dyn ObjectStore,
    parsed: &ParsedRemoteUri,
) -> Result<Vec<RemoteDiscoveredItem>, String> {
    let prefix = parsed.object_path.trim_matches('/').to_string();

    // If the opened remote folder itself is a Zarr/MDIO root, return it directly.
    if has_zarr_marker(store, &prefix).await {
        let name = prefix
            .split('/')
            .rfind(|s| !s.is_empty())
            .unwrap_or(&parsed.bucket_or_origin)
            .to_string();
        return Ok(vec![RemoteDiscoveredItem {
            name,
            uri: build_child_uri(parsed, &prefix, true),
            format: RemoteFormatHint::ZarrMdio,
        }]);
    }

    let list_prefix = if prefix.is_empty() {
        None
    } else {
        Some(ObjPath::from(prefix.as_str()))
    };
    let listed = store
        .list_with_delimiter(list_prefix.as_ref())
        .await
        .map_err(|e| format!("Failed to list remote folder: {e}"))?;

    let mut items = Vec::new();
    for obj in listed.objects {
        let key = obj.location.as_ref();
        let lower = key.to_ascii_lowercase();
        if lower.ends_with(".sgy") || lower.ends_with(".segy") {
            let name = obj
                .location
                .filename()
                .map(|s| s.to_string())
                .unwrap_or_else(|| key.to_string());
            items.push(RemoteDiscoveredItem {
                name,
                uri: build_child_uri(parsed, key, false),
                format: RemoteFormatHint::Segy,
            });
        }
    }

    for sub in listed.common_prefixes {
        let sub_str = sub.as_ref().trim_matches('/').to_string();
        if sub_str.is_empty() {
            continue;
        }
        if has_zarr_marker(store, &sub_str).await {
            let name = sub_str
                .rsplit('/')
                .next()
                .unwrap_or(&sub_str)
                .to_string();
            items.push(RemoteDiscoveredItem {
                name,
                uri: build_child_uri(parsed, &sub_str, true),
                format: RemoteFormatHint::ZarrMdio,
            });
        }
    }

    items.sort_by_key(|a| a.name.to_ascii_lowercase());
    if items.is_empty() {
        return Err(format!(
            "No supported datasets (.sgy/.segy or Zarr/MDIO) found in {}",
            build_child_uri(parsed, &prefix, true)
        ));
    }
    Ok(items)
}

pub async fn discover_remote_folder(cfg: &CloudAuthConfig) -> Result<Vec<RemoteDiscoveredItem>, String> {
    let parsed = parse_remote_uri(&cfg.uri)?;
    let (store, _, _) = build_object_store(cfg)?;
    discover_remote_folder_in_store(store.as_ref(), &parsed).await
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteBrowserEntry {
    pub name: String,
    pub uri: String,
    pub is_dir: bool,
    pub size_bytes: Option<u64>,
    pub format: Option<RemoteFormatHint>,
}

pub async fn browse_remote_dir(cfg: &CloudAuthConfig) -> Result<Vec<RemoteBrowserEntry>, String> {
    let parsed = parse_remote_uri(&cfg.uri)?;
    let (store, _, _) = build_object_store(cfg)?;
    let prefix = parsed.object_path.trim_matches('/').to_string();
    let list_prefix = if prefix.is_empty() {
        None
    } else {
        Some(ObjPath::from(prefix.as_str()))
    };
    let listed = store
        .list_with_delimiter(list_prefix.as_ref())
        .await
        .map_err(|e| format!("Failed to browse remote folder: {e}"))?;

    let mut dirs: Vec<RemoteBrowserEntry> = futures::stream::iter(listed.common_prefixes.into_iter().filter_map(|sub| {
        let sub_str = sub.as_ref().trim_matches('/').to_string();
        if sub_str.is_empty() {
            return None;
        }
        Some(sub_str)
    }))
    .map(|sub_str| {
        let store_ref = store.as_ref();
        let parsed_ref = &parsed;
        async move {
            let is_zarr = has_zarr_marker(store_ref, &sub_str).await;
            let name = sub_str.rsplit('/').next().unwrap_or(&sub_str).to_string();
            RemoteBrowserEntry {
                name,
                uri: build_child_uri(parsed_ref, &sub_str, true),
                is_dir: true,
                size_bytes: None,
                format: if is_zarr {
                    Some(RemoteFormatHint::ZarrMdio)
                } else {
                    None
                },
            }
        }
    })
    .buffer_unordered(8)
    .collect()
    .await;

    let mut files = Vec::new();
    for obj in listed.objects {
        let key = obj.location.as_ref();
        let lower = key.to_ascii_lowercase();
        let fmt = if lower.ends_with(".sgy") || lower.ends_with(".segy") {
            Some(RemoteFormatHint::Segy)
        } else {
            None
        };
        let name = obj
            .location
            .filename()
            .map(|s| s.to_string())
            .unwrap_or_else(|| key.to_string());
        if fmt.is_some() {
            files.push(RemoteBrowserEntry {
                name,
                uri: build_child_uri(&parsed, key, false),
                is_dir: false,
                size_bytes: Some(obj.size),
                format: fmt,
            });
        }
    }

    dirs.sort_by_key(|e| e.name.to_ascii_lowercase());
    files.sort_by_key(|e| e.name.to_ascii_lowercase());
    dirs.extend(files);
    Ok(dirs)
}

#[cfg(test)]
impl CloudAuthConfig {
    pub fn preset_yandex() -> Self {
        Self {
            uri: "s3://my-bucket/seismic-folder/".to_string(),
            format: RemoteFormatHint::Auto,
            endpoint: "https://storage.yandexcloud.net".to_string(),
            region: "ru-central1".to_string(),
            ..Default::default()
        }
    }

    pub fn preset_local_seaweedfs() -> Self {
        Self {
            uri: "s3://seismic-test/".to_string(),
            format: RemoteFormatHint::Auto,
            endpoint: "http://127.0.0.1:9000".to_string(),
            region: "us-east-1".to_string(),
            access_key_id: "minioadmin".to_string(),
            secret_access_key: "minioadmin".to_string(),
            allow_http: true,
            virtual_hosted_style: false,
            ..Default::default()
        }
    }

    pub fn preset_local_fake_gcs() -> Self {
        Self {
            uri: "gs://seismic-gcs-test/".to_string(),
            format: RemoteFormatHint::Auto,
            endpoint: "http://127.0.0.1:4443".to_string(),
            allow_http: true,
            skip_signature: true,
            ..Default::default()
        }
    }

    pub fn preset_poseidon_mdio() -> Self {
        Self {
            uri: "s3://tgs-opendata-poseidon/full_stack_agc.mdio/".to_string(),
            format: RemoteFormatHint::ZarrMdio,
            region: "us-west-2".to_string(),
            skip_signature: true,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use object_store::memory::InMemory;

    #[test]
    fn parse_remote_uris_for_s3_gcs_and_http() {
        let s3 = parse_remote_uri("s3://seismic-test/dir/cube.sgy").unwrap();
        assert_eq!(s3.scheme, RemoteScheme::S3);
        assert_eq!(s3.bucket_or_origin, "seismic-test");
        assert_eq!(s3.object_path, "dir/cube.sgy");

        let gs = parse_remote_uri("gs://seismic-gcs-test/f3.sgy").unwrap();
        assert_eq!(gs.scheme, RemoteScheme::Gcs);
        assert_eq!(gs.bucket_or_origin, "seismic-gcs-test");
        assert_eq!(gs.object_path, "f3.sgy");

        let http = parse_remote_uri("https://tgs-opendata-poseidon.s3.amazonaws.com/full_stack_agc.mdio/").unwrap();
        assert_eq!(http.scheme, RemoteScheme::Https);
        assert_eq!(
            http.bucket_or_origin,
            "https://tgs-opendata-poseidon.s3.amazonaws.com"
        );
        assert_eq!(http.object_path, "full_stack_agc.mdio/");
    }

    #[test]
    fn yandex_and_format_auto_detection() {
        let mut cfg = CloudAuthConfig::preset_yandex();
        assert_eq!(cfg.region, "ru-central1");
        assert_eq!(cfg.resolved_format(), RemoteFormatHint::ZarrMdio);
        cfg.uri = "s3://my-bucket/cube.sgy".to_string();
        assert_eq!(cfg.resolved_format(), RemoteFormatHint::Segy);
        cfg.uri = "s3://bucket/model.mdio/".to_string();
        assert_eq!(cfg.resolved_format(), RemoteFormatHint::ZarrMdio);
        let (_, _, label) = build_object_store(&cfg).unwrap();
        assert_eq!(label, "Yandex S3");
    }

    #[test]
    fn discover_remote_folder_finds_segy_and_zarr_and_skips_unknown() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let mem = Arc::new(InMemory::new());
        rt.block_on(async {
            mem.put(&ObjPath::from("proj/f3.sgy"), Bytes::from_static(b"segy").into())
                .await
                .unwrap();
            mem.put(
                &ObjPath::from("proj/index.html"),
                Bytes::from_static(b"<html/>").into(),
            )
            .await
            .unwrap();
            mem.put(
                &ObjPath::from("proj/cube.mdio/.zgroup"),
                Bytes::from_static(b"{}").into(),
            )
            .await
            .unwrap();
            mem.put(
                &ObjPath::from("proj/vel.zarr/zarr.json"),
                Bytes::from_static(b"{}").into(),
            )
            .await
            .unwrap();
            mem.put(
                &ObjPath::from("proj/other_dir/readme.txt"),
                Bytes::from_static(b"hi").into(),
            )
            .await
            .unwrap();
        });

        let parsed = parse_remote_uri("s3://test-bucket/proj/").unwrap();
        let items = rt
            .block_on(discover_remote_folder_in_store(mem.as_ref(), &parsed))
            .unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "cube.mdio");
        assert_eq!(items[0].format, RemoteFormatHint::ZarrMdio);
        assert_eq!(items[0].uri, "s3://test-bucket/proj/cube.mdio/");
        assert_eq!(items[1].name, "f3.sgy");
        assert_eq!(items[1].format, RemoteFormatHint::Segy);
        assert_eq!(items[1].uri, "s3://test-bucket/proj/f3.sgy");
        assert_eq!(items[2].name, "vel.zarr");
        assert_eq!(items[2].format, RemoteFormatHint::ZarrMdio);
        assert_eq!(items[2].uri, "s3://test-bucket/proj/vel.zarr/");
    }

    #[test]
    fn object_store_byte_store_caches_blocks_and_tracks_telemetry() {
        let dir = std::env::temp_dir().join(format!("vp_cloud_blk_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(8 * 1024 * 1024, dir.clone(), 16 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();

        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let payload: Vec<u8> = (0..600_000).map(|i| ((i * 17) % 251) as u8).collect();
        let mem = Arc::new(InMemory::new());
        let path = ObjPath::from("cube.sgy");
        rt.block_on(mem.put(&path, payload.clone().into())).unwrap();

        let store = rt
            .block_on(ObjectStoreByteStore::open(
                mem,
                path,
                "s3://mem/cube.sgy".to_string(),
                "S3",
                cache.clone(),
                telemetry.clone(),
                rt.handle().clone(),
            ))
            .unwrap();
        assert!(store.is_remote());
        assert_eq!(store.len(), payload.len() as u64);

        let queries = vec![(100, 512), (300_000, 1024), (301_000, 256)];
        let first = store.read_ranges_sync(&queries).unwrap();
        assert_eq!(first[0], &payload[100..612]);
        assert_eq!(first[1], &payload[300_000..301_024]);
        assert_eq!(first[2], &payload[301_000..301_256]);
        let bytes_after_first = telemetry.snapshot().bytes_downloaded;
        assert!(bytes_after_first > 0);

        // Repeat identical reads -> must hit DiskCache with 0 new network bytes!
        let second = store.read_ranges_sync(&queries).unwrap();
        assert_eq!(second, first);
        assert_eq!(telemetry.snapshot().bytes_downloaded, bytes_after_first);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn s3_endpoint_style_resolution() {
        assert_eq!(
            resolve_s3_endpoint_and_style("http://127.0.0.1:9000", "seismic-test", true),
            (Some("http://127.0.0.1:9000".to_string()), false)
        );
        assert_eq!(
            resolve_s3_endpoint_and_style("https://storage.yandexcloud.net", "my-bucket", true),
            (
                Some("https://my-bucket.storage.yandexcloud.net".to_string()),
                true
            )
        );
        assert_eq!(
            resolve_s3_endpoint_and_style("https://storage.yandexcloud.net", "my-bucket", false),
            (Some("https://storage.yandexcloud.net".to_string()), false)
        );
    }

    #[test]
    fn gcs_emulator_endpoint_builds_cleanly() {
        let cfg = CloudAuthConfig::preset_local_fake_gcs();
        let (_, _, label) = build_object_store(&cfg).unwrap();
        assert_eq!(label, "GCS");
    }
}
