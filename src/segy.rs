use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Standard IBM037 / EBCDIC to ASCII lookup table (256 bytes).
const EBCDIC_TO_ASCII: [u8; 256] = [
    0x00, 0x01, 0x02, 0x03, 0x9C, 0x09, 0x86, 0x7F, 0x97, 0x8D, 0x8E, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x9D, 0x85, 0x08, 0x87, 0x18, 0x19, 0x92, 0x8F, 0x1C, 0x1D, 0x1E, 0x1F,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x0A, 0x17, 0x1B, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x05, 0x06, 0x07,
    0x90, 0x91, 0x16, 0x93, 0x94, 0x95, 0x96, 0x04, 0x98, 0x99, 0x9A, 0x9B, 0x14, 0x15, 0x9E, 0x1A,
    0x20, 0xA0, 0xE2, 0xE4, 0xE0, 0xE1, 0xE3, 0xE5, 0xE7, 0xF1, 0xA2, 0x2E, 0x3C, 0x28, 0x2B, 0x7C,
    0x26, 0xE9, 0xEA, 0xEB, 0xE8, 0xED, 0xEE, 0xEF, 0xEC, 0xDF, 0x21, 0x24, 0x2A, 0x29, 0x3B, 0x5E,
    0x2D, 0x2F, 0xC2, 0xC4, 0xC0, 0xC1, 0xC3, 0xC5, 0xC7, 0xD1, 0xA6, 0x2C, 0x25, 0x5F, 0x3E, 0x3F,
    0xF8, 0xC9, 0xCA, 0xCB, 0xC8, 0xCD, 0xCE, 0xCF, 0xCC, 0x60, 0x3A, 0x23, 0x40, 0x27, 0x3D, 0x22,
    0xD8, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0xAB, 0xBB, 0xF0, 0xFD, 0xFE, 0xB1,
    0xB0, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0xAA, 0xBA, 0xE6, 0xB8, 0xC6, 0xA4,
    0xB5, 0x7E, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0xA1, 0xBF, 0xD0, 0x5B, 0xDE, 0xAE,
    0xAC, 0xA3, 0xA5, 0xB7, 0xA9, 0xA7, 0xB6, 0xBC, 0xBD, 0xBE, 0xDD, 0xA8, 0xAF, 0x5D, 0xB4, 0xD7,
    0x7B, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0xAD, 0xF4, 0xF6, 0xF2, 0xF3, 0xF5,
    0x7D, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0xB9, 0xFB, 0xFC, 0xF9, 0xFA, 0xFF,
    0x5C, 0xF7, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0xB2, 0xD4, 0xD6, 0xD2, 0xD3, 0xD5,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0xB3, 0xDB, 0xDC, 0xD9, 0xDA, 0x9F,
];

pub fn ebcdic_to_ascii(buf: &[u8]) -> String {
    let mut out = String::with_capacity(buf.len() + 40);
    for (i, &b) in buf.iter().enumerate() {
        let ch = EBCDIC_TO_ASCII[b as usize];
        let c = if (0x20..=0x7E).contains(&ch) {
            ch as char
        } else {
            ' '
        };
        out.push(c);
        if (i + 1) % 80 == 0 && i + 1 < buf.len() {
            out.push('\n');
        }
    }
    out
}

pub fn ascii_to_ebcdic(text: &str) -> [u8; 3200] {
    let mut rev = [0x40u8; 256]; // EBCDIC space
    for (eb, &asc) in EBCDIC_TO_ASCII.iter().enumerate() {
        if (0x20..=0x7E).contains(&asc) {
            rev[asc as usize] = eb as u8;
        }
    }
    let mut out = [0x40u8; 3200];
    let mut lines = text.lines();
    for row in 0..40 {
        if let Some(line) = lines.next() {
            for (col, b) in line.bytes().take(80).enumerate() {
                out[row * 80 + col] = rev[b as usize];
            }
        }
    }
    out
}

/// Convert 32-bit IBM System/360 floating point (big-endian u32) to IEEE 754 f32.
pub fn ibm_to_ieee(ibm: u32) -> f32 {
    if ibm == 0 {
        return 0.0;
    }
    let sign = if (ibm >> 31) != 0 { -1.0f32 } else { 1.0f32 };
    let exp = ((ibm >> 24) & 0x7F) as i32 - 64;
    let frac = (ibm & 0x00FF_FFFF) as f32 / 16_777_216.0;
    sign * frac * 16.0f32.powi(exp)
}

pub fn ieee_to_ibm(val: f32) -> u32 {
    if val == 0.0 || !val.is_finite() {
        return 0;
    }
    let sign = if val < 0.0 { 0x8000_0000u32 } else { 0 };
    let mut abs_v = val.abs();
    let mut exp: i32 = 64;
    while abs_v >= 1.0 && exp < 127 {
        abs_v /= 16.0;
        exp += 1;
    }
    while abs_v < (1.0 / 16.0) && exp > 0 {
        abs_v *= 16.0;
        exp -= 1;
    }
    let frac = (abs_v * 16_777_216.0).round().clamp(0.0, 16_777_215.0) as u32;
    sign | (((exp as u32) & 0x7F) << 24) | (frac & 0x00FF_FFFF)
}

#[inline]
fn read_i16_be(b: &[u8], off: usize) -> i16 {
    i16::from_be_bytes([b[off], b[off + 1]])
}

#[inline]
fn read_i32_be(b: &[u8], off: usize) -> i32 {
    i32::from_be_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[inline]
fn write_i16_be(b: &mut [u8], off: usize, v: i16) {
    b[off..off + 2].copy_from_slice(&v.to_be_bytes());
}

#[inline]
fn write_i32_be(b: &mut [u8], off: usize, v: i32) {
    b[off..off + 4].copy_from_slice(&v.to_be_bytes());
}

#[derive(Clone, Debug)]
pub struct BinaryHeader {
    pub raw: [u8; 400],
    pub job_id: i32,
    pub line_number: i32,
    pub reel_number: i32,
    pub traces_per_ensemble: i16,
    pub aux_traces_per_ensemble: i16,
    pub sample_interval_us: i16,
    pub orig_sample_interval_us: i16,
    pub samples_per_trace: i16,
    pub orig_samples_per_trace: i16,
    pub data_sample_format: i16,
    pub ensemble_fold: i16,
    pub sorting_code: i16,
    pub measurement_system: i16,
    pub segy_revision: i16,
    pub fixed_length_flag: i16,
}

impl Default for BinaryHeader {
    fn default() -> Self {
        Self {
            raw: [0u8; 400],
            job_id: 1,
            line_number: 1,
            reel_number: 1,
            traces_per_ensemble: 1,
            aux_traces_per_ensemble: 0,
            sample_interval_us: 2000,
            orig_sample_interval_us: 2000,
            samples_per_trace: 250,
            orig_samples_per_trace: 250,
            data_sample_format: 5, // IEEE float32
            ensemble_fold: 1,
            sorting_code: 4, // horizontally stacked
            measurement_system: 1, // meters
            segy_revision: 0x0100,
            fixed_length_flag: 1,
        }
    }
}

impl BinaryHeader {
    pub fn from_bytes(raw: [u8; 400]) -> Self {
        Self {
            job_id: read_i32_be(&raw, 0),
            line_number: read_i32_be(&raw, 4),
            reel_number: read_i32_be(&raw, 8),
            traces_per_ensemble: read_i16_be(&raw, 12),
            aux_traces_per_ensemble: read_i16_be(&raw, 14),
            sample_interval_us: read_i16_be(&raw, 16),
            orig_sample_interval_us: read_i16_be(&raw, 18),
            samples_per_trace: read_i16_be(&raw, 20),
            orig_samples_per_trace: read_i16_be(&raw, 22),
            data_sample_format: read_i16_be(&raw, 24),
            ensemble_fold: read_i16_be(&raw, 26),
            sorting_code: read_i16_be(&raw, 28),
            measurement_system: read_i16_be(&raw, 54),
            segy_revision: read_i16_be(&raw, 300),
            fixed_length_flag: read_i16_be(&raw, 302),
            raw,
        }
    }

    pub fn sync_to_raw(&mut self) {
        write_i32_be(&mut self.raw, 0, self.job_id);
        write_i32_be(&mut self.raw, 4, self.line_number);
        write_i32_be(&mut self.raw, 8, self.reel_number);
        write_i16_be(&mut self.raw, 12, self.traces_per_ensemble);
        write_i16_be(&mut self.raw, 14, self.aux_traces_per_ensemble);
        write_i16_be(&mut self.raw, 16, self.sample_interval_us);
        write_i16_be(&mut self.raw, 18, self.orig_sample_interval_us);
        write_i16_be(&mut self.raw, 20, self.samples_per_trace);
        write_i16_be(&mut self.raw, 22, self.orig_samples_per_trace);
        write_i16_be(&mut self.raw, 24, self.data_sample_format);
        write_i16_be(&mut self.raw, 26, self.ensemble_fold);
        write_i16_be(&mut self.raw, 28, self.sorting_code);
        write_i16_be(&mut self.raw, 54, self.measurement_system);
        write_i16_be(&mut self.raw, 300, self.segy_revision);
        write_i16_be(&mut self.raw, 302, self.fixed_length_flag);
    }
}

#[derive(Clone, Debug)]
pub struct TraceHeader {
    pub raw: [u8; 240],
    pub trace_seq_line: i32,
    pub trace_seq_file: i32,
    pub field_record: i32,
    pub trace_number: i32,
    pub cdp: i32,
    pub cdp_trace: i32,
    pub trace_id_code: i16,
    pub offset: i32,
    pub receiver_elev: i32,
    pub source_elev: i32,
    pub coord_scalar: i16,
    pub source_x: i32,
    pub source_y: i32,
    pub group_x: i32,
    pub group_y: i32,
    pub delay_recording_ms: i16,
    pub sample_count: i16,
    pub sample_interval_us: i16,
    pub cdp_x: i32,
    pub cdp_y: i32,
    pub inline_no: i32,
    pub crossline_no: i32,
}

impl Default for TraceHeader {
    fn default() -> Self {
        Self {
            raw: [0u8; 240],
            trace_seq_line: 1,
            trace_seq_file: 1,
            field_record: 1,
            trace_number: 1,
            cdp: 1,
            cdp_trace: 1,
            trace_id_code: 1,
            offset: 0,
            receiver_elev: 0,
            source_elev: 0,
            coord_scalar: 1,
            source_x: 0,
            source_y: 0,
            group_x: 0,
            group_y: 0,
            delay_recording_ms: 0,
            sample_count: 250,
            sample_interval_us: 2000,
            cdp_x: 0,
            cdp_y: 0,
            inline_no: 1,
            crossline_no: 1,
        }
    }
}

impl TraceHeader {
    pub fn from_bytes(raw: [u8; 240]) -> Self {
        Self {
            trace_seq_line: read_i32_be(&raw, 0),
            trace_seq_file: read_i32_be(&raw, 4),
            field_record: read_i32_be(&raw, 8),
            trace_number: read_i32_be(&raw, 12),
            cdp: read_i32_be(&raw, 20),
            cdp_trace: read_i32_be(&raw, 24),
            trace_id_code: read_i16_be(&raw, 28),
            offset: read_i32_be(&raw, 36),
            receiver_elev: read_i32_be(&raw, 40),
            source_elev: read_i32_be(&raw, 44),
            coord_scalar: read_i16_be(&raw, 70),
            source_x: read_i32_be(&raw, 72),
            source_y: read_i32_be(&raw, 76),
            group_x: read_i32_be(&raw, 80),
            group_y: read_i32_be(&raw, 84),
            delay_recording_ms: read_i16_be(&raw, 108),
            sample_count: read_i16_be(&raw, 114),
            sample_interval_us: read_i16_be(&raw, 116),
            cdp_x: read_i32_be(&raw, 180),
            cdp_y: read_i32_be(&raw, 184),
            inline_no: read_i32_be(&raw, 188),
            crossline_no: read_i32_be(&raw, 192),
            raw,
        }
    }

    pub fn sync_to_raw(&mut self) {
        write_i32_be(&mut self.raw, 0, self.trace_seq_line);
        write_i32_be(&mut self.raw, 4, self.trace_seq_file);
        write_i32_be(&mut self.raw, 8, self.field_record);
        write_i32_be(&mut self.raw, 12, self.trace_number);
        write_i32_be(&mut self.raw, 20, self.cdp);
        write_i32_be(&mut self.raw, 24, self.cdp_trace);
        write_i16_be(&mut self.raw, 28, self.trace_id_code);
        write_i32_be(&mut self.raw, 36, self.offset);
        write_i32_be(&mut self.raw, 40, self.receiver_elev);
        write_i32_be(&mut self.raw, 44, self.source_elev);
        write_i16_be(&mut self.raw, 70, self.coord_scalar);
        write_i32_be(&mut self.raw, 72, self.source_x);
        write_i32_be(&mut self.raw, 76, self.source_y);
        write_i32_be(&mut self.raw, 80, self.group_x);
        write_i32_be(&mut self.raw, 84, self.group_y);
        write_i16_be(&mut self.raw, 108, self.delay_recording_ms);
        write_i16_be(&mut self.raw, 114, self.sample_count);
        write_i16_be(&mut self.raw, 116, self.sample_interval_us);
        write_i32_be(&mut self.raw, 180, self.cdp_x);
        write_i32_be(&mut self.raw, 184, self.cdp_y);
        write_i32_be(&mut self.raw, 188, self.inline_no);
        write_i32_be(&mut self.raw, 192, self.crossline_no);
    }

    pub fn scaled_xy(&self) -> (f64, f64) {
        let s = if self.coord_scalar > 0 {
            self.coord_scalar as f64
        } else if self.coord_scalar < 0 {
            1.0 / ((-self.coord_scalar) as f64)
        } else {
            1.0
        };
        let (x, y) = if self.cdp_x != 0 || self.cdp_y != 0 {
            (self.cdp_x as f64, self.cdp_y as f64)
        } else {
            (self.source_x as f64, self.source_y as f64)
        };
        (x * s, y * s)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliceAxis {
    Inline = 0,
    Crossline = 1,
    TimeSlice = 2,
    ArbitraryCut = 3,
}

impl SliceAxis {
    pub fn label(self) -> &'static str {
        match self {
            SliceAxis::Inline => "Inline",
            SliceAxis::Crossline => "Crossline",
            SliceAxis::TimeSlice => "Z Slice",
            SliceAxis::ArbitraryCut => "Arbitrary Cut",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeaderPlotField {
    Offset,
    CdpX,
    Elevation,
    InlineOrXline,
    TraceId,
}

impl HeaderPlotField {
    pub fn label(self) -> &'static str {
        match self {
            HeaderPlotField::Offset => "Offset (m)",
            HeaderPlotField::CdpX => "CDP X",
            HeaderPlotField::Elevation => "Elevation (m)",
            HeaderPlotField::InlineOrXline => "Inline / Xline",
            HeaderPlotField::TraceId => "Trace Seq",
        }
    }
}

#[derive(Clone)]
pub struct Slice2D {
    pub cols: usize,
    pub rows: usize,
    /// Row-major or col-major? `data[col * rows + row]` (trace-major for fast column drawing)
    pub data: Vec<f32>,
    pub col_labels: Vec<i32>,
    pub headers: Vec<TraceHeader>,
    pub row_start_ms: f32,
    pub row_step_ms: f32,
    pub is_time_slice: bool,
    pub col_axis_title: String,
    pub row_axis_title: String,
}

#[derive(Clone)]
pub struct SeismicVolume {
    pub name: String,
    pub file_path: Option<PathBuf>,
    pub ebcdic_text: String,
    pub bin_header: BinaryHeader,
    pub trace_headers: Vec<TraceHeader>,
    /// Flat trace-major array: `traces[trace_idx * nz + sample_idx]`
    pub samples: Vec<f32>,
    pub n_traces: usize,
    pub nz: usize,
    pub nx: usize,
    pub ny: usize,
    pub inline_values: Vec<i32>,
    pub xline_values: Vec<i32>,
    /// Maps `ix * ny + iy` -> `Option<trace_idx>`
    pub grid: Vec<Option<usize>>,
    pub dt_ms: f32,
    pub t0_ms: f32,
    pub is_3d: bool,
    pub min_amp: f32,
    pub max_amp: f32,
    pub rms_amp: f32,
    pub gain: f32,
    pub custom_clip: bool,
    pub clip_min: f32,
    pub clip_max: f32,
    pub visible: bool,
    pub accent_color: [u8; 3],
}

impl SeismicVolume {
    pub fn recompute_stats(&mut self) {
        if self.samples.is_empty() {
            self.min_amp = -1.0;
            self.max_amp = 1.0;
            self.rms_amp = 0.0;
            return;
        }
        let mut mn = f32::INFINITY;
        let mut mx = f32::NEG_INFINITY;
        let mut sum_sq = 0.0f64;
        for &v in &self.samples {
            if v.is_finite() {
                if v < mn {
                    mn = v;
                }
                if v > mx {
                    mx = v;
                }
                sum_sq += (v as f64) * (v as f64);
            }
        }
        self.min_amp = if mn.is_finite() { mn } else { -1.0 };
        self.max_amp = if mx.is_finite() { mx } else { 1.0 };
        self.rms_amp = (sum_sq / (self.samples.len() as f64)).sqrt() as f32;
        if !self.custom_clip {
            self.clip_min = self.min_amp;
            self.clip_max = self.max_amp;
        }
    }

    pub fn build_grid(&mut self) {
        let mut il_set = BTreeSet::new();
        let mut xl_set = BTreeSet::new();
        for h in &self.trace_headers {
            il_set.insert(h.inline_no);
            xl_set.insert(h.crossline_no);
        }
        if il_set.len() > 1 && xl_set.len() > 1 {
            self.is_3d = true;
            self.inline_values = il_set.into_iter().collect();
            self.xline_values = xl_set.into_iter().collect();
            self.nx = self.inline_values.len();
            self.ny = self.xline_values.len();
            self.grid = vec![None; self.nx * self.ny];
            for (ti, h) in self.trace_headers.iter().enumerate() {
                if let (Ok(ix), Ok(iy)) = (
                    self.inline_values.binary_search(&h.inline_no),
                    self.xline_values.binary_search(&h.crossline_no),
                ) {
                    self.grid[ix * self.ny + iy] = Some(ti);
                }
            }
        } else {
            self.is_3d = false;
            self.nx = 1;
            self.ny = self.n_traces.max(1);
            self.inline_values = vec![1];
            self.xline_values = (1..=self.n_traces as i32).collect();
            self.grid = (0..self.n_traces).map(Some).collect();
        }
    }

    #[inline]
    pub fn sample_at(&self, ix: usize, iy: usize, iz: usize) -> f32 {
        if ix >= self.nx || iy >= self.ny || iz >= self.nz {
            return 0.0;
        }
        if let Some(ti) = self.grid[ix * self.ny + iy] {
            self.samples[ti * self.nz + iz]
        } else {
            0.0
        }
    }

    /// Trilinear sample in normalized cube coordinates u, v, w in [0, 1].
    pub fn sample_trilinear(&self, u: f32, v: f32, w: f32) -> f32 {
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

    pub fn extract_slice(&self, axis: SliceAxis, index: usize, cut_az_deg: f32, cut_dip_deg: f32, cut_offset: f32) -> Slice2D {
        match axis {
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
        }
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Failed to open file: {e}"))?;
        let file_len = file.metadata().map(|m| m.len()).unwrap_or(0);
        if file_len < 3600 {
            return Err("File is smaller than 3600-byte SEG-Y header.".to_string());
        }
        let mut reader = BufReader::new(file);

        let mut ebcdic_buf = [0u8; 3200];
        reader
            .read_exact(&mut ebcdic_buf)
            .map_err(|e| format!("Failed to read EBCDIC header: {e}"))?;
        let ebcdic_text = ebcdic_to_ascii(&ebcdic_buf);

        let mut bin_buf = [0u8; 400];
        reader
            .read_exact(&mut bin_buf)
            .map_err(|e| format!("Failed to read binary header: {e}"))?;
        let bin_header = BinaryHeader::from_bytes(bin_buf);

        let ns = (bin_header.samples_per_trace.max(1)) as usize;
        let dt_us = if bin_header.sample_interval_us > 0 {
            bin_header.sample_interval_us as f32
        } else {
            2000.0
        };
        let dt_ms = dt_us / 1000.0;
        let fmt = bin_header.data_sample_format;
        let bytes_per_sample = match fmt {
            1 | 2 | 5 => 4usize,
            3 => 2usize,
            8 => 1usize,
            _ => return Err(format!("Unsupported SEG-Y sample format code: {fmt}")),
        };

        let trace_bytes = 240 + ns * bytes_per_sample;
        let est_traces = ((file_len - 3600) as usize) / trace_bytes;

        let mut trace_headers = Vec::with_capacity(est_traces);
        let mut samples = Vec::with_capacity(est_traces * ns);
        let mut th_buf = [0u8; 240];
        let mut data_buf = vec![0u8; ns * bytes_per_sample];

        while reader.read_exact(&mut th_buf).is_ok() {
            if reader.read_exact(&mut data_buf).is_err() {
                break;
            }
            let th = TraceHeader::from_bytes(th_buf);
            trace_headers.push(th);
            match fmt {
                1 => {
                    for chunk in data_buf.chunks_exact(4) {
                        let u = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                        samples.push(ibm_to_ieee(u));
                    }
                }
                2 => {
                    for chunk in data_buf.chunks_exact(4) {
                        samples.push(i32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f32);
                    }
                }
                3 => {
                    for chunk in data_buf.chunks_exact(2) {
                        samples.push(i16::from_be_bytes([chunk[0], chunk[1]]) as f32);
                    }
                }
                5 => {
                    for chunk in data_buf.chunks_exact(4) {
                        samples.push(f32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
                    }
                }
                8 => {
                    for &b in &data_buf {
                        samples.push((b as i8) as f32);
                    }
                }
                _ => unreachable!(),
            }
        }

        if trace_headers.is_empty() {
            return Err("No traces found in SEG-Y file.".to_string());
        }

        let t0_ms = trace_headers[0].delay_recording_ms as f32;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("dataset.sgy")
            .to_string();

        let n_traces = trace_headers.len();
        let mut vol = Self {
            name,
            file_path: Some(path.to_path_buf()),
            ebcdic_text,
            bin_header,
            trace_headers,
            samples,
            n_traces,
            nz: ns,
            nx: 1,
            ny: n_traces,
            inline_values: vec![1],
            xline_values: Vec::new(),
            grid: Vec::new(),
            dt_ms,
            t0_ms,
            is_3d: false,
            min_amp: -1.0,
            max_amp: 1.0,
            rms_amp: 0.0,
            gain: 1.0,
            custom_clip: false,
            clip_min: -1.0,
            clip_max: 1.0,
            visible: true,
            accent_color: [0x00, 0x4C, 0x97],
        };
        vol.build_grid();
        vol.recompute_stats();
        Ok(vol)
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let file = File::create(path).map_err(|e| format!("Failed to create file: {e}"))?;
        let mut writer = BufWriter::new(file);

        let ebcdic = ascii_to_ebcdic(&self.ebcdic_text);
        writer
            .write_all(&ebcdic)
            .map_err(|e| format!("Write EBCDIC error: {e}"))?;

        let mut bin = self.bin_header.clone();
        bin.samples_per_trace = self.nz as i16;
        bin.sample_interval_us = (self.dt_ms * 1000.0).round() as i16;
        bin.data_sample_format = 5; // Save as IEEE float32 for precision
        bin.sync_to_raw();
        writer
            .write_all(&bin.raw)
            .map_err(|e| format!("Write binary header error: {e}"))?;

        for (ti, th) in self.trace_headers.iter().enumerate() {
            let mut th_copy = th.clone();
            th_copy.sample_count = self.nz as i16;
            th_copy.sample_interval_us = bin.sample_interval_us;
            th_copy.sync_to_raw();
            writer
                .write_all(&th_copy.raw)
                .map_err(|e| format!("Write trace header error: {e}"))?;
            let start = ti * self.nz;
            for &v in &self.samples[start..start + self.nz] {
                writer
                    .write_all(&v.to_be_bytes())
                    .map_err(|e| format!("Write sample error: {e}"))?;
            }
        }
        writer.flush().map_err(|e| format!("Flush error: {e}"))?;
        Ok(())
    }

    /// Generate a realistic 3D synthetic seismic cube (48x48x250 @ 2ms) with anticline, fault, and bright spot.
    pub fn generate_demo_cube() -> Self {
        let nx = 48usize;
        let ny = 48usize;
        let nz = 250usize;
        let dt_ms = 2.0f32;
        let n_traces = nx * ny;
        let mut samples = vec![0.0f32; n_traces * nz];
        let mut trace_headers = Vec::with_capacity(n_traces);

        let ricker = |t_ms: f32, f0: f32| -> f32 {
            let u = std::f32::consts::PI * f0 * (t_ms / 1000.0);
            let u2 = u * u;
            (1.0 - 2.0 * u2) * (-u2).exp()
        };

        let mut seq = 1i32;
        for ix in 0..nx {
            for iy in 0..ny {
                let u = ix as f32 / (nx - 1) as f32;
                let v = iy as f32 / (ny - 1) as f32;
                let ti = ix * ny + iy;

                // Fault plane running diagonally across cube
                let fault_shift = if (u + 0.4 * v) > 0.72 { 28.0 } else { 0.0 };
                // Anticline dome centered at (0.45, 0.52)
                let du = u - 0.45;
                let dv = v - 0.52;
                let dome = -36.0 * (-(du * du + dv * dv) / 0.10).exp();

                // 5 geological horizons in ms
                let h1 = 90.0 + 18.0 * u + 8.0 * v;
                let h2 = 165.0 + dome * 0.6 + 12.0 * u;
                let h3 = 245.0 + dome + fault_shift * 0.6;
                let h4 = 335.0 + dome * 1.15 + fault_shift + 10.0 * (v - 0.5);
                let h5 = 425.0 + 14.0 * u - 10.0 * v + fault_shift;

                // Bright spot amplitude anomaly on h3 crest
                let bright = 1.0 + 1.45 * (-((du * du + dv * dv) / 0.035)).exp();

                let base = ti * nz;
                for iz in 0..nz {
                    let t = iz as f32 * dt_ms;
                    let mut amp = 0.0f32;
                    amp += 0.65 * ricker(t - h1, 28.0);
                    amp -= 0.75 * ricker(t - h2, 26.0);
                    amp += 0.95 * bright * ricker(t - h3, 24.0);
                    amp -= 0.85 * ricker(t - h4, 22.0);
                    amp += 0.70 * ricker(t - h5, 20.0);

                    // Subtle dipping diffraction / noise
                    let hash = ((ix * 73856093) ^ (iy * 19349663) ^ (iz * 83492791)) as u32;
                    let noise = (((hash % 1000) as f32) / 500.0 - 1.0) * 0.035;
                    samples[base + iz] = amp + noise;
                }

                let il = 100 + ix as i32;
                let xl = 200 + iy as i32;
                let cdp_x = 450_000 + (ix as i32) * 25;
                let cdp_y = 6_120_000 + (iy as i32) * 25;
                let elev = (120.0 + 18.0 * (u * 3.1).sin() + 10.0 * (v * 2.5).cos()) as i32;

                let mut th = TraceHeader {
                    trace_seq_line: seq,
                    trace_seq_file: seq,
                    field_record: 1000 + ix as i32,
                    trace_number: iy as i32 + 1,
                    cdp: seq,
                    cdp_trace: 1,
                    trace_id_code: 1,
                    offset: ((u - 0.5).abs() * 1200.0 + (v - 0.5).abs() * 800.0) as i32,
                    receiver_elev: elev,
                    source_elev: elev + 5,
                    coord_scalar: 1,
                    source_x: cdp_x,
                    source_y: cdp_y,
                    group_x: cdp_x,
                    group_y: cdp_y,
                    delay_recording_ms: 0,
                    sample_count: nz as i16,
                    sample_interval_us: (dt_ms * 1000.0) as i16,
                    cdp_x,
                    cdp_y,
                    inline_no: il,
                    crossline_no: xl,
                    raw: [0u8; 240],
                };
                th.sync_to_raw();
                trace_headers.push(th);
                seq += 1;
            }
        }

        let mut bin_header = BinaryHeader::default();
        bin_header.sample_interval_us = 2000;
        bin_header.samples_per_trace = nz as i16;
        bin_header.sync_to_raw();

        let ebcdic_text = [
            "C 1 CLIENT: VISCOPUPPYVIEWER              SURVEY: 3D DEMO CUBE                  ",
            "C 2 LINE: IL 100-147 / XL 200-247         FORMAT: IEEE 32-BIT FLOAT             ",
            "C 3 SAMPLE INTERVAL: 2.0 MS               SAMPLES PER TRACE: 250                ",
            "C 4 PROJECTION: UTM ZONE 38N              COORDINATE UNITS: METERS              ",
            "C 5 PROCESSING: 3D POST-STACK MIGRATED VOLUME WITH ANTICLINE & FAULT            ",
        ]
        .join("\n");

        let mut vol = Self {
            name: "demo_3d_cube.sgy".to_string(),
            file_path: None,
            ebcdic_text,
            bin_header,
            trace_headers,
            samples,
            n_traces,
            nz,
            nx,
            ny,
            inline_values: Vec::new(),
            xline_values: Vec::new(),
            grid: Vec::new(),
            dt_ms,
            t0_ms: 0.0,
            is_3d: true,
            min_amp: -1.0,
            max_amp: 1.0,
            rms_amp: 0.3,
            gain: 1.0,
            custom_clip: false,
            clip_min: -1.0,
            clip_max: 1.0,
            visible: true,
            accent_color: [0x00, 0x4C, 0x97],
        };
        vol.build_grid();
        vol.recompute_stats();
        vol
    }

    /// Generate a 2D pre-stack CDP gather with NMO hyperbolas.
    pub fn generate_demo_2d_gather() -> Self {
        let n_traces = 96usize;
        let nz = 350usize;
        let dt_ms = 2.0f32;
        let mut samples = vec![0.0f32; n_traces * nz];
        let mut trace_headers = Vec::with_capacity(n_traces);

        let ricker = |t_ms: f32, f0: f32| -> f32 {
            let u = std::f32::consts::PI * f0 * (t_ms / 1000.0);
            let u2 = u * u;
            (1.0 - 2.0 * u2) * (-u2).exp()
        };

        for ti in 0..n_traces {
            let x_off = ((ti as f32) - 47.5) * 35.0; // -1662m to +1662m
            let base = ti * nz;
            for iz in 0..nz {
                let t = iz as f32 * dt_ms;
                let t1 = (380.0f32.powi(2) + (x_off / 1.85).powi(2)).sqrt();
                let t2 = (490.0f32.powi(2) + (x_off / 2.25).powi(2)).sqrt();
                let t3 = (615.0f32.powi(2) + (x_off / 2.65).powi(2)).sqrt();
                let mut amp = 0.0f32;
                amp += 0.90 * ricker(t - t1, 26.0);
                amp -= 0.70 * ricker(t - t2, 24.0);
                amp += 1.05 * ricker(t - t3, 22.0);
                samples[base + iz] = amp;
            }
            let mut th = TraceHeader {
                trace_seq_line: ti as i32 + 1,
                trace_seq_file: ti as i32 + 1,
                field_record: 500,
                trace_number: ti as i32 + 1,
                cdp: 1001,
                cdp_trace: ti as i32 + 1,
                trace_id_code: 1,
                offset: x_off.round() as i32,
                receiver_elev: 100,
                source_elev: 105,
                coord_scalar: 1,
                source_x: 450_000,
                source_y: 6_120_000,
                group_x: 450_000 + x_off.round() as i32,
                group_y: 6_120_000,
                delay_recording_ms: 0,
                sample_count: nz as i16,
                sample_interval_us: 2000,
                cdp_x: 450_000 + (x_off * 0.5).round() as i32,
                cdp_y: 6_120_000,
                inline_no: 1,
                crossline_no: ti as i32 + 1,
                raw: [0u8; 240],
            };
            th.sync_to_raw();
            trace_headers.push(th);
        }

        let mut bin_header = BinaryHeader::default();
        bin_header.sample_interval_us = 2000;
        bin_header.samples_per_trace = nz as i16;
        bin_header.sync_to_raw();

        let mut vol = Self {
            name: "cdp_gather_2d.sgy".to_string(),
            file_path: None,
            ebcdic_text: "C 1 2D PRE-STACK CDP GATHER (96 TRACES, 2.0 MS)".to_string(),
            bin_header,
            trace_headers,
            samples,
            n_traces,
            nz,
            nx: 1,
            ny: n_traces,
            inline_values: vec![1],
            xline_values: (1..=n_traces as i32).collect(),
            grid: (0..n_traces).map(Some).collect(),
            dt_ms,
            t0_ms: 0.0,
            is_3d: false,
            min_amp: -1.0,
            max_amp: 1.0,
            rms_amp: 0.3,
            gain: 1.0,
            custom_clip: false,
            clip_min: -1.0,
            clip_max: 1.0,
            visible: true,
            accent_color: [0xEB, 0x69, 0x1E],
        };
        vol.recompute_stats();
        vol
    }

    /// Generate a 3D FWI velocity-model iteration (`vp_iter_{iter:03}.sgy`) showing convergence from
    /// a smooth starting gradient toward sharp 3D sedimentary layers, fault, salt dome, and gas pocket.
    pub fn generate_demo_4d_fwi_iteration(iter: usize, total_iters: usize) -> Self {
        let nx = 32usize;
        let ny = 32usize;
        let nz = 128usize;
        let dt_ms = 2.0f32;
        let n_traces = nx * ny;
        let mut samples = vec![0.0f32; n_traces * nz];
        let mut trace_headers = Vec::with_capacity(n_traces);

        let p = if total_iters <= 1 {
            1.0
        } else {
            (iter as f32 / (total_iters - 1) as f32).clamp(0.0, 1.0)
        };
        let p_smooth = p * p * (3.0 - 2.0 * p);
        let smooth_k = 0.25 + 3.75 * p_smooth;
        let ripple_amp = (1.0 - p) * 140.0;

        let mut seq = 1i32;
        for ix in 0..nx {
            let u = ix as f32 / (nx - 1).max(1) as f32;
            for iy in 0..ny {
                let v = iy as f32 / (ny - 1).max(1) as f32;
                let ti = ix * ny + iy;
                let base = ti * nz;

                // 3D salt dome center slightly shifting & sharpening across FWI iterations
                let salt_u = u - (0.56 - 0.04 * (1.0 - p));
                let salt_v = v - 0.52;
                let salt_r2 = (salt_u * salt_u) / (0.045 - 0.018 * p_smooth)
                    + (salt_v * salt_v) / (0.055 - 0.020 * p_smooth);
                let salt_top = 0.42 + 0.14 * salt_r2 + 0.04 * (1.0 - p_smooth);

                // Dipping fault plane across (u, v)
                let fault_signed = (u + 0.35 * v - 0.58) * smooth_k * 8.0;
                let fault_step = 0.5 * (1.0 + fault_signed.tanh());
                let fold = -0.05 * (-((u - 0.40).powi(2) + (v - 0.48).powi(2)) / 0.08).exp();

                // Low-velocity gas reservoir pocket beneath crest at (0.36, 0.46, z=0.44)
                let res_d2 = ((u - 0.36) / 0.14).powi(2) + ((v - 0.46) / 0.16).powi(2);

                for iz in 0..nz {
                    let zn = iz as f32 / (nz - 1) as f32;
                    let mut vp = 1550.0 + 2250.0 * zn;

                    // Sedimentary velocity steps sharpening across iterations
                    let z1 = 0.24 + 0.04 * u + fold * 0.5;
                    let z2 = 0.48 + 0.06 * fault_step + fold;
                    let z3 = 0.72 + 0.08 * fault_step + 0.03 * v;

                    let step1 = 0.5 * (1.0 + ((zn - z1) * 14.0 * smooth_k).tanh());
                    let step2 = 0.5 * (1.0 + ((zn - z2) * 16.0 * smooth_k).tanh());
                    let step3 = 0.5 * (1.0 + ((zn - z3) * 14.0 * smooth_k).tanh());
                    vp += p_smooth * (280.0 * step1 + 420.0 * step2 + 340.0 * step3);

                    // 3D Salt dome high-velocity intrusion
                    let salt_mask = 0.5 * (1.0 + ((zn - salt_top) * 18.0 * smooth_k).tanh());
                    let salt_lat = (-salt_r2 * (0.8 + 1.2 * p_smooth)).exp();
                    vp += (0.25 + 0.75 * p_smooth) * 1450.0 * salt_mask * salt_lat;

                    // 3D Reservoir low-velocity zone focusing in later iterations
                    let res_z = (-((zn - (0.43 + fold)) / (0.09 - 0.045 * p_smooth)).powi(2)).exp();
                    vp -= p_smooth * 780.0 * (-res_d2 * (0.7 + 1.1 * p_smooth)).exp() * res_z;

                    // Decaying early-iteration migration / FWI gradient ripples
                    let ripple = ripple_amp
                        * (zn * 22.0 + u * 9.0 + p * 2.0).sin()
                        * (v * 7.0 - zn * 8.0).cos();
                    samples[base + iz] = (vp + ripple).clamp(1450.0, 5200.0);
                }

                let il = 100 + ix as i32;
                let xl = 200 + iy as i32;
                let cdp_x = 460_000 + (ix as i32) * 25;
                let cdp_y = 6_140_000 + (iy as i32) * 25;
                let mut th = TraceHeader {
                    trace_seq_line: seq,
                    trace_seq_file: seq,
                    field_record: 1000 + ix as i32,
                    trace_number: iy as i32 + 1,
                    cdp: seq,
                    cdp_trace: 1,
                    trace_id_code: 1,
                    offset: 0,
                    receiver_elev: 0,
                    source_elev: 0,
                    coord_scalar: 1,
                    source_x: cdp_x,
                    source_y: cdp_y,
                    group_x: cdp_x,
                    group_y: cdp_y,
                    delay_recording_ms: 0,
                    sample_count: nz as i16,
                    sample_interval_us: (dt_ms * 1000.0) as i16,
                    cdp_x,
                    cdp_y,
                    inline_no: il,
                    crossline_no: xl,
                    raw: [0u8; 240],
                };
                th.sync_to_raw();
                trace_headers.push(th);
                seq += 1;
            }
        }

        let mut bin_header = BinaryHeader::default();
        bin_header.sample_interval_us = 2000;
        bin_header.samples_per_trace = nz as i16;
        bin_header.sync_to_raw();

        let ebcdic_text = format!(
            "C 1 CLIENT: VISCOPUPPYVIEWER              SURVEY: 4D FWI VELOCITY EVOLUTION\n\
             C 2 ITERATION {:03}/{:03}                   MODEL: VP (M/S) IEEE FLOAT\n\
             C 3 GRID: {} IL x {} XL x {} SAMPLES      DT: {:.1} MS",
            iter,
            total_iters.saturating_sub(1),
            nx,
            ny,
            nz,
            dt_ms
        );

        let mut vol = Self {
            name: format!("vp_iter_{iter:03}.sgy"),
            file_path: None,
            ebcdic_text,
            bin_header,
            trace_headers,
            samples,
            n_traces,
            nz,
            nx,
            ny,
            inline_values: Vec::new(),
            xline_values: Vec::new(),
            grid: Vec::new(),
            dt_ms,
            t0_ms: 0.0,
            is_3d: true,
            min_amp: 1450.0,
            max_amp: 5200.0,
            rms_amp: 2800.0,
            gain: 1.0,
            custom_clip: false,
            clip_min: 1450.0,
            clip_max: 5200.0,
            visible: true,
            accent_color: [0x1E, 0x88, 0xE5],
        };
        vol.build_grid();
        vol.recompute_stats();
        vol
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_4d_fwi_iteration_evolves_across_frames() {
        let v0 = SeismicVolume::generate_demo_4d_fwi_iteration(0, 12);
        let v11 = SeismicVolume::generate_demo_4d_fwi_iteration(11, 12);
        assert_eq!(v0.name, "vp_iter_000.sgy");
        assert_eq!(v11.name, "vp_iter_011.sgy");
        assert!(v0.is_3d && v11.is_3d);
        assert_eq!((v0.nx, v0.ny, v0.nz), (32, 32, 128));
        assert!(v0.min_amp >= 1400.0 && v11.max_amp <= 5200.0);
        let max_diff = v0
            .samples
            .iter()
            .zip(v11.samples.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_diff > 400.0, "expected substantial FWI velocity evolution: {max_diff}");
    }
}
