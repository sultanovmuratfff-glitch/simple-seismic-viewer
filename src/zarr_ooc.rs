use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use object_store::local::LocalFileSystem;
use object_store::prefix::PrefixStore;
use object_store::ObjectStore;
use zarrs::array::codec::api::CodecOptions;
use zarrs::array::data_type;
use zarrs::array::{Array, ArraySubset};
use zarrs::group::Group;
use zarrs_object_store::AsyncObjectStore;
use zarrs::storage::AsyncReadableListableStorageTraits;

use crate::cache::CacheManager;
use crate::cloud::{build_object_store, parse_remote_uri, CachedObjectStore, CloudAuthConfig};
use crate::segy::{BinaryHeader, Slice2D, SliceAxis, TraceHeader};
use crate::storage::{
    next_volume_id, CancelToken, DatasetInspection, DatasetKind, GeometryStatus, NetworkTelemetry,
    VolumeMetadata, VolumeSource,
};

type ZarrStorage = Arc<dyn AsyncReadableListableStorageTraits>;

fn make_zarr_storage(
    base: Arc<dyn ObjectStore>,
    prefix: &str,
    root_uri: String,
    cache: Arc<CacheManager>,
    telemetry: Arc<NetworkTelemetry>,
    is_remote: bool,
) -> ZarrStorage {
    let trimmed = prefix.trim_matches('/');
    let prefixed: Arc<dyn ObjectStore> = if trimmed.is_empty() {
        base
    } else {
        Arc::new(PrefixStore::new(base, trimmed))
    };
    if is_remote {
        let cached = CachedObjectStore::new(prefixed, root_uri, cache, telemetry);
        Arc::new(AsyncObjectStore::new(cached))
    } else {
        Arc::new(AsyncObjectStore::new(prefixed))
    }
}

async fn read_subset_f32(
    array: &Array<dyn AsyncReadableListableStorageTraits>,
    subset: &ArraySubset,
) -> Result<Vec<f32>, String> {
    let dt = array.data_type();
    let mut out: Vec<f32> = if *dt == data_type::float32() {
        array
            .async_retrieve_array_subset::<Vec<f32>>(subset)
            .await
            .map_err(|e| format!("Zarr read f32 subset failed: {e}"))?
    } else if *dt == data_type::float64() {
        array
            .async_retrieve_array_subset::<Vec<f64>>(subset)
            .await
            .map_err(|e| format!("Zarr read f64 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::int16() {
        array
            .async_retrieve_array_subset::<Vec<i16>>(subset)
            .await
            .map_err(|e| format!("Zarr read i16 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::int32() {
        array
            .async_retrieve_array_subset::<Vec<i32>>(subset)
            .await
            .map_err(|e| format!("Zarr read i32 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::uint16() {
        array
            .async_retrieve_array_subset::<Vec<u16>>(subset)
            .await
            .map_err(|e| format!("Zarr read u16 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::uint32() {
        array
            .async_retrieve_array_subset::<Vec<u32>>(subset)
            .await
            .map_err(|e| format!("Zarr read u32 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::int8() {
        array
            .async_retrieve_array_subset::<Vec<i8>>(subset)
            .await
            .map_err(|e| format!("Zarr read i8 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::uint8() {
        array
            .async_retrieve_array_subset::<Vec<u8>>(subset)
            .await
            .map_err(|e| format!("Zarr read u8 subset failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else {
        return Err(format!("Unsupported Zarr data type: {dt}"));
    };

    for v in &mut out {
        if !v.is_finite() {
            *v = 0.0;
        }
    }
    Ok(out)
}

async fn read_chunk_subset_f32(
    array: &Array<dyn AsyncReadableListableStorageTraits>,
    chunk_indices: &[u64],
    local_subset: &ArraySubset,
    opts: &CodecOptions,
) -> Result<Vec<f32>, String> {
    let dt = array.data_type();
    let mut out: Vec<f32> = if *dt == data_type::float32() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<f32>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk f32 read failed: {e}"))?
    } else if *dt == data_type::float64() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<f64>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk f64 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::int16() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<i16>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk i16 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::int32() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<i32>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk i32 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::uint16() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<u16>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk u16 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::uint32() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<u32>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk u32 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::int8() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<i8>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk i8 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else if *dt == data_type::uint8() {
        array
            .async_retrieve_chunk_subset_opt::<Vec<u8>>(chunk_indices, local_subset, opts)
            .await
            .map_err(|e| format!("Zarr chunk u8 read failed: {e}"))?
            .into_iter()
            .map(|v| v as f32)
            .collect()
    } else {
        return Err(format!("Unsupported Zarr data type: {dt}"));
    };

    for v in &mut out {
        if !v.is_finite() {
            *v = 0.0;
        }
    }
    Ok(out)
}

async fn read_1d_array_i32(
    arr: &Array<dyn AsyncReadableListableStorageTraits>,
    subset: &ArraySubset,
) -> Option<Vec<i32>> {
    let dt = arr.data_type();
    if *dt == data_type::int32() {
        arr.async_retrieve_array_subset::<Vec<i32>>(subset).await.ok()
    } else if *dt == data_type::uint16() {
        arr.async_retrieve_array_subset::<Vec<u16>>(subset)
            .await
            .ok()
            .map(|v| v.into_iter().map(|x| x as i32).collect())
    } else if *dt == data_type::uint32() {
        arr.async_retrieve_array_subset::<Vec<u32>>(subset)
            .await
            .ok()
            .map(|v| v.into_iter().map(|x| x as i32).collect())
    } else if *dt == data_type::int16() {
        arr.async_retrieve_array_subset::<Vec<i16>>(subset)
            .await
            .ok()
            .map(|v| v.into_iter().map(|x| x as i32).collect())
    } else if *dt == data_type::int64() {
        arr.async_retrieve_array_subset::<Vec<i64>>(subset)
            .await
            .ok()
            .map(|v| v.into_iter().map(|x| x as i32).collect())
    } else if *dt == data_type::float32() {
        arr.async_retrieve_array_subset::<Vec<f32>>(subset)
            .await
            .ok()
            .map(|v| v.into_iter().map(|x| x.round() as i32).collect())
    } else if *dt == data_type::float64() {
        arr.async_retrieve_array_subset::<Vec<f64>>(subset)
            .await
            .ok()
            .map(|v| v.into_iter().map(|x| x.round() as i32).collect())
    } else {
        None
    }
}

pub struct ZarrMdioSource {
    id: u64,
    name: String,
    uri: String,
    backend_label: &'static str,
    #[allow(dead_code)]
    remote: bool,
    array: Array<dyn AsyncReadableListableStorageTraits>,
    is_3d: bool,
    nx: usize,
    ny: usize,
    nz: usize,
    chunk_grid_shape: [usize; 3],
    inline_values: Vec<i32>,
    xline_values: Vec<i32>,
    dt_ms: f32,
    t0_ms: f32,
    ebcdic_text: String,
    bin_header: BinaryHeader,
    min_amp: f32,
    max_amp: f32,
    rms_amp: f32,
    sampled_values: Vec<f32>,
    inspection: DatasetInspection,
    rt_handle: tokio::runtime::Handle,
}

impl ZarrMdioSource {
    pub fn open_local(
        dir: &Path,
        cache: Arc<CacheManager>,
        telemetry: Arc<NetworkTelemetry>,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        let local = Arc::new(
            LocalFileSystem::new_with_prefix(dir)
                .map_err(|e| format!("Failed to open local Zarr directory {}: {e}", dir.display()))?,
        );
        let uri = dir.to_string_lossy().to_string();
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("dataset.zarr")
            .to_string();
        let storage = make_zarr_storage(local, "", uri.clone(), cache, telemetry, false);
        Self::open_with_storage_sync(storage, name, uri, "Local Zarr/MDIO", false, rt_handle)
    }

    pub async fn open_remote(
        cfg: &CloudAuthConfig,
        cache: Arc<CacheManager>,
        telemetry: Arc<NetworkTelemetry>,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        let parsed = parse_remote_uri(&cfg.uri)?;
        let (store, _obj_path, base_label) = build_object_store(cfg)?;
        let prefix = parsed.object_path.trim_matches('/').to_string();
        let name = prefix
            .split('/')
            .rfind(|s| !s.is_empty())
            .unwrap_or(&parsed.bucket_or_origin)
            .to_string();
        let label = match base_label {
            "Yandex S3" => "Yandex Zarr/MDIO",
            "S3" => "S3 Zarr/MDIO",
            "GCS" => "GCS Zarr/MDIO",
            _ => "HTTP Zarr/MDIO",
        };
        let storage = make_zarr_storage(
            store,
            &prefix,
            cfg.uri.trim().to_string(),
            cache,
            telemetry,
            true,
        );
        Self::open_with_storage(storage, name, cfg.uri.trim().to_string(), label, true, rt_handle).await
    }

    pub async fn open_sftp(
        session: Arc<crate::sftp::SftpSession>,
        remote_dir: String,
        uri: String,
        cache: Arc<CacheManager>,
        telemetry: Arc<NetworkTelemetry>,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        let store: Arc<dyn ObjectStore> =
            Arc::new(crate::sftp::SftpObjectStore::new(session, remote_dir.clone()));
        let name = remote_dir
            .trim_end_matches('/')
            .rsplit('/')
            .find(|s| !s.is_empty())
            .unwrap_or("dataset.zarr")
            .to_string();
        let storage = make_zarr_storage(store, "", uri.clone(), cache, telemetry, true);
        Self::open_with_storage(storage, name, uri, "SFTP Zarr/MDIO", true, rt_handle).await
    }

    fn open_with_storage_sync(
        storage: ZarrStorage,
        name: String,
        uri: String,
        backend_label: &'static str,
        remote: bool,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        let fut = Self::open_with_storage(storage, name, uri, backend_label, remote, rt_handle.clone());
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| rt_handle.block_on(fut))
        } else {
            rt_handle.block_on(fut)
        }
    }

    async fn open_with_storage(
        storage: ZarrStorage,
        name: String,
        uri: String,
        backend_label: &'static str,
        remote: bool,
        rt_handle: tokio::runtime::Handle,
    ) -> Result<Self, String> {
        let candidates = [
            "/",
            "/seismic",
            "/data/chunked_012",
            "/data/chunked_01",
            "/data/chunked_02",
            "/data",
        ];

        // Probe '/' first only if local? No — checking all 6 candidates concurrently saves ~1-5 HTTP RTTs on MDIO/Zarr!
        let probe_results = futures::future::join_all(candidates.iter().map(|&cand| {
            let st = storage.clone();
            async move { (cand, Array::async_open(st, cand).await) }
        }))
        .await;

        let mut opened_array = None;
        let mut opened_path = "/";
        let mut last_detail: Option<String> = None;
        for (cand, res) in probe_results {
            match res {
                Ok(arr) => {
                    if arr.shape().len() == 2 || arr.shape().len() == 3 {
                        opened_array = Some(arr);
                        opened_path = cand;
                        break;
                    }
                }
                Err(e) => {
                    let msg = e.to_string();
                    if cand == "/seismic" || (!msg.to_lowercase().contains("not found") && !msg.contains("404")) {
                        last_detail = Some(format!("{cand}: {msg}"));
                    }
                }
            }
        }

        let array = opened_array.ok_or_else(|| {
            if let Some(detail) = last_detail {
                format!(
                    "No 2D/3D Zarr or MDIO array found at {uri} (checked /, /seismic, /data/chunked_012; {detail})"
                )
            } else {
                format!(
                    "No 2D/3D Zarr or MDIO array found at {uri} (checked /, /seismic, /data/chunked_012)"
                )
            }
        })?;

        let shape = array.shape();
        let (is_3d, nx, ny, nz) = match shape.len() {
            3 => (true, (shape[0] as usize).max(1), (shape[1] as usize).max(1), (shape[2] as usize).max(1)),
            2 => (false, 1usize, (shape[0] as usize).max(1), (shape[1] as usize).max(1)),
            n => return Err(format!("Unsupported Zarr array rank {n} (expected 2 or 3)")),
        };
        let cgs = array.chunk_grid_shape();
        let chunk_grid_shape = if is_3d && cgs.len() >= 3 {
            [
                (cgs[0] as usize).max(1),
                (cgs[1] as usize).max(1),
                (cgs[2] as usize).max(1),
            ]
        } else if !is_3d && cgs.len() >= 2 {
            [1, (cgs[0] as usize).max(1), (cgs[1] as usize).max(1)]
        } else {
            [1, 1, 1]
        };

        // Read coordinate arrays & attributes from MDIO v1/v0 or Zarr metadata in parallel
        let parent_prefix = match opened_path {
            "/seismic" | "/" => "",
            _ if opened_path.starts_with("/data") => "",
            other => other,
        };
        let coord_path = |leaf: &str| -> String {
            if parent_prefix.is_empty() {
                format!("/{leaf}")
            } else {
                format!("{parent_prefix}/{leaf}")
            }
        };

        let il_path = coord_path("inline");
        let xl_path = coord_path("crossline");
        let t_path = coord_path("time");
        let d_path = coord_path("depth");

        let (il_open, xl_open, t_open, d_open, root_grp_res, meta_grp_res, data_grp_res) = tokio::join!(
            async {
                if is_3d && il_path != opened_path {
                    Array::async_open(storage.clone(), &il_path).await.ok()
                } else {
                    None
                }
            },
            async {
                if xl_path != opened_path {
                    Array::async_open(storage.clone(), &xl_path).await.ok()
                } else {
                    None
                }
            },
            async {
                if t_path != opened_path {
                    Array::async_open(storage.clone(), &t_path).await.ok()
                } else {
                    None
                }
            },
            async {
                if d_path != opened_path {
                    Array::async_open(storage.clone(), &d_path).await.ok()
                } else {
                    None
                }
            },
            Group::async_open(storage.clone(), "/"),
            Group::async_open(storage.clone(), "/metadata"),
            async {
                if opened_path != "/data" {
                    Group::async_open(storage.clone(), "/data").await.ok()
                } else {
                    None
                }
            },
        );

        let coord_desc = |arr: &Array<dyn AsyncReadableListableStorageTraits>| -> String {
            let shp = arr
                .shape()
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("×");
            format!("Array [{shp}], dtype {}", arr.data_type())
        };

        let (il_coords, xl_coords, t_coords, d_coords) = tokio::join!(
            async {
                match il_open.as_ref() {
                    Some(arr) if arr.shape().len() == 1 => {
                        let subset = ArraySubset::new_with_start_shape(vec![0], vec![arr.shape()[0]]).ok()?;
                        read_1d_array_i32(arr, &subset).await
                    }
                    _ => None,
                }
            },
            async {
                match xl_open.as_ref() {
                    Some(arr) if arr.shape().len() == 1 => {
                        let subset = ArraySubset::new_with_start_shape(vec![0], vec![arr.shape()[0]]).ok()?;
                        read_1d_array_i32(arr, &subset).await
                    }
                    _ => None,
                }
            },
            async {
                match t_open.as_ref() {
                    Some(arr) if arr.shape().len() == 1 => {
                        let subset = ArraySubset::new_with_start_shape(vec![0], vec![arr.shape()[0]]).ok()?;
                        read_subset_f32(arr, &subset).await.ok()
                    }
                    _ => None,
                }
            },
            async {
                match d_open.as_ref() {
                    Some(arr) if arr.shape().len() == 1 => {
                        let subset = ArraySubset::new_with_start_shape(vec![0], vec![arr.shape()[0]]).ok()?;
                        read_subset_f32(arr, &subset).await.ok()
                    }
                    _ => None,
                }
            },
        );

        let inline_values = if is_3d {
            il_coords
                .filter(|v| v.len() == nx)
                .unwrap_or_else(|| (1..=nx as i32).collect())
        } else {
            vec![1]
        };

        let xline_values = xl_coords
            .filter(|v| v.len() == ny)
            .unwrap_or_else(|| (1..=ny as i32).collect());

        let mut dt_ms = 2.0f32;
        let mut t0_ms = 0.0f32;
        if let Some(z_coords) = t_coords.or(d_coords) {
            if let Some(&first) = z_coords.first() {
                t0_ms = first;
            }
            if z_coords.len() >= 2 {
                let d = (z_coords[1] - z_coords[0]).abs();
                if d > 1e-4 {
                    dt_ms = d;
                }
            }
        }

        let mut ebcdic_lines = vec![
            format!("C 1 SOURCE: {uri}"),
            format!("C 2 ARRAY: {opened_path}  SHAPE: {nx} x {ny} x {nz}  DTYPE: {}", array.data_type()),
            format!("C 3 ZARR/MDIO OUT-OF-CORE READER ({backend_label})"),
        ];

        let mut is_mdio = opened_path == "/seismic"
            || opened_path.starts_with("/data")
            || name.to_ascii_lowercase().contains(".mdio")
            || uri.to_ascii_lowercase().contains(".mdio");
        let mut root_attrs_json: Option<String> = None;
        let mut meta_attrs_json: Option<String> = None;

        if let Ok(grp) = root_grp_res {
            if grp.attributes().contains_key("apiVersion")
                || grp.attributes().contains_key("MDIO")
                || grp.attributes().contains_key("mdioVersion")
            {
                is_mdio = true;
            }
            if let Ok(json) = serde_json::to_string_pretty(grp.attributes()) {
                if !grp.attributes().is_empty() {
                    ebcdic_lines.push(format!("C 4 ROOT ATTRS:\n{json}"));
                    root_attrs_json = Some(json);
                }
            }
        }
        let has_metadata_group = meta_grp_res.is_ok();
        if let Ok(mgrp) = meta_grp_res {
            is_mdio = true;
            let attrs = mgrp.attributes();
            if let Ok(json) = serde_json::to_string_pretty(attrs) {
                if !attrs.is_empty() {
                    meta_attrs_json = Some(json);
                }
            }
            if let Some(th_val) = attrs.get("textHeader") {
                if let Some(arr) = th_val.as_array() {
                    for line in arr.iter().filter_map(|v| v.as_str()) {
                        ebcdic_lines.push(line.to_string());
                    }
                } else if let Some(s) = th_val.as_str() {
                    ebcdic_lines.push(s.to_string());
                }
            }
            if let Some(bh) = attrs.get("binHeader").and_then(|v| v.as_object()) {
                if let Some(si) = bh.get("Interval").and_then(|v| v.as_f64()) {
                    if si > 0.0 {
                        dt_ms = (si as f32) / 1000.0;
                    }
                }
            }
        }

        // Check statsV1 attribute first so remote opens avoid extra probe chunk downloads
        let mut stats_min: Option<f32> = None;
        let mut stats_max: Option<f32> = None;
        let mut stats_rms: Option<f32> = None;
        if let Some(stats) = array.attributes().get("statsV1").and_then(|v| v.as_object()) {
            if let Some(s_min) = stats.get("min").and_then(|v| v.as_f64()).map(|v| v as f32) {
                if s_min.is_finite() {
                    stats_min = Some(s_min);
                }
            }
            if let Some(s_max) = stats.get("max").and_then(|v| v.as_f64()).map(|v| v as f32) {
                if s_max.is_finite() {
                    stats_max = Some(s_max);
                }
            }
            if let Some(s_std) = stats
                .get("std")
                .or_else(|| stats.get("rms"))
                .and_then(|v| v.as_f64())
                .map(|v| v as f32)
            {
                if s_std.is_finite() {
                    stats_rms = Some(s_std.abs());
                }
            }
        }

        let (min_amp, max_amp, rms_amp, sampled_values) = if let (Some(s_min), Some(s_max)) =
            (stats_min, stats_max)
        {
            if remote {
                (s_min, s_max, stats_rms.unwrap_or(0.0), Vec::new())
            } else {
                // Local reads are fast enough to populate a quick histogram sample too
                (s_min, s_max, stats_rms.unwrap_or(0.0), Vec::new())
            }
        } else {
            let mut mn = stats_min.unwrap_or(f32::INFINITY);
            let mut mx = stats_max.unwrap_or(f32::NEG_INFINITY);
            let mut sum_sq = 0.0f64;
            let mut count = 0usize;
            let mut sampled_values = Vec::new();

            let probe_subsets: Vec<ArraySubset> = if remote {
                // Single chunk-aligned small probe near the center -> at most 1 HTTP chunk GET
                if is_3d {
                    let cs = array
                        .chunk_shape(&[0, 0, 0])
                        .ok()
                        .map(|s| [s[0].get() as usize, s[1].get() as usize, s[2].get() as usize])
                        .unwrap_or([nx, ny, nz]);
                    let px = nx / 2;
                    let py = ny / 2;
                    let pz = nz / 2;
                    let cx_end = ((px / cs[0].max(1)) + 1) * cs[0].max(1);
                    let cy_end = ((py / cs[1].max(1)) + 1) * cs[1].max(1);
                    let cz_end = ((pz / cs[2].max(1)) + 1) * cs[2].max(1);
                    let bx = 8.min(nx.saturating_sub(px)).min(cx_end.saturating_sub(px)).max(1);
                    let by = 8.min(ny.saturating_sub(py)).min(cy_end.saturating_sub(py)).max(1);
                    let bz = 128.min(nz.saturating_sub(pz)).min(cz_end.saturating_sub(pz)).max(1);
                    ArraySubset::new_with_start_shape(
                        vec![px as u64, py as u64, pz as u64],
                        vec![bx as u64, by as u64, bz as u64],
                    )
                    .into_iter()
                    .collect()
                } else {
                    let py = ny / 2;
                    let by = 8.min(ny.saturating_sub(py)).max(1);
                    let bz = nz.clamp(1, 128);
                    let z0 = nz.saturating_sub(bz) / 2;
                    ArraySubset::new_with_start_shape(
                        vec![py as u64, z0 as u64],
                        vec![by as u64, bz as u64],
                    )
                    .into_iter()
                    .collect()
                }
            } else {
                let probe_positions = if is_3d {
                    vec![(nx / 2, ny / 2), (nx / 4, ny / 4), ((3 * nx) / 4, (3 * ny) / 4)]
                } else {
                    vec![(0, ny / 2)]
                };
                probe_positions
                    .into_iter()
                    .filter_map(|(px, py)| {
                        let bx = 8.min(nx.saturating_sub(px)).max(1);
                        let by = 8.min(ny.saturating_sub(py)).max(1);
                        let bz = nz.clamp(1, 256);
                        let z0 = nz.saturating_sub(bz) / 2;
                        if is_3d {
                            ArraySubset::new_with_start_shape(
                                vec![px as u64, py as u64, z0 as u64],
                                vec![bx as u64, by as u64, bz as u64],
                            )
                            .ok()
                        } else {
                            ArraySubset::new_with_start_shape(
                                vec![py as u64, z0 as u64],
                                vec![by as u64, bz as u64],
                            )
                            .ok()
                        }
                    })
                    .collect()
            };

            let probe_reads = futures::future::join_all(
                probe_subsets
                    .iter()
                    .map(|subset| read_subset_f32(&array, subset)),
            )
            .await;

            for vals in probe_reads.into_iter().flatten() {
                for v in vals {
                    if v.is_finite() {
                        if v < mn {
                            mn = v;
                        }
                        if v > mx {
                            mx = v;
                        }
                        sum_sq += (v as f64) * (v as f64);
                        count += 1;
                        if sampled_values.len() < 65_536 {
                            sampled_values.push(v);
                        }
                    }
                }
            }

            let min_amp = if mn.is_finite() { mn } else { -1.0 };
            let max_amp = if mx.is_finite() { mx } else { 1.0 };
            let rms_amp = if count > 0 {
                (sum_sq / count as f64).sqrt() as f32
            } else {
                stats_rms.unwrap_or(0.0)
            };
            (min_amp, max_amp, rms_amp, sampled_values)
        };

        let mut bin_header = BinaryHeader {
            samples_per_trace: nz.min(i16::MAX as usize) as i16,
            sample_interval_us: (dt_ms * 1000.0).round() as i16,
            data_sample_format: 5,
            ..Default::default()
        };
        bin_header.sync_to_raw();

        let dataset_kind = if is_mdio {
            DatasetKind::Mdio
        } else {
            DatasetKind::Zarr
        };
        let array_meta_json = serde_json::to_string_pretty(array.metadata()).ok();
        let chunk_shape_str = array
            .chunk_shape(&vec![0; shape.len()])
            .ok()
            .map(|cs| {
                cs.iter()
                    .map(|d| d.get().to_string())
                    .collect::<Vec<_>>()
                    .join(" × ")
            })
            .unwrap_or_else(|| "unknown".to_string());

        let mut structure_tree = vec![
            ("/".to_string(), format!("{} Root Group", dataset_kind.label())),
            (
                opened_path.to_string(),
                format!("Main {} array [{nx}×{ny}×{nz}], chunks [{chunk_shape_str}], dtype {}", if is_3d { "3D" } else { "2D" }, array.data_type()),
            ),
        ];
        if let Some(ref arr) = il_open {
            structure_tree.push((il_path, coord_desc(arr)));
        }
        if let Some(ref arr) = xl_open {
            structure_tree.push((xl_path, coord_desc(arr)));
        }
        if let Some(ref arr) = t_open {
            structure_tree.push((t_path, coord_desc(arr)));
        }
        if let Some(ref arr) = d_open {
            structure_tree.push((d_path, coord_desc(arr)));
        }
        if has_metadata_group {
            structure_tree.push(("/metadata".to_string(), "Group".to_string()));
        }
        if data_grp_res.is_some() {
            structure_tree.push(("/data".to_string(), "Group".to_string()));
        }

        let mut raw_parts = Vec::new();
        if let Some(j) = root_attrs_json {
            raw_parts.push(format!("// Root Attributes\n{j}"));
        }
        if let Some(j) = meta_attrs_json {
            raw_parts.push(format!("// /metadata Attributes\n{j}"));
        }
        if let Some(j) = array_meta_json.clone() {
            raw_parts.push(format!("// Array {opened_path} Metadata\n{j}"));
        }

        let il_rng = format!(
            "{} .. {}",
            inline_values.first().copied().unwrap_or(1),
            inline_values.last().copied().unwrap_or(nx as i32)
        );
        let xl_rng = format!(
            "{} .. {}",
            xline_values.first().copied().unwrap_or(1),
            xline_values.last().copied().unwrap_or(ny as i32)
        );
        let properties = vec![
            ("Format".to_string(), dataset_kind.label().to_string()),
            ("Backend".to_string(), backend_label.to_string()),
            ("URI".to_string(), uri.clone()),
            ("Array Path".to_string(), opened_path.to_string()),
            ("Shape (IL × XL × Z)".to_string(), format!("{nx} × {ny} × {nz}")),
            ("Chunk Shape".to_string(), chunk_shape_str.clone()),
            ("Data Type".to_string(), format!("{}", array.data_type())),
            ("Fill Value".to_string(), format!("{:?}", array.fill_value())),
            ("Inline Range".to_string(), il_rng),
            ("Crossline Range".to_string(), xl_rng),
            ("Z / Time".to_string(), format!("t0 = {t0_ms:.2} ms, dt = {dt_ms:.3} ms")),
            ("Amplitude (Min / Max / RMS)".to_string(), format!("{min_amp:.4} / {max_amp:.4} / {rms_amp:.4}")),
        ];

        let inspection = DatasetInspection {
            kind: dataset_kind,
            format_summary: format!(
                "{} · {} ({nx}×{ny}×{nz}, chunks {chunk_shape_str}, {})",
                dataset_kind.label(),
                backend_label,
                array.data_type()
            ),
            structure_tree,
            properties,
            raw_metadata_json: if raw_parts.is_empty() {
                None
            } else {
                Some(raw_parts.join("\n\n"))
            },
        };

        Ok(Self {
            id: next_volume_id(),
            name,
            uri,
            backend_label,
            remote,
            array,
            is_3d,
            nx,
            ny,
            nz,
            chunk_grid_shape,
            inline_values,
            xline_values,
            dt_ms,
            t0_ms,
            ebcdic_text: ebcdic_lines.join("\n"),
            bin_header,
            min_amp,
            max_amp,
            rms_amp,
            sampled_values,
            inspection,
            rt_handle,
        })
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

    fn synth_trace_header(&self, ix: usize, iy: usize, seq: usize) -> TraceHeader {
        let mut th = TraceHeader {
            trace_seq_line: seq as i32 + 1,
            trace_seq_file: seq as i32 + 1,
            inline_no: self.inline_values.get(ix).copied().unwrap_or(ix as i32 + 1),
            crossline_no: self.xline_values.get(iy).copied().unwrap_or(iy as i32 + 1),
            sample_count: self.nz.min(i16::MAX as usize) as i16,
            sample_interval_us: (self.dt_ms * 1000.0).round() as i16,
            ..Default::default()
        };
        th.sync_to_raw();
        th
    }

    fn max_slice_chunks(&self) -> usize {
        let [cx, cy, cz] = self.chunk_grid_shape;
        (cx * cy).max(cx * cz).max(cy * cz)
    }

    #[allow(clippy::too_many_arguments)]
    async fn read_slice_2d_chunks_f32(
        &self,
        subset: &ArraySubset,
        col_axis: usize,
        row_axis: usize,
        total_cols: usize,
        total_rows: usize,
        stride: usize,
        cancel: &CancelToken,
    ) -> Result<Vec<f32>, String> {
        let Some(chunks_subset) = self
            .array
            .chunks_in_array_subset(subset)
            .map_err(|e| format!("Invalid chunk grid subset: {e}"))?
        else {
            return read_subset_f32(&self.array, subset).await;
        };

        let grid_start = chunks_subset.start();
        let grid_shape = chunks_subset.shape();
        let total_chunks: u64 = grid_shape.iter().product();
        if total_chunks <= 1 {
            return read_subset_f32(&self.array, subset).await;
        }

        let nc_col = grid_shape[col_axis] as usize;
        let nc_row = grid_shape[row_axis] as usize;
        let c_start = grid_start[col_axis];
        let r_start = grid_start[row_axis];

        let (step_col, step_row) = if stride > 1 && nc_col * nc_row > 24 {
            let sc = stride.clamp(2, 4).min(nc_col.max(1));
            let sr = if nc_row >= 8 {
                stride.clamp(2, 4).min(nc_row)
            } else {
                1
            };
            (sc, sr)
        } else {
            (1, 1)
        };

        struct ChunkTask {
            chunk_indices: Vec<u64>,
            local_subset: ArraySubset,
            out_col0: usize,
            out_cols: usize,
            out_row0: usize,
            out_rows: usize,
            col_end: usize,
            row_end: usize,
        }

        let subset_start = subset.start();
        let mut raw_tasks = Vec::new();
        for chunk_indices in chunks_subset.indices() {
            let ci_col = (chunk_indices[col_axis] - c_start) as usize;
            let ci_row = (chunk_indices[row_axis] - r_start) as usize;
            if !ci_col.is_multiple_of(step_col) || !ci_row.is_multiple_of(step_row) {
                continue;
            }
            let chunk_arr_subset = self
                .array
                .chunk_subset(&chunk_indices)
                .map_err(|e| format!("Chunk subset error: {e}"))?;
            let overlap = chunk_arr_subset
                .overlap(subset)
                .map_err(|e| format!("Chunk overlap error: {e}"))?;
            if overlap.num_elements() == 0 {
                continue;
            }
            let local_subset = overlap
                .relative_to(chunk_arr_subset.start())
                .map_err(|e| format!("Relative chunk subset error: {e}"))?;

            let out_col0 = (overlap.start()[col_axis] - subset_start[col_axis]) as usize;
            let out_cols = overlap.shape()[col_axis] as usize;
            let out_row0 = (overlap.start()[row_axis] - subset_start[row_axis]) as usize;
            let out_rows = overlap.shape()[row_axis] as usize;
            raw_tasks.push((ci_col, ci_row, chunk_indices, local_subset, out_col0, out_cols, out_row0, out_rows));
        }

        // Map selected chunk positions so preview can smoothly stretch to the next selected chunk
        let mut col_starts_by_step = std::collections::BTreeMap::new();
        let mut row_starts_by_step = std::collections::BTreeMap::new();
        for &(ci_c, ci_r, _, _, c0, _, r0, _) in &raw_tasks {
            col_starts_by_step.entry(ci_c).or_insert(c0);
            row_starts_by_step.entry(ci_r).or_insert(r0);
        }
        let col_starts_vec: Vec<(usize, usize)> = col_starts_by_step.into_iter().collect();
        let row_starts_vec: Vec<(usize, usize)> = row_starts_by_step.into_iter().collect();

        let next_bound = |table: &[(usize, usize)], key: usize, natural_end: usize, total: usize| -> usize {
            match table.binary_search_by_key(&key, |(k, _)| *k) {
                Ok(pos) if pos + 1 < table.len() => table[pos + 1].1.min(total),
                _ => {
                    if step_col > 1 || step_row > 1 {
                        total
                    } else {
                        natural_end.min(total)
                    }
                }
            }
        };

        let tasks: Vec<ChunkTask> = raw_tasks
            .into_iter()
            .map(
                |(ci_c, ci_r, chunk_indices, local_subset, out_col0, out_cols, out_row0, out_rows)| {
                    let col_end = if step_col == 1 {
                        (out_col0 + out_cols).min(total_cols)
                    } else {
                        next_bound(&col_starts_vec, ci_c, out_col0 + out_cols, total_cols)
                    };
                    let row_end = if step_row == 1 {
                        (out_row0 + out_rows).min(total_rows)
                    } else {
                        next_bound(&row_starts_vec, ci_r, out_row0 + out_rows, total_rows)
                    };
                    ChunkTask {
                        chunk_indices: chunk_indices.to_vec(),
                        local_subset,
                        out_col0,
                        out_cols,
                        out_row0,
                        out_rows,
                        col_end,
                        row_end,
                    }
                },
            )
            .collect();

        let concurrency = if self.remote { 48 } else { 16 };
        let codec_opts = CodecOptions::default().with_concurrent_target(1);
        let array = &self.array;

        let mut fut_stream = stream::iter(tasks.into_iter().map(|t| {
            let opts = &codec_opts;
            async move {
                if cancel.is_cancelled() {
                    return Err("Zarr slice cancelled".to_string());
                }
                let vals =
                    read_chunk_subset_f32(array, &t.chunk_indices, &t.local_subset, opts).await?;
                Ok::<_, String>((t, vals))
            }
        }))
        .buffer_unordered(concurrency);

        let mut data = vec![0.0f32; total_cols * total_rows];
        let is_preview = step_col > 1 || step_row > 1;
        while let Some(res) = fut_stream.next().await {
            if cancel.is_cancelled() {
                return Err("Zarr slice cancelled".to_string());
            }
            let (t, vals) = res?;
            if !is_preview {
                for c in 0..t.out_cols {
                    let dst_off = (t.out_col0 + c) * total_rows + t.out_row0;
                    let src_off = c * t.out_rows;
                    if dst_off + t.out_rows <= data.len() && src_off + t.out_rows <= vals.len() {
                        data[dst_off..dst_off + t.out_rows]
                            .copy_from_slice(&vals[src_off..src_off + t.out_rows]);
                    }
                }
            } else {
                let span_c = t.col_end.saturating_sub(t.out_col0).max(1);
                let span_r = t.row_end.saturating_sub(t.out_row0).max(1);
                for c in t.out_col0..t.col_end {
                    let src_c = (((c - t.out_col0) * t.out_cols) / span_c).min(t.out_cols.saturating_sub(1));
                    let dst_col_off = c * total_rows;
                    let src_col_off = src_c * t.out_rows;
                    for r in t.out_row0..t.row_end {
                        let src_r = (((r - t.out_row0) * t.out_rows) / span_r)
                            .min(t.out_rows.saturating_sub(1));
                        if dst_col_off + r < data.len() && src_col_off + src_r < vals.len() {
                            data[dst_col_off + r] = vals[src_col_off + src_r];
                        }
                    }
                }
            }
        }
        Ok(data)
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
        if cancel.is_cancelled() {
            return Err("Zarr slice cancelled".to_string());
        }
        match axis {
            SliceAxis::Inline => {
                let ix = index.min(self.nx.saturating_sub(1));
                let cols = self.ny;
                let rows = self.nz;
                let subset = if self.is_3d {
                    ArraySubset::new_with_start_shape(
                        vec![ix as u64, 0, 0],
                        vec![1, cols as u64, rows as u64],
                    )
                } else {
                    ArraySubset::new_with_start_shape(
                        vec![0, 0],
                        vec![cols as u64, rows as u64],
                    )
                }
                .map_err(|e| format!("Invalid Inline subset: {e}"))?;
                let data = if self.is_3d {
                    self.read_slice_2d_chunks_f32(&subset, 1, 2, cols, rows, stride, cancel)
                        .await?
                } else {
                    read_subset_f32(&self.array, &subset).await?
                };
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for iy in 0..cols {
                    col_labels.push(self.xline_values.get(iy).copied().unwrap_or(iy as i32 + 1));
                    headers.push(self.synth_trace_header(ix, iy, ix * cols + iy));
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
                let iy = index.min(self.ny.saturating_sub(1));
                let cols = self.nx;
                let rows = self.nz;
                let subset = if self.is_3d {
                    ArraySubset::new_with_start_shape(
                        vec![0, iy as u64, 0],
                        vec![cols as u64, 1, rows as u64],
                    )
                } else {
                    ArraySubset::new_with_start_shape(
                        vec![iy as u64, 0],
                        vec![1, rows as u64],
                    )
                }
                .map_err(|e| format!("Invalid Crossline subset: {e}"))?;
                let data = if self.is_3d {
                    self.read_slice_2d_chunks_f32(&subset, 0, 2, cols, rows, stride, cancel)
                        .await?
                } else {
                    read_subset_f32(&self.array, &subset).await?
                };
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(self.inline_values.get(ix).copied().unwrap_or(ix as i32 + 1));
                    headers.push(self.synth_trace_header(ix, iy, ix * self.ny + iy));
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
                let cols = self.nx;
                let rows = self.ny;
                let subset = if self.is_3d {
                    ArraySubset::new_with_start_shape(
                        vec![0, 0, iz as u64],
                        vec![cols as u64, rows as u64, 1],
                    )
                } else {
                    ArraySubset::new_with_start_shape(
                        vec![0, iz as u64],
                        vec![rows as u64, 1],
                    )
                }
                .map_err(|e| format!("Invalid Z slice subset: {e}"))?;
                let data = if self.is_3d {
                    self.read_slice_2d_chunks_f32(&subset, 0, 1, cols, rows, stride, cancel)
                        .await?
                } else {
                    read_subset_f32(&self.array, &subset).await?
                };
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for ix in 0..cols {
                    col_labels.push(self.inline_values.get(ix).copied().unwrap_or(ix as i32 + 1));
                    headers.push(self.synth_trace_header(ix, 0, ix * self.ny));
                }
                Ok(Slice2D {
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
                })
            }
            SliceAxis::ArbitraryCut => {
                // Clamp cut trace count so multi-thousand-line cloud cubes stay interactive
                let mut cols = self.nx.max(self.ny).clamp(48, 1024);
                if stride > 1 {
                    cols = cols.min(256);
                }
                let rows = self.nz;
                let az = cut_az_deg.to_radians();
                let dip = cut_dip_deg.to_radians();
                let dir_x = az.cos();
                let dir_y = az.sin();
                let norm_x = -dir_y;
                let norm_y = dir_x;
                let off = cut_offset.clamp(-0.45, 0.45);
                let dip_shift = dip.tan() * 0.35;

                let mut needed_coords: BTreeSet<(usize, usize)> = BTreeSet::new();
                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            let fx = u * (self.nx.saturating_sub(1) as f32);
                            let fy = v * (self.ny.saturating_sub(1) as f32);
                            let x0 = (fx.floor() as usize).min(self.nx - 1);
                            let y0 = (fy.floor() as usize).min(self.ny - 1);
                            let x1 = (x0 + 1).min(self.nx - 1);
                            let y1 = (y0 + 1).min(self.ny - 1);
                            needed_coords.insert((x0, y0));
                            needed_coords.insert((x1, y0));
                            needed_coords.insert((x0, y1));
                            needed_coords.insert((x1, y1));
                        }
                    }
                }

                // Batch-fetch traces grouped by (chunk_x, chunk_y) concurrently
                let mut trace_cache: HashMap<(usize, usize), Vec<f32>> =
                    HashMap::with_capacity(needed_coords.len());
                if self.is_3d {
                    let (ch_x, ch_y) = self
                        .array
                        .chunk_shape(&[0, 0, 0])
                        .ok()
                        .map(|s| ((s[0].get() as usize).max(1), (s[1].get() as usize).max(1)))
                        .unwrap_or((64, 64));
                    struct CutColGroup {
                        x_min: usize,
                        x_max: usize,
                        y_min: usize,
                        y_max: usize,
                        coords: Vec<(usize, usize)>,
                    }
                    let mut by_col: HashMap<(usize, usize), CutColGroup> = HashMap::new();
                    for (ix, iy) in needed_coords {
                        let cx = ix / ch_x;
                        let cy = iy / ch_y;
                        let e = by_col.entry((cx, cy)).or_insert(CutColGroup {
                            x_min: ix,
                            x_max: ix,
                            y_min: iy,
                            y_max: iy,
                            coords: Vec::new(),
                        });
                        e.x_min = e.x_min.min(ix);
                        e.x_max = e.x_max.max(ix);
                        e.y_min = e.y_min.min(iy);
                        e.y_max = e.y_max.max(iy);
                        e.coords.push((ix, iy));
                    }
                    let concurrency = if self.remote { 24 } else { 8 };
                    let mut fut_stream = stream::iter(by_col.into_values().map(|g| async move {
                        if cancel.is_cancelled() {
                            return Err("Zarr cut slice cancelled".to_string());
                        }
                        let dx = g.x_max - g.x_min + 1;
                        let dy = g.y_max - g.y_min + 1;
                        let subset = ArraySubset::new_with_start_shape(
                            vec![g.x_min as u64, g.y_min as u64, 0],
                            vec![dx as u64, dy as u64, rows as u64],
                        )
                        .map_err(|e| format!("Invalid cut block subset: {e}"))?;
                        let block = read_subset_f32(&self.array, &subset).await?;
                        Ok::<_, String>((g.x_min, g.y_min, dy, g.coords, block))
                    }))
                    .buffer_unordered(concurrency);

                    while let Some(res) = fut_stream.next().await {
                        if cancel.is_cancelled() {
                            return Err("Zarr cut slice cancelled".to_string());
                        }
                        let (x_min, y_min, dy, coords, block) = res?;
                        for (ix, iy) in coords {
                            let off_tr = ((ix - x_min) * dy + (iy - y_min)) * rows;
                            if off_tr + rows <= block.len() {
                                trace_cache.insert((ix, iy), block[off_tr..off_tr + rows].to_vec());
                            }
                        }
                    }
                } else {
                    for (ix, iy) in needed_coords {
                        if cancel.is_cancelled() {
                            return Err("Zarr cut slice cancelled".to_string());
                        }
                        let subset = ArraySubset::new_with_start_shape(
                            vec![iy as u64, 0],
                            vec![1, rows as u64],
                        )
                        .map_err(|e| format!("Invalid cut trace subset: {e}"))?;
                        let tr = read_subset_f32(&self.array, &subset).await?;
                        trace_cache.insert((ix, iy), tr);
                    }
                }

                let sample_at = |ix: usize, iy: usize, iz: usize| -> f32 {
                    trace_cache
                        .get(&(ix, iy))
                        .and_then(|v| v.get(iz).copied())
                        .unwrap_or(0.0)
                };

                let mut data = Vec::with_capacity(cols * rows);
                let mut col_labels = Vec::with_capacity(cols);
                let mut headers = Vec::with_capacity(cols);
                for c in 0..cols {
                    let s = (c as f32 / (cols.saturating_sub(1).max(1) as f32)) - 0.5;
                    col_labels.push(c as i32 + 1);
                    let u_base = 0.5 + s * dir_x + off * norm_x;
                    let v_base = 0.5 + s * dir_y + off * norm_y;
                    let ix_near = ((u_base.clamp(0.0, 1.0) * (self.nx.saturating_sub(1) as f32))
                        .round() as usize)
                        .min(self.nx - 1);
                    let iy_near = ((v_base.clamp(0.0, 1.0) * (self.ny.saturating_sub(1) as f32))
                        .round() as usize)
                        .min(self.ny - 1);
                    headers.push(self.synth_trace_header(ix_near, iy_near, ix_near * self.ny + iy_near));

                    for r in 0..rows {
                        let w = r as f32 / (rows.saturating_sub(1).max(1) as f32);
                        let u = u_base + (w - 0.5) * dip_shift * norm_x;
                        let v = v_base + (w - 0.5) * dip_shift * norm_y;
                        let val = if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                            let fx = u * (self.nx.saturating_sub(1) as f32);
                            let fy = v * (self.ny.saturating_sub(1) as f32);
                            let fz = w * (rows.saturating_sub(1) as f32);

                            let x0 = (fx.floor() as usize).min(self.nx - 1);
                            let y0 = (fy.floor() as usize).min(self.ny - 1);
                            let z0 = (fz.floor() as usize).min(rows - 1);
                            let x1 = (x0 + 1).min(self.nx - 1);
                            let y1 = (y0 + 1).min(self.ny - 1);
                            let z1 = (z0 + 1).min(rows - 1);

                            let tx = fx - x0 as f32;
                            let ty = fy - y0 as f32;
                            let tz = fz - z0 as f32;

                            let c000 = sample_at(x0, y0, z0);
                            let c100 = sample_at(x1, y0, z0);
                            let c010 = sample_at(x0, y1, z0);
                            let c110 = sample_at(x1, y1, z0);
                            let c001 = sample_at(x0, y0, z1);
                            let c101 = sample_at(x1, y0, z1);
                            let c011 = sample_at(x0, y1, z1);
                            let c111 = sample_at(x1, y1, z1);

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
impl VolumeSource for ZarrMdioSource {
    fn id(&self) -> u64 {
        self.id
    }

    fn uri(&self) -> &str {
        &self.uri
    }

    fn backend_label(&self) -> &'static str {
        self.backend_label
    }

    fn metadata(&self) -> VolumeMetadata {
        VolumeMetadata {
            name: self.name.clone(),
            uri: self.uri.clone(),
            ebcdic_text: self.ebcdic_text.clone(),
            bin_header: self.bin_header.clone(),
            n_traces: self.nx * self.ny,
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

    fn is_remote(&self) -> bool {
        self.remote
    }

    fn supports_progressive_preview(&self) -> bool {
        self.remote && self.is_3d && self.max_slice_chunks() > 24
    }

    fn supports_progressive_preview_for_axis(&self, _axis: SliceAxis) -> bool {
        self.supports_progressive_preview()
    }

    fn dataset_kind(&self) -> DatasetKind {
        self.inspection.kind
    }

    fn inspect(&self) -> DatasetInspection {
        self.inspection.clone()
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
        self.run_sync(self.extract_slice_async(
            axis,
            index,
            cut_az_deg,
            cut_dip_deg,
            cut_offset,
            1,
            &cancel,
        ))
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

    #[allow(clippy::too_many_arguments)]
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
            stride.max(1),
            &cancel,
        )
        .await
    }

    fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String> {
        let total = self.nx * self.ny;
        if trace_idx >= total {
            return Err(format!("Trace index {trace_idx} out of range ({total})"));
        }
        let ix = trace_idx / self.ny;
        let iy = trace_idx % self.ny;
        let th = self.synth_trace_header(ix, iy, trace_idx);
        let subset = if self.is_3d {
            ArraySubset::new_with_start_shape(
                vec![ix as u64, iy as u64, 0],
                vec![1, 1, self.nz as u64],
            )
        } else {
            ArraySubset::new_with_start_shape(vec![iy as u64, 0], vec![1, self.nz as u64])
        }
        .map_err(|e| format!("Invalid trace subset: {e}"))?;
        let tr = self.run_sync(read_subset_f32(&self.array, &subset))?;
        Ok((th, tr))
    }

    fn read_trace_headers_page(&self, start: usize, count: usize) -> Result<Vec<TraceHeader>, String> {
        let total = self.nx * self.ny;
        if start >= total || count == 0 {
            return Ok(Vec::new());
        }
        let end = (start + count).min(total);
        let mut out = Vec::with_capacity(end - start);
        for ti in start..end {
            let ix = ti / self.ny;
            let iy = ti % self.ny;
            out.push(self.synth_trace_header(ix, iy, ti));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use object_store::memory::InMemory;
    use zarrs::array::codec::ZfpCodec;
    use zarrs::array::ArrayBuilder;
    use zarrs::filesystem::FilesystemStore;
    use zarrs::group::GroupBuilder;

    #[test]
    fn mdio_v1_in_memory_reads_coords_nan_fill_and_caches_chunks() {
        let dir = std::env::temp_dir().join(format!("vp_mdio_mem_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 32 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let mem = Arc::new(InMemory::new());
        let zstore = Arc::new(AsyncObjectStore::new(mem.clone()));

        let nx = 8usize;
        let ny = 6usize;
        let nz = 16usize;

        rt.block_on(async {
            let root = GroupBuilder::new().build(zstore.clone(), "/").unwrap();
            root.async_store_metadata().await.unwrap();

            // Coordinate arrays
            let il_arr = ArrayBuilder::new(
                vec![nx as u64],
                vec![nx as u64],
                data_type::uint16(),
                0u16,
            )
            .build(zstore.clone(), "/inline")
            .unwrap();
            il_arr.async_store_metadata().await.unwrap();
            let il_vals: Vec<u16> = (0..nx).map(|i| 100 + i as u16 * 2).collect();
            il_arr
                .async_store_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![nx as u64]).unwrap(), il_vals)
                .await
                .unwrap();

            let xl_arr = ArrayBuilder::new(
                vec![ny as u64],
                vec![ny as u64],
                data_type::uint16(),
                0u16,
            )
            .build(zstore.clone(), "/crossline")
            .unwrap();
            xl_arr.async_store_metadata().await.unwrap();
            let xl_vals: Vec<u16> = (0..ny).map(|j| 200 + j as u16 * 5).collect();
            xl_arr
                .async_store_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![ny as u64]).unwrap(), xl_vals)
                .await
                .unwrap();

            let t_arr = ArrayBuilder::new(
                vec![nz as u64],
                vec![nz as u64],
                data_type::float32(),
                0.0f32,
            )
            .build(zstore.clone(), "/time")
            .unwrap();
            t_arr.async_store_metadata().await.unwrap();
            let t_vals: Vec<f32> = (0..nz).map(|k| 10.0 + k as f32 * 4.0).collect();
            t_arr
                .async_store_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![nz as u64]).unwrap(), t_vals)
                .await
                .unwrap();

            // Seismic array at /seismic with NaN fill value
            let seis = ArrayBuilder::new(
                vec![nx as u64, ny as u64, nz as u64],
                vec![4, 3, 8],
                data_type::float32(),
                f32::NAN,
            )
            .build(zstore.clone(), "/seismic")
            .unwrap();
            seis.async_store_metadata().await.unwrap();

            let mut cube = Vec::with_capacity(nx * ny * nz);
            for ix in 0..nx {
                for iy in 0..ny {
                    for iz in 0..nz {
                        if ix == 2 && iy == 3 {
                            cube.push(f32::NAN);
                        } else {
                            cube.push((ix * 100 + iy * 10 + iz) as f32 * 0.5);
                        }
                    }
                }
            }
            seis.async_store_array_subset(
                &ArraySubset::new_with_start_shape(vec![0, 0, 0], vec![nx as u64, ny as u64, nz as u64]).unwrap(),
                cube,
            )
            .await
            .unwrap();
        });

        let storage = make_zarr_storage(
            mem,
            "",
            "s3://mem/test.mdio".to_string(),
            cache.clone(),
            telemetry.clone(),
            true,
        );
        let src = ZarrMdioSource::open_with_storage_sync(
            storage,
            "test.mdio".to_string(),
            "s3://mem/test.mdio".to_string(),
            "S3 Zarr/MDIO",
            true,
            rt.handle().clone(),
        )
        .unwrap();

        let meta = src.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz), (nx, ny, nz));
        assert_eq!(meta.inline_values[0], 100);
        assert_eq!(meta.xline_values[1], 205);
        assert!((meta.t0_ms - 10.0).abs() < 1e-4);
        assert!((meta.dt_ms - 4.0).abs() < 1e-4);

        let il2 = src.read_slice_sync(SliceAxis::Inline, 2, 0.0, 0.0, 0.0).unwrap();
        assert_eq!((il2.cols, il2.rows), (ny, nz));
        // NaN trace at (2, 3) converted to 0.0
        assert!(il2.data[3 * nz..(3 + 1) * nz].iter().all(|&v| v == 0.0));
        assert!((il2.data[nz + 5] - (215.0 * 0.5)).abs() < 1e-4);

        let bytes_before = telemetry.snapshot().bytes_downloaded;
        assert!(bytes_before > 0);
        // Repeat exact Inline read -> DiskCache hits with 0 new network bytes
        let il2_again = src.read_slice_sync(SliceAxis::Inline, 2, 0.0, 0.0, 0.0).unwrap();
        assert_eq!(il2_again.data, il2.data);
        assert_eq!(telemetry.snapshot().bytes_downloaded, bytes_before);

        let xl1 = src.read_slice_sync(SliceAxis::Crossline, 1, 0.0, 0.0, 0.0).unwrap();
        assert_eq!((xl1.cols, xl1.rows), (nx, nz));
        let ts = src.read_slice_sync(SliceAxis::TimeSlice, 5, 0.0, 0.0, 0.0).unwrap();
        assert_eq!((ts.cols, ts.rows), (nx, ny));
        let cut = src.read_slice_sync(SliceAxis::ArbitraryCut, 0, 35.0, 0.0, 0.0).unwrap();
        assert_eq!(cut.rows, nz);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_zfp_compressed_zarr_round_trip() {
        let dir = std::env::temp_dir().join(format!("vp_zfp_zarr_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let zarr_dir = dir.join("cube_zfp.zarr");
        std::fs::create_dir_all(&zarr_dir).unwrap();

        let store = Arc::new(FilesystemStore::new(&zarr_dir).unwrap());
        let nx = 6usize;
        let ny = 6usize;
        let nz = 12usize;
        let mut builder = ArrayBuilder::new(
            vec![nx as u64, ny as u64, nz as u64],
            vec![4, 4, 8],
            data_type::float32(),
            0.0f32,
        );
        builder.array_to_bytes_codec(Arc::new(ZfpCodec::new_reversible()));
        let arr = builder.build(store, "/").unwrap();
        arr.store_metadata().unwrap();

        let mut cube = Vec::with_capacity(nx * ny * nz);
        for ix in 0..nx {
            for iy in 0..ny {
                for iz in 0..nz {
                    cube.push((ix as f32) * 1.5 - (iy as f32) * 0.75 + (iz as f32) * 0.25);
                }
            }
        }
        arr.store_array_subset(
            &ArraySubset::new_with_start_shape(vec![0, 0, 0], vec![nx as u64, ny as u64, nz as u64]).unwrap(),
            cube,
        )
        .unwrap();

        let cache = CacheManager::new_with_dirs(8 * 1024 * 1024, dir.join("cache"), 16 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let src = ZarrMdioSource::open_local(&zarr_dir, cache, telemetry, rt.handle().clone()).unwrap();
        let meta = src.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz), (nx, ny, nz));

        let il3 = src.read_slice_sync(SliceAxis::Inline, 3, 0.0, 0.0, 0.0).unwrap();
        for iy in 0..ny {
            for iz in 0..nz {
                let expected = 3.0 * 1.5 - (iy as f32) * 0.75 + (iz as f32) * 0.25;
                assert!((il3.data[iy * nz + iz] - expected).abs() < 1e-4);
            }
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "Requires outbound HTTPS to AWS Open Data tgs-opendata-poseidon"]
    fn live_poseidon_mdio_s3() {
        let dir = std::env::temp_dir().join(format!("vp_poseidon_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(32 * 1024 * 1024, dir.clone(), 64 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let cfg = CloudAuthConfig::preset_poseidon_mdio();
        let src = rt
            .block_on(ZarrMdioSource::open_remote(
                &cfg,
                cache,
                telemetry.clone(),
                rt.handle().clone(),
            ))
            .unwrap();
        let meta = src.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz), (3437, 5053, 1501));
        let sl = src.read_slice_sync(SliceAxis::Inline, 1000, 0.0, 0.0, 0.0).unwrap();
        assert_eq!((sl.cols, sl.rows), (5053, 1501));
        assert!(sl.data.iter().any(|&v| v != 0.0 && v.is_finite()));
        assert!(telemetry.snapshot().bytes_downloaded > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "Requires local test-infra SeaweedFS at http://127.0.0.1:9000"]
    fn live_seaweedfs_s3_segy() {
        use crate::cloud::{discover_remote_folder, ObjectStoreByteStore};
        use crate::segy_ooc::SegyOutOfCoreSource;

        let dir = std::env::temp_dir().join(format!("vp_seaweed_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 32 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let mut folder_cfg = CloudAuthConfig::preset_local_seaweedfs();
        folder_cfg.virtual_hosted_style = true;
        folder_cfg.skip_signature = true;
        let discovered = rt.block_on(discover_remote_folder(&folder_cfg)).unwrap();
        let names: Vec<&str> = discovered.iter().map(|i| i.name.as_str()).collect();
        assert!(names.contains(&"f3.sgy"), "missing f3.sgy in {names:?}");
        assert!(
            names.contains(&"synth_50mb.sgy"),
            "missing synth_50mb.sgy in {names:?}"
        );

        let mut cfg = CloudAuthConfig::preset_local_seaweedfs();
        cfg.uri = "s3://seismic-test/synth_50mb.sgy".to_string();
        let (store, path, label) = build_object_store(&cfg).unwrap();
        let byte_store = Arc::new(
            rt.block_on(ObjectStoreByteStore::open(
                store,
                path,
                cfg.uri.clone(),
                label,
                cache.clone(),
                telemetry,
                rt.handle().clone(),
            ))
            .unwrap(),
        );
        let segy = SegyOutOfCoreSource::open(byte_store, "synth_50mb.sgy".into(), cache).unwrap();
        let meta = segy.metadata();
        assert_eq!((meta.nx, meta.ny, meta.nz), (100, 100, 1200));
        let sl = segy.read_slice_sync(SliceAxis::Inline, 50, 0.0, 0.0, 0.0).unwrap();
        assert_eq!((sl.cols, sl.rows), (100, 1200));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "Requires local test-infra fake-gcs-server at http://127.0.0.1:4443"]
    fn live_fake_gcs_segy() {
        use crate::cloud::{discover_remote_folder, ObjectStoreByteStore};
        use crate::segy_ooc::SegyOutOfCoreSource;

        let dir = std::env::temp_dir().join(format!("vp_fakegcs_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 32 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let folder_cfg = CloudAuthConfig::preset_local_fake_gcs();
        let discovered = rt.block_on(discover_remote_folder(&folder_cfg)).unwrap();
        let names: Vec<&str> = discovered.iter().map(|i| i.name.as_str()).collect();
        assert!(names.contains(&"f3.sgy"), "missing f3.sgy in {names:?}");
        assert!(
            names.contains(&"synth_50mb.sgy"),
            "missing synth_50mb.sgy in {names:?}"
        );

        let mut cfg = CloudAuthConfig::preset_local_fake_gcs();
        cfg.uri = "gs://seismic-gcs-test/f3.sgy".to_string();
        let (store, path, label) = build_object_store(&cfg).unwrap();
        let byte_store = Arc::new(
            rt.block_on(ObjectStoreByteStore::open(
                store,
                path,
                cfg.uri.clone(),
                label,
                cache.clone(),
                telemetry,
                rt.handle().clone(),
            ))
            .unwrap(),
        );
        let segy = SegyOutOfCoreSource::open(byte_store, "f3.sgy".into(), cache).unwrap();
        assert!(segy.metadata().n_traces > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn zarr_chunked_slice_streaming_and_strided_preview() {
        let dir = std::env::temp_dir().join(format!("vp_zarr_chunk_stream_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = CacheManager::new_with_dirs(16 * 1024 * 1024, dir.clone(), 32 * 1024 * 1024);
        let telemetry = NetworkTelemetry::new();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();

        let mem = Arc::new(InMemory::new());
        let zstore = Arc::new(AsyncObjectStore::new(mem.clone()));
        // 12x12x24 with 2x2x4 chunks -> 6x6 = 36 chunks (>24) on TimeSlice, 6x6 = 36 on Inline/Crossline
        let (nx, ny, nz) = (12usize, 12usize, 24usize);
        let values: Vec<f32> = (0..(nx * ny * nz))
            .map(|i| ((i % 97) as f32) * 0.1 - 4.0)
            .collect();

        rt.block_on(async {
            let root = GroupBuilder::new().build(zstore.clone(), "/").unwrap();
            root.async_store_metadata().await.unwrap();
            let arr = ArrayBuilder::new(
                vec![nx as u64, ny as u64, nz as u64],
                vec![2, 2, 4],
                data_type::float32(),
                0.0f32,
            )
            .build(zstore.clone(), "/seismic")
            .unwrap();
            arr.async_store_metadata().await.unwrap();
            arr.async_store_array_subset(
                &ArraySubset::new_with_shape(vec![nx as u64, ny as u64, nz as u64]),
                &values,
            )
            .await
            .unwrap();
        });

        let storage = make_zarr_storage(mem, "", "mem://chunked.zarr".into(), cache, telemetry, true);
        let src = ZarrMdioSource::open_with_storage_sync(
            storage,
            "chunked.zarr".into(),
            "mem://chunked.zarr".into(),
            "S3 Zarr/MDIO",
            true,
            rt.handle().clone(),
        )
        .unwrap();
        assert!(src.supports_progressive_preview());
        assert!(src.supports_progressive_preview_for_axis(SliceAxis::Inline));

        let cancel = CancelToken::new();
        for (axis, idx) in [
            (SliceAxis::Inline, 5),
            (SliceAxis::Crossline, 7),
            (SliceAxis::TimeSlice, 11),
        ] {
            let sl = rt
                .block_on(src.read_slice(axis, idx, 0.0, 0.0, 0.0, cancel.clone()))
                .unwrap();
            let subset = match axis {
                SliceAxis::Inline => {
                    ArraySubset::new_with_start_shape(vec![idx as u64, 0, 0], vec![1, ny as u64, nz as u64])
                }
                SliceAxis::Crossline => {
                    ArraySubset::new_with_start_shape(vec![0, idx as u64, 0], vec![nx as u64, 1, nz as u64])
                }
                SliceAxis::TimeSlice => {
                    ArraySubset::new_with_start_shape(vec![0, 0, idx as u64], vec![nx as u64, ny as u64, 1])
                }
                SliceAxis::ArbitraryCut => unreachable!(),
            }
            .unwrap();
            let ref_vals = rt.block_on(read_subset_f32(&src.array, &subset)).unwrap();
            assert_eq!(sl.data, ref_vals);

            let prev = rt
                .block_on(src.read_slice_strided(axis, idx, 0.0, 0.0, 0.0, 4, cancel.clone()))
                .unwrap();
            assert_eq!((prev.cols, prev.rows, prev.data.len()), (sl.cols, sl.rows, sl.data.len()));
            assert!(prev.data.iter().all(|v| v.is_finite()));
            assert!(prev.data.iter().any(|&v| v != 0.0));
        }

        let cut = rt
            .block_on(src.read_slice_strided(SliceAxis::ArbitraryCut, 0, 30.0, 0.0, 0.0, 1, cancel))
            .unwrap();
        assert!(cut.data.iter().any(|&v| v != 0.0));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
