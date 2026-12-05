use std::sync::Arc;

use async_trait::async_trait;

use crate::segy::{Slice2D, SliceAxis, TraceHeader};
use crate::storage::{
    next_volume_id, CancelToken, DatasetInspection, DatasetKind, GeometryStatus, VolumeMetadata,
    VolumeSource,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiffMetric {
    Raw,
    Abs,
    TraceL1,
    TraceL2,
    TraceRms,
}

impl DiffMetric {
    pub const ALL: [DiffMetric; 5] = [
        DiffMetric::Raw,
        DiffMetric::Abs,
        DiffMetric::TraceL1,
        DiffMetric::TraceL2,
        DiffMetric::TraceRms,
    ];

    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            DiffMetric::Raw => "Raw (A - B)",
            DiffMetric::Abs => "Abs |A - B|",
            DiffMetric::TraceL1 => "Per-Trace L1",
            DiffMetric::TraceL2 => "Per-Trace L2",
            DiffMetric::TraceRms => "Per-Trace RMS",
        })
    }
}

pub struct LazyDerivedSource {
    id: u64,
    metric: DiffMetric,
    source_a: Arc<dyn VolumeSource>,
    source_b: Arc<dyn VolumeSource>,
    meta: VolumeMetadata,
}

impl LazyDerivedSource {
    pub fn new(
        name: String,
        metric: DiffMetric,
        source_a: Arc<dyn VolumeSource>,
        source_b: Arc<dyn VolumeSource>,
    ) -> Self {
        let ma = source_a.metadata();
        let mb = source_b.metadata();
        let nt = ma.n_traces.min(mb.n_traces);
        let ns = ma.nz.min(mb.nz);

        // Estimate min/max/rms and sampled values from up to 128 trace pairs without allocating full volume.
        let sample_count = nt.min(128);
        let mut mn = f32::INFINITY;
        let mut mx = f32::NEG_INFINITY;
        let mut sum_sq = 0.0f64;
        let mut count = 0usize;
        let mut sampled_values = Vec::with_capacity(sample_count * ns.min(512));

        for s in 0..sample_count {
            let ti = if sample_count <= 1 {
                0
            } else {
                (s * (nt - 1)) / (sample_count - 1)
            };
            if let (Ok((_, ta)), Ok((_, tb))) = (source_a.read_trace(ti), source_b.read_trace(ti)) {
                let len = ta.len().min(tb.len()).min(ns);
                let val_for_trace = match metric {
                    DiffMetric::Raw | DiffMetric::Abs => None,
                    DiffMetric::TraceL1 => Some(
                        (0..len)
                            .map(|iz| (ta[iz] - tb[iz]).abs())
                            .sum::<f32>(),
                    ),
                    DiffMetric::TraceL2 => Some(
                        (0..len)
                            .map(|iz| {
                                let d = ta[iz] - tb[iz];
                                d * d
                            })
                            .sum::<f32>()
                            .sqrt(),
                    ),
                    DiffMetric::TraceRms => Some(
                        ((0..len)
                            .map(|iz| {
                                let d = ta[iz] - tb[iz];
                                d * d
                            })
                            .sum::<f32>()
                            / (len.max(1) as f32))
                            .sqrt(),
                    ),
                };
                for iz in 0..len {
                    let v = match metric {
                        DiffMetric::Raw => ta[iz] - tb[iz],
                        DiffMetric::Abs => (ta[iz] - tb[iz]).abs(),
                        _ => val_for_trace.unwrap_or(0.0),
                    };
                    if v.is_finite() {
                        if v < mn {
                            mn = v;
                        }
                        if v > mx {
                            mx = v;
                        }
                        sum_sq += (v as f64) * (v as f64);
                        count += 1;
                        if sampled_values.len() < 65_536 && (iz % ((len / 256).max(1)) == 0) {
                            sampled_values.push(v);
                        }
                    }
                }
            }
        }

        let mut meta = ma;
        meta.name = name;
        meta.uri = format!("derived://{}?metric={:?}", meta.uri, metric);
        meta.min_amp = if mn.is_finite() { mn } else { -1.0 };
        meta.max_amp = if mx.is_finite() { mx } else { 1.0 };
        meta.rms_amp = if count > 0 {
            (sum_sq / count as f64).sqrt() as f32
        } else {
            0.0
        };
        meta.sampled_values = sampled_values;

        Self {
            id: next_volume_id(),
            metric,
            source_a,
            source_b,
            meta,
        }
    }

    fn combine_slices(&self, axis: SliceAxis, sa: Slice2D, sb: Slice2D) -> Slice2D {
        let cols = sa.cols.min(sb.cols);
        let rows = sa.rows.min(sb.rows);
        let mut data = vec![0.0f32; cols * rows];

        for c in 0..cols {
            let ba = c * sa.rows;
            let bb = c * sb.rows;
            let bd = c * rows;
            match self.metric {
                DiffMetric::Raw => {
                    for r in 0..rows {
                        data[bd + r] = sa.data[ba + r] - sb.data[bb + r];
                    }
                }
                DiffMetric::Abs => {
                    for r in 0..rows {
                        data[bd + r] = (sa.data[ba + r] - sb.data[bb + r]).abs();
                    }
                }
                DiffMetric::TraceL1 => {
                    if axis == SliceAxis::TimeSlice {
                        for r in 0..rows {
                            data[bd + r] = (sa.data[ba + r] - sb.data[bb + r]).abs();
                        }
                    } else {
                        let l1: f32 = (0..rows)
                            .map(|r| (sa.data[ba + r] - sb.data[bb + r]).abs())
                            .sum();
                        data[bd..bd + rows].fill(l1);
                    }
                }
                DiffMetric::TraceL2 => {
                    if axis == SliceAxis::TimeSlice {
                        for r in 0..rows {
                            data[bd + r] = (sa.data[ba + r] - sb.data[bb + r]).abs();
                        }
                    } else {
                        let l2: f32 = (0..rows)
                            .map(|r| {
                                let d = sa.data[ba + r] - sb.data[bb + r];
                                d * d
                            })
                            .sum::<f32>()
                            .sqrt();
                        data[bd..bd + rows].fill(l2);
                    }
                }
                DiffMetric::TraceRms => {
                    if axis == SliceAxis::TimeSlice {
                        for r in 0..rows {
                            data[bd + r] = (sa.data[ba + r] - sb.data[bb + r]).abs();
                        }
                    } else {
                        let rms: f32 = ((0..rows)
                            .map(|r| {
                                let d = sa.data[ba + r] - sb.data[bb + r];
                                d * d
                            })
                            .sum::<f32>()
                            / (rows.max(1) as f32))
                            .sqrt();
                        data[bd..bd + rows].fill(rms);
                    }
                }
            }
        }

        Slice2D {
            cols,
            rows,
            data,
            col_labels: sa.col_labels.into_iter().take(cols).collect(),
            headers: sa.headers.into_iter().take(cols).collect(),
            row_start_ms: sa.row_start_ms,
            row_step_ms: sa.row_step_ms,
            is_time_slice: sa.is_time_slice,
            col_axis_title: sa.col_axis_title,
            row_axis_title: sa.row_axis_title,
        }
    }
}

#[async_trait]
impl VolumeSource for LazyDerivedSource {
    fn id(&self) -> u64 {
        self.id
    }

    fn uri(&self) -> &str {
        &self.meta.uri
    }

    fn backend_label(&self) -> &'static str {
        "Virtual Diff"
    }

    fn metadata(&self) -> VolumeMetadata {
        self.meta.clone()
    }

    fn geometry_status(&self) -> GeometryStatus {
        self.source_a.geometry_status()
    }

    fn geometry_gen(&self) -> u64 {
        self.source_a
            .geometry_gen()
            .wrapping_add(self.source_b.geometry_gen())
    }

    fn read_slice_sync(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
    ) -> Result<Slice2D, String> {
        let sa = self
            .source_a
            .read_slice_sync(axis, index, cut_az_deg, cut_dip_deg, cut_offset)?;
        let sb = self
            .source_b
            .read_slice_sync(axis, index, cut_az_deg, cut_dip_deg, cut_offset)?;
        Ok(self.combine_slices(axis, sa, sb))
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
        let sa = self
            .source_a
            .read_slice(axis, index, cut_az_deg, cut_dip_deg, cut_offset, cancel.clone())
            .await?;
        let sb = self
            .source_b
            .read_slice(axis, index, cut_az_deg, cut_dip_deg, cut_offset, cancel)
            .await?;
        Ok(self.combine_slices(axis, sa, sb))
    }

    fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String> {
        let (ha, ta) = self.source_a.read_trace(trace_idx)?;
        let (_, tb) = self.source_b.read_trace(trace_idx)?;
        let len = ta.len().min(tb.len());
        let mut out = vec![0.0f32; len];
        match self.metric {
            DiffMetric::Raw => {
                for i in 0..len {
                    out[i] = ta[i] - tb[i];
                }
            }
            DiffMetric::Abs => {
                for i in 0..len {
                    out[i] = (ta[i] - tb[i]).abs();
                }
            }
            DiffMetric::TraceL1 => {
                let l1: f32 = (0..len).map(|i| (ta[i] - tb[i]).abs()).sum();
                out.fill(l1);
            }
            DiffMetric::TraceL2 => {
                let l2: f32 = (0..len)
                    .map(|i| {
                        let d = ta[i] - tb[i];
                        d * d
                    })
                    .sum::<f32>()
                    .sqrt();
                out.fill(l2);
            }
            DiffMetric::TraceRms => {
                let rms: f32 = ((0..len)
                    .map(|i| {
                        let d = ta[i] - tb[i];
                        d * d
                    })
                    .sum::<f32>()
                    / (len.max(1) as f32))
                    .sqrt();
                out.fill(rms);
            }
        }
        Ok((ha, out))
    }

    fn read_trace_headers_page(&self, start: usize, count: usize) -> Result<Vec<TraceHeader>, String> {
        self.source_a.read_trace_headers_page(start, count)
    }

    fn dataset_kind(&self) -> DatasetKind {
        DatasetKind::Derived
    }

    fn inspect(&self) -> DatasetInspection {
        let m = &self.meta;
        let ma = self.source_a.metadata();
        let mb = self.source_b.metadata();
        DatasetInspection {
            kind: DatasetKind::Derived,
            format_summary: format!("Virtual Derived ({}) · {}×{}×{}", self.metric.label(), m.nx, m.ny, m.nz),
            structure_tree: vec![
                ("Metric".to_string(), self.metric.label().to_string()),
                ("Input A".to_string(), format!("{} ({}×{}×{})", ma.name, ma.nx, ma.ny, ma.nz)),
                ("Input B".to_string(), format!("{} ({}×{}×{})", mb.name, mb.nx, mb.ny, mb.nz)),
            ],
            properties: vec![
                ("Metric".to_string(), self.metric.label().to_string()),
                ("Source A URI".to_string(), ma.uri),
                ("Source B URI".to_string(), mb.uri),
                ("Dimensions".to_string(), format!("{} × {} × {}", m.nx, m.ny, m.nz)),
                ("Amplitude Range".to_string(), format!("[{:.4}, {:.4}]", m.min_amp, m.max_amp)),
            ],
            raw_metadata_json: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segy::SeismicVolume;

    #[test]
    fn lazy_derived_computes_all_metrics_without_full_buffer() {
        let va = SeismicVolume::generate_demo_4d_fwi_iteration(0, 4);
        let vb = SeismicVolume::generate_demo_4d_fwi_iteration(3, 4);
        let (_, ta) = va.read_trace(10).unwrap();
        let (_, tb) = vb.read_trace(10).unwrap();

        for metric in DiffMetric::ALL {
            let src = LazyDerivedSource::new(
                "diff".to_string(),
                metric,
                va.source.clone(),
                vb.source.clone(),
            );
            let (_, td) = src.read_trace(10).unwrap();
            assert_eq!(td.len(), ta.len());
            match metric {
                DiffMetric::Raw => assert!((td[5] - (ta[5] - tb[5])).abs() < 1e-5),
                DiffMetric::Abs => assert!((td[5] - (ta[5] - tb[5]).abs()).abs() < 1e-5),
                DiffMetric::TraceL1 => {
                    let expected: f32 = ta.iter().zip(tb.iter()).map(|(a, b)| (a - b).abs()).sum();
                    assert!((td[0] - expected).abs() < 1e-3);
                    assert!((td[td.len() - 1] - expected).abs() < 1e-3);
                }
                DiffMetric::TraceL2 => {
                    let expected: f32 = ta
                        .iter()
                        .zip(tb.iter())
                        .map(|(a, b)| (a - b) * (a - b))
                        .sum::<f32>()
                        .sqrt();
                    assert!((td[0] - expected).abs() < 1e-3);
                }
                DiffMetric::TraceRms => {
                    let expected: f32 = (ta
                        .iter()
                        .zip(tb.iter())
                        .map(|(a, b)| (a - b) * (a - b))
                        .sum::<f32>()
                        / ta.len() as f32)
                        .sqrt();
                    assert!((td[0] - expected).abs() < 1e-3);
                }
            }

            let sl = src.read_slice_sync(SliceAxis::Inline, 5, 0.0, 0.0, 0.0).unwrap();
            assert_eq!(sl.cols, va.ny);
            assert_eq!(sl.rows, va.nz);
        }
    }
}
