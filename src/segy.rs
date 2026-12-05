use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::cache::CacheManager;
use crate::segy_ooc::{MemoryVolumeSource, SegyOutOfCoreSource};
use crate::storage::{open_local_store, GeometryStatus, LocalIoMode, VolumeSource};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Endian {
    #[default]
    Big,
    Little,
}

impl Endian {
    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            Endian::Big => "Big-endian",
            Endian::Little => "Little-endian",
        })
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Endian::Big => "BE",
            Endian::Little => "LE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum EndianChoice {
    #[default]
    Auto,
    Big,
    Little,
}

impl EndianChoice {
    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            EndianChoice::Auto => "Auto",
            EndianChoice::Big => "Big-endian",
            EndianChoice::Little => "Little-endian",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeaderInt {
    I32,
    I16,
}

impl HeaderInt {
    pub const fn byte_width(self) -> usize {
        match self {
            HeaderInt::I32 => 4,
            HeaderInt::I16 => 2,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            HeaderInt::I32 => "int32",
            HeaderInt::I16 => "int16",
        }
    }

    pub const fn short_tag(self) -> &'static str {
        match self {
            HeaderInt::I32 => "i32",
            HeaderInt::I16 => "i16",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ByteLoc {
    pub byte_1based: u16,
    pub kind: HeaderInt,
}

impl ByteLoc {
    pub const fn i32_at(byte_1based: u16) -> Self {
        Self {
            byte_1based,
            kind: HeaderInt::I32,
        }
    }

    pub const fn i16_at(byte_1based: u16) -> Self {
        Self {
            byte_1based,
            kind: HeaderInt::I16,
        }
    }

    pub fn max_byte_1based(self) -> u16 {
        (241usize - self.kind.byte_width()) as u16
    }

    pub fn validate(&self, field_name: &str) -> Result<(), String> {
        let max_b = self.max_byte_1based();
        if self.byte_1based < 1 || self.byte_1based > max_b {
            return Err(format!(
                "{field_name} byte {} ({}) is out of range (must be 1..={max_b})",
                self.byte_1based,
                self.kind.label()
            ));
        }
        Ok(())
    }

    #[inline]
    pub fn read_i32(&self, raw: &[u8; 240], endian: Endian) -> i32 {
        let off0 = self.byte_1based.saturating_sub(1) as usize;
        match self.kind {
            HeaderInt::I32 => read_i32_endian(raw, off0.min(236), endian),
            HeaderInt::I16 => read_i16_endian(raw, off0.min(238), endian) as i32,
        }
    }

    #[inline]
    pub fn read_i16(&self, raw: &[u8; 240], endian: Endian) -> i16 {
        let off0 = self.byte_1based.saturating_sub(1) as usize;
        match self.kind {
            HeaderInt::I16 => read_i16_endian(raw, off0.min(238), endian),
            HeaderInt::I32 => read_i32_endian(raw, off0.min(236), endian)
                .clamp(i16::MIN as i32, i16::MAX as i32) as i16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SegyHeaderMapping {
    pub inline: ByteLoc,
    pub crossline: ByteLoc,
    pub cdp_x: ByteLoc,
    pub cdp_y: ByteLoc,
    pub coord_scalar: ByteLoc,
}

impl SegyHeaderMapping {
    /// SEG-Y Rev 1 / Rev 2 standard trace header byte locations (1-based).
    pub const STANDARD: Self = Self {
        inline: ByteLoc::i32_at(189),
        crossline: ByteLoc::i32_at(193),
        cdp_x: ByteLoc::i32_at(181),
        cdp_y: ByteLoc::i32_at(185),
        coord_scalar: ByteLoc::i16_at(71),
    };

    pub fn is_standard(&self) -> bool {
        *self == Self::STANDARD
    }

    pub fn validate(&self) -> Result<(), String> {
        self.inline.validate("Inline")?;
        self.crossline.validate("Crossline")?;
        self.cdp_x.validate("CDP X")?;
        self.cdp_y.validate("CDP Y")?;
        self.coord_scalar.validate("Coordinate scalar")?;
        Ok(())
    }
}

impl Default for SegyHeaderMapping {
    fn default() -> Self {
        Self::STANDARD
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SegyReadSettings {
    pub mapping: SegyHeaderMapping,
    pub endian: EndianChoice,
}

impl SegyReadSettings {
    pub fn is_default(&self) -> bool {
        self.mapping.is_standard() && self.endian == EndianChoice::Auto
    }

    pub fn validate(&self) -> Result<(), String> {
        self.mapping.validate()
    }

    /// Cache key suffix for `.idx` geometry files.
    /// Empty for standard mapping + Big-endian so existing `.idx` caches remain valid.
    pub fn cache_tag(&self, resolved_endian: Endian) -> String {
        if self.mapping.is_standard() && resolved_endian == Endian::Big {
            return String::new();
        }
        let m = &self.mapping;
        format!(
            ":e={}:il={}{}:xl={}{}:cx={}{}:cy={}{}:cs={}{}",
            resolved_endian.short_label().to_ascii_lowercase(),
            m.inline.byte_1based,
            m.inline.kind.short_tag(),
            m.crossline.byte_1based,
            m.crossline.kind.short_tag(),
            m.cdp_x.byte_1based,
            m.cdp_x.kind.short_tag(),
            m.cdp_y.byte_1based,
            m.cdp_y.kind.short_tag(),
            m.coord_scalar.byte_1based,
            m.coord_scalar.kind.short_tag(),
        )
    }
}

#[inline]
pub fn read_i16_endian(b: &[u8], off: usize, endian: Endian) -> i16 {
    let bytes = [b[off], b[off + 1]];
    match endian {
        Endian::Big => i16::from_be_bytes(bytes),
        Endian::Little => i16::from_le_bytes(bytes),
    }
}

#[inline]
pub fn read_i32_endian(b: &[u8], off: usize, endian: Endian) -> i32 {
    let bytes = [b[off], b[off + 1], b[off + 2], b[off + 3]];
    match endian {
        Endian::Big => i32::from_be_bytes(bytes),
        Endian::Little => i32::from_le_bytes(bytes),
    }
}

#[inline]
pub fn read_u32_endian(b: &[u8], off: usize, endian: Endian) -> u32 {
    let bytes = [b[off], b[off + 1], b[off + 2], b[off + 3]];
    match endian {
        Endian::Big => u32::from_be_bytes(bytes),
        Endian::Little => u32::from_le_bytes(bytes),
    }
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
    pub extended_textual_headers: i16,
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
            extended_textual_headers: 0,
        }
    }
}

impl BinaryHeader {
    pub fn from_bytes(raw: [u8; 400]) -> Self {
        Self::from_bytes_endian(raw, Endian::Big)
    }

    pub fn from_bytes_endian(raw: [u8; 400], endian: Endian) -> Self {
        Self {
            job_id: read_i32_endian(&raw, 0, endian),
            line_number: read_i32_endian(&raw, 4, endian),
            reel_number: read_i32_endian(&raw, 8, endian),
            traces_per_ensemble: read_i16_endian(&raw, 12, endian),
            aux_traces_per_ensemble: read_i16_endian(&raw, 14, endian),
            sample_interval_us: read_i16_endian(&raw, 16, endian),
            orig_sample_interval_us: read_i16_endian(&raw, 18, endian),
            samples_per_trace: read_i16_endian(&raw, 20, endian),
            orig_samples_per_trace: read_i16_endian(&raw, 22, endian),
            data_sample_format: read_i16_endian(&raw, 24, endian),
            ensemble_fold: read_i16_endian(&raw, 26, endian),
            sorting_code: read_i16_endian(&raw, 28, endian),
            measurement_system: read_i16_endian(&raw, 54, endian),
            segy_revision: read_i16_endian(&raw, 300, endian),
            fixed_length_flag: read_i16_endian(&raw, 302, endian),
            extended_textual_headers: read_i16_endian(&raw, 304, endian),
            raw,
        }
    }

    /// Number of bytes occupied by extended textual file header records (3200 bytes each).
    /// Returns 0 for rev0 files or non-positive values; callers should still verify against file length.
    pub fn extended_header_bytes(&self) -> u64 {
        if self.extended_textual_headers > 0 {
            (self.extended_textual_headers as u64) * 3200
        } else {
            0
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
        Self::from_bytes_with(raw, &SegyHeaderMapping::STANDARD, Endian::Big)
    }

    pub fn from_bytes_with(
        raw: [u8; 240],
        mapping: &SegyHeaderMapping,
        endian: Endian,
    ) -> Self {
        Self {
            trace_seq_line: read_i32_endian(&raw, 0, endian),
            trace_seq_file: read_i32_endian(&raw, 4, endian),
            field_record: read_i32_endian(&raw, 8, endian),
            trace_number: read_i32_endian(&raw, 12, endian),
            cdp: read_i32_endian(&raw, 20, endian),
            cdp_trace: read_i32_endian(&raw, 24, endian),
            trace_id_code: read_i16_endian(&raw, 28, endian),
            offset: read_i32_endian(&raw, 36, endian),
            receiver_elev: read_i32_endian(&raw, 40, endian),
            source_elev: read_i32_endian(&raw, 44, endian),
            coord_scalar: mapping.coord_scalar.read_i16(&raw, endian),
            source_x: read_i32_endian(&raw, 72, endian),
            source_y: read_i32_endian(&raw, 76, endian),
            group_x: read_i32_endian(&raw, 80, endian),
            group_y: read_i32_endian(&raw, 84, endian),
            delay_recording_ms: read_i16_endian(&raw, 108, endian),
            sample_count: read_i16_endian(&raw, 114, endian),
            sample_interval_us: read_i16_endian(&raw, 116, endian),
            cdp_x: mapping.cdp_x.read_i32(&raw, endian),
            cdp_y: mapping.cdp_y.read_i32(&raw, endian),
            inline_no: mapping.inline.read_i32(&raw, endian),
            crossline_no: mapping.crossline.read_i32(&raw, endian),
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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SliceAxis {
    Inline = 0,
    Crossline = 1,
    TimeSlice = 2,
    ArbitraryCut = 3,
}

impl SliceAxis {
    pub fn label(self) -> &'static str {
        crate::i18n::tr(match self {
            SliceAxis::Inline => "Inline",
            SliceAxis::Crossline => "Crossline",
            SliceAxis::TimeSlice => "Z Slice",
            SliceAxis::ArbitraryCut => "Arbitrary Cut",
        })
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
        crate::i18n::tr(match self {
            HeaderPlotField::Offset => "Offset (m)",
            HeaderPlotField::CdpX => "CDP X",
            HeaderPlotField::Elevation => "Elevation (m)",
            HeaderPlotField::InlineOrXline => "Inline / Xline",
            HeaderPlotField::TraceId => "Trace Seq",
        })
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
    pub source: Arc<dyn VolumeSource>,
    pub name: String,
    pub file_path: Option<PathBuf>,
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
    pub gain: f32,
    pub custom_clip: bool,
    pub clip_min: f32,
    pub clip_max: f32,
    pub visible: bool,
    pub accent_color: [u8; 3],
}

impl SeismicVolume {
    pub fn from_source(source: Arc<dyn VolumeSource>, file_path: Option<PathBuf>) -> Self {
        let meta = source.metadata();
        Self {
            source,
            name: meta.name,
            file_path,
            ebcdic_text: meta.ebcdic_text,
            bin_header: meta.bin_header,
            n_traces: meta.n_traces,
            nz: meta.nz,
            nx: meta.nx,
            ny: meta.ny,
            inline_values: meta.inline_values,
            xline_values: meta.xline_values,
            dt_ms: meta.dt_ms,
            t0_ms: meta.t0_ms,
            is_3d: meta.is_3d,
            min_amp: meta.min_amp,
            max_amp: meta.max_amp,
            rms_amp: meta.rms_amp,
            sampled_values: meta.sampled_values,
            geometry_status: meta.geometry_status,
            gain: 1.0,
            custom_clip: false,
            clip_min: meta.min_amp,
            clip_max: meta.max_amp,
            visible: true,
            accent_color: [0x00, 0x4C, 0x97],
        }
    }

    pub fn open_out_of_core(
        path: &Path,
        io_mode: LocalIoMode,
        cache: &Arc<CacheManager>,
    ) -> Result<Self, String> {
        Self::open_out_of_core_with_settings(path, io_mode, cache, SegyReadSettings::default())
    }

    pub fn open_out_of_core_with_settings(
        path: &Path,
        io_mode: LocalIoMode,
        cache: &Arc<CacheManager>,
        settings: SegyReadSettings,
    ) -> Result<Self, String> {
        let store = open_local_store(path, io_mode)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("dataset.sgy")
            .to_string();
        let src = Arc::new(SegyOutOfCoreSource::open_with_settings(
            store,
            name,
            cache.clone(),
            settings,
        )?);
        Ok(Self::from_source(src, Some(path.to_path_buf())))
    }

    #[allow(dead_code)]
    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let cache = CacheManager::new_default();
        Self::open_out_of_core(path, LocalIoMode::Auto, &cache)
    }

    pub fn refresh_metadata(&mut self) {
        let meta = self.source.metadata();
        self.nx = meta.nx;
        self.ny = meta.ny;
        self.inline_values = meta.inline_values;
        self.xline_values = meta.xline_values;
        self.is_3d = meta.is_3d;
        self.geometry_status = meta.geometry_status;
    }

    pub fn backend_label(&self) -> &'static str {
        self.source.backend_label()
    }

    pub fn geometry_status(&self) -> GeometryStatus {
        self.source.geometry_status()
    }

    pub fn read_trace(&self, trace_idx: usize) -> Result<(TraceHeader, Vec<f32>), String> {
        self.source.read_trace(trace_idx)
    }

    pub fn read_trace_headers_page(&self, start: usize, count: usize) -> Result<Vec<TraceHeader>, String> {
        self.source.read_trace_headers_page(start, count)
    }

    pub fn extract_slice(
        &self,
        axis: SliceAxis,
        index: usize,
        cut_az_deg: f32,
        cut_dip_deg: f32,
        cut_offset: f32,
    ) -> Slice2D {
        self.source
            .read_slice_sync(axis, index, cut_az_deg, cut_dip_deg, cut_offset)
            .unwrap_or_else(|_| Slice2D {
                cols: 1,
                rows: self.nz.max(1),
                data: vec![0.0; self.nz.max(1)],
                col_labels: vec![1],
                headers: vec![TraceHeader::default()],
                row_start_ms: self.t0_ms,
                row_step_ms: self.dt_ms,
                is_time_slice: axis == SliceAxis::TimeSlice,
                col_axis_title: "Trace".to_string(),
                row_axis_title: "Z".to_string(),
            })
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

        for ti in 0..self.n_traces {
            let (mut th_copy, tr_samples) = self.source.read_trace(ti)?;
            th_copy.sample_count = self.nz as i16;
            th_copy.sample_interval_us = bin.sample_interval_us;
            th_copy.sync_to_raw();
            writer
                .write_all(&th_copy.raw)
                .map_err(|e| format!("Write trace header error: {e}"))?;
            for &v in tr_samples.iter().take(self.nz) {
                writer
                    .write_all(&v.to_be_bytes())
                    .map_err(|e| format!("Write sample error: {e}"))?;
            }
            for _ in tr_samples.len()..self.nz {
                writer
                    .write_all(&0.0f32.to_be_bytes())
                    .map_err(|e| format!("Write sample padding error: {e}"))?;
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
            "C 1 CLIENT: SIMPLE SEISMIC VIEWER         SURVEY: 3D DEMO CUBE                  ",
            "C 2 LINE: IL 100-147 / XL 200-247         FORMAT: IEEE 32-BIT FLOAT             ",
            "C 3 SAMPLE INTERVAL: 2.0 MS               SAMPLES PER TRACE: 250                ",
            "C 4 PROJECTION: UTM ZONE 38N              COORDINATE UNITS: METERS              ",
            "C 5 PROCESSING: 3D POST-STACK MIGRATED VOLUME WITH ANTICLINE & FAULT            ",
        ]
        .join("\n");

        let src = Arc::new(MemoryVolumeSource::new(
            "demo_3d_cube.sgy".to_string(),
            "memory://demo_3d_cube.sgy".to_string(),
            ebcdic_text,
            bin_header,
            trace_headers,
            samples,
            nz,
            dt_ms,
            0.0,
        ));
        Self::from_source(src, None)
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

        let src = Arc::new(MemoryVolumeSource::new(
            "cdp_gather_2d.sgy".to_string(),
            "memory://cdp_gather_2d.sgy".to_string(),
            "C 1 2D PRE-STACK CDP GATHER (96 TRACES, 2.0 MS)".to_string(),
            bin_header,
            trace_headers,
            samples,
            nz,
            dt_ms,
            0.0,
        ));
        let mut vol = Self::from_source(src, None);
        vol.accent_color = [0xEB, 0x69, 0x1E];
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
            "C 1 CLIENT: SIMPLE SEISMIC VIEWER         SURVEY: 4D FWI VELOCITY EVOLUTION\n\
             C 2 ITERATION {:03}/{:03}                   MODEL: VP (M/S) IEEE FLOAT\n\
             C 3 GRID: {} IL x {} XL x {} SAMPLES      DT: {:.1} MS",
            iter,
            total_iters.saturating_sub(1),
            nx,
            ny,
            nz,
            dt_ms
        );

        let src = Arc::new(MemoryVolumeSource::new(
            format!("vp_iter_{iter:03}.sgy"),
            format!("memory://vp_iter_{iter:03}.sgy"),
            ebcdic_text,
            bin_header,
            trace_headers,
            samples,
            nz,
            dt_ms,
            0.0,
        ));
        let mut vol = Self::from_source(src, None);
        vol.accent_color = [0x1E, 0x88, 0xE5];
        vol
    }

    /// Build a dense, realistic 1D zero-phase Ricker-convolved sedimentary reflectivity log
    /// sampled on a fine 0.5 ms grid (`0..max_t_ms`), so 3D structural warps look like real
    /// broadband marine post-stack seismic data rather than sparse isolated stripes.
    fn build_dense_reflectivity_table(max_t_ms: f32) -> Vec<f32> {
        let step_ms = 0.5_f32;
        let n = (max_t_ms / step_ms).ceil() as usize + 64;
        let mut spikes = vec![0.0_f32; n];

        // Deterministic pseudo-random thin-bed impedance contrasts every 1.5..4.5 ms
        let mut seed = 0x9E37_79B9_u64;
        let mut next_f32 = || -> f32 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (((seed >> 33) as u32) as f32) / (u32::MAX as f32)
        };

        let mut idx = 18usize;
        while idx + 20 < n {
            let gap = 3 + (next_f32() * 6.0) as usize;
            idx += gap;
            if idx >= n {
                break;
            }
            let polarity = if next_f32() > 0.48 { 1.0 } else { -1.0 };
            let mag = 0.08 + 0.28 * next_f32().powi(2);
            spikes[idx] += polarity * mag;
        }

        // Major regional sequence boundaries (seafloor, clinoform tops, unconformity, reservoir, deep)
        let markers: &[(f32, f32)] = &[
            (68.0, 0.85),
            (142.0, -0.55),
            (218.0, 0.62),
            (310.0, -0.78),
            (385.0, 0.92),
            (468.0, -0.68),
            (555.0, 0.74),
            (640.0, -0.95),
            (735.0, 0.66),
            (845.0, -0.72),
            (960.0, 0.80),
            (1090.0, -0.64),
            (1215.0, 0.70),
        ];
        for &(t_ms, amp) in markers {
            let k = (t_ms / step_ms).round() as usize;
            if k < n {
                spikes[k] += amp;
            }
        }

        // Convolve with depth-varying Ricker wavelet (36 Hz shallow -> 22 Hz deep)
        let mut out = vec![0.0_f32; n];
        let pi2 = std::f32::consts::PI * std::f32::consts::PI;
        for (i, out_val) in out.iter_mut().enumerate() {
            let t_center = i as f32 * step_ms;
            let freq_hz = (36.0 - 13.0 * (t_center / max_t_ms.max(1.0)).clamp(0.0, 1.0)).max(18.0);
            let half_win = 48isize;
            let mut acc = 0.0_f32;
            let lo = (i as isize - half_win).max(0) as usize;
            let hi = (i as isize + half_win).min(n as isize - 1) as usize;
            for (j, &sp) in spikes[lo..=hi].iter().enumerate() {
                if sp == 0.0 {
                    continue;
                }
                let dt_s = ((i as isize - (lo + j) as isize) as f32 * step_ms) * 0.001;
                let a = pi2 * freq_hz * freq_hz * dt_s * dt_s;
                let w = (1.0 - 2.0 * a) * (-a).exp();
                acc += sp * w;
            }
            *out_val = acc;
        }
        out
    }

    #[inline]
    fn sample_ref_table(tbl: &[f32], t_ms: f32) -> f32 {
        let f = (t_ms * 2.0).clamp(0.0, (tbl.len().saturating_sub(2)) as f32);
        let i = f as usize;
        let frac = f - i as f32;
        tbl[i] * (1.0 - frac) + tbl[i + 1] * frac
    }

    /// Stream a high-resolution (~311 MB, 320x320x700 @ 2ms) geologically realistic 3D marine
    /// post-stack SEG-Y volume directly to disk using all CPU cores.
    pub fn export_showcase_3d_segy(path: &Path) -> Result<(), String> {
        let nx = 320usize;
        let ny = 320usize;
        let nz = 700usize;
        let dt_ms = 2.0_f32;
        let max_t = nz as f32 * dt_ms;
        let ref_tbl = Self::build_dense_reflectivity_table(max_t + 300.0);
        let unconf_tbl = Self::build_dense_reflectivity_table(600.0);

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
        }
        let file = File::create(path).map_err(|e| format!("create failed: {e}"))?;
        let mut writer = BufWriter::with_capacity(8 * 1024 * 1024, file);

        let ebcdic_text = [
            "C 1 CLIENT: SIMPLE SEISMIC VIEWER         SURVEY: NORTH SEA BASIN 3D PSDM       ",
            "C 2 GRID: 320 INLINES (1000-1319) X 320 XLINES (2000-2319)  BIN: 12.5 X 12.5 M  ",
            "C 3 SAMPLES PER TRACE: 700                SAMPLE INTERVAL: 2.0 MS (0-1400 MS)   ",
            "C 4 FORMAT: IEEE 32-BIT FLOAT (REV 1)     PROJECTION: ED50 / UTM ZONE 31N       ",
            "C 5 FEATURES: SALT DIAPIR, LISTRIC GROWTH FAULT, SUBMARINE CHANNEL, BRIGHT SPOT ",
        ]
        .join("\n");
        writer
            .write_all(&ascii_to_ebcdic(&ebcdic_text))
            .map_err(|e| format!("EBCDIC write error: {e}"))?;

        let mut bin = BinaryHeader {
            job_id: 2026,
            line_number: 1000,
            reel_number: 1,
            sample_interval_us: 2000,
            samples_per_trace: nz as i16,
            data_sample_format: 5,
            ensemble_fold: 60,
            measurement_system: 1,
            segy_revision: 0x0100,
            fixed_length_flag: 1,
            ..Default::default()
        };
        bin.sync_to_raw();
        writer
            .write_all(&bin.raw)
            .map_err(|e| format!("Binary header write error: {e}"))?;

        let trace_bytes = 240 + nz * 4;
        let n_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 16);
        let batch_il = n_threads * 2;
        let ref_slice = ref_tbl.as_slice();
        let unc_slice = unconf_tbl.as_slice();

        let mut il_start = 0usize;
        while il_start < nx {
            let il_end = (il_start + batch_il).min(nx);
            let count_il = il_end - il_start;
            let mut batch_buf = vec![0u8; count_il * ny * trace_bytes];
            let chunk_bytes = ny * trace_bytes;

            std::thread::scope(|s| {
                for (local_ix, out_il_buf) in batch_buf.chunks_mut(chunk_bytes).enumerate() {
                    let ix = il_start + local_ix;
                    s.spawn(move || {
                        let u = ix as f32 / (nx - 1) as f32;
                        for iy in 0..ny {
                            let v = iy as f32 / (ny - 1) as f32;
                            let seq = (ix * ny + iy + 1) as i32;
                            let il = 1000 + ix as i32;
                            let xl = 2000 + iy as i32;
                            let cdp_x = 450_000 + (ix as i32) * 12;
                            let cdp_y = 6_120_000 + (iy as i32) * 12;
                            let elev = (-85.0 + 6.0 * (u * 4.2).sin() + 4.0 * (v * 3.7).cos()) as i32;

                            let mut th = TraceHeader {
                                trace_seq_line: seq,
                                trace_seq_file: seq,
                                field_record: il,
                                trace_number: (iy + 1) as i32,
                                cdp: seq,
                                cdp_trace: 1,
                                trace_id_code: 1,
                                offset: ((u - 0.5).hypot(v - 0.5) * 2400.0) as i32,
                                receiver_elev: elev,
                                source_elev: -6,
                                coord_scalar: 1,
                                source_x: cdp_x,
                                source_y: cdp_y,
                                group_x: cdp_x,
                                group_y: cdp_y,
                                sample_count: nz as i16,
                                sample_interval_us: 2000,
                                cdp_x,
                                cdp_y,
                                inline_no: il,
                                crossline_no: xl,
                                raw: [0u8; 240],
                                delay_recording_ms: 0,
                            };
                            th.sync_to_raw();

                            let off = iy * trace_bytes;
                            out_il_buf[off..off + 240].copy_from_slice(&th.raw);

                            // Salt diapir centered at (0.27, 0.31)
                            let dsu = (u - 0.27) * 1.15;
                            let dsv = v - 0.31;
                            let r_salt = (dsu * dsu + dsv * dsv).sqrt();
                            let salt_top_ms = 510.0 + 2800.0 * r_salt * r_salt;
                            let salt_uplift = 115.0 * (-(r_salt * r_salt) / 0.042).exp();

                            // Rollover anticline centered at (0.68, 0.60)
                            let dru = u - 0.68;
                            let drv = v - 0.60;
                            let r_roll = (dru * dru + drv * drv).sqrt();
                            let rollover = -52.0 * (-(r_roll * r_roll) / 0.055).exp();

                            // Meandering submarine channel around t ~ 468 ms
                            let v_chan = 0.62 + 0.14 * (u * 9.2).sin() + 0.04 * (u * 18.5).cos();
                            let d_chan = (v - v_chan).abs();
                            let chan_incision = 22.0 * (-(d_chan * d_chan) / 0.0009).exp();

                            // Unconformity surface ~ 365 ms
                            let t_unconf = 365.0 + 28.0 * u - 14.0 * v;

                            for iz in 0..nz {
                                let t = iz as f32 * dt_ms;
                                let z_norm = t / max_t;

                                // Conjugate listric growth fault plane
                                let f_dist = u - (0.52 + 0.11 * (v - 0.5) + 0.19 * z_norm);
                                let fault_throw = if t > 180.0 {
                                    let growth = ((t - 180.0) / 900.0).clamp(0.0, 1.2);
                                    32.0 * growth * (f_dist * 65.0).tanh()
                                } else {
                                    0.0
                                };
                                let fault_damage = 1.0 - 0.68 * (-(f_dist * f_dist) / 0.00018).exp();

                                let mut val = if t < 62.0 {
                                    // Water column (very quiet)
                                    0.0
                                } else if t < t_unconf {
                                    // Shallow post-unconformity clinoforms
                                    let t_strat = t - 26.0 * u - 12.0 * v - 8.0 * (u * 5.0).sin();
                                    Self::sample_ref_table(unc_slice, t_strat + 60.0)
                                } else if t > salt_top_ms {
                                    // Chaotic low-amplitude halite interior + strong Top Salt reflection (zero checkerboard!)
                                    let dt_salt = t - salt_top_ms;
                                    let top_salt = 1.45 * (1.0 - 0.018 * dt_salt * dt_salt) * (-0.009 * dt_salt * dt_salt).exp();
                                    let s1 = (u * 92.0 + v * 47.0 + t * 0.055).sin() * (t * 0.17 - v * 73.0).cos();
                                    let s2 = (v * 108.0 - u * 61.0 + t * 0.09).sin() * (t * 0.23 + u * 53.0).cos();
                                    let halite = 0.085 * (0.65 * s1 + 0.35 * s2);
                                    top_salt + halite
                                } else {
                                    // Pre-unconformity folded & faulted strata
                                    let flank_drag = salt_uplift * ((t - 320.0) / 500.0).clamp(0.0, 1.3);
                                    let chan_warp = if (t - 468.0).abs() < 45.0 { chan_incision } else { 0.0 };
                                    let t_strat = t + flank_drag - rollover - fault_throw - chan_warp + 38.0 * u - 22.0 * v;
                                    let mut base_amp = 1.28 * Self::sample_ref_table(ref_slice, t_strat + 120.0) * fault_damage;

                                    // Channel sand bright fill
                                    if d_chan < 0.038 {
                                        let dt_c = t - (468.0 + chan_incision * 0.5);
                                        base_amp += 0.85 * (-(d_chan * d_chan) / 0.0007).exp() * (-0.025 * dt_c * dt_c).exp();
                                    }

                                    // Gas bright-spot + horizontal flat-spot at t = 636 ms in rollover crest
                                    if r_roll < 0.22 && f_dist > 0.01 {
                                        let trap_w = (-(r_roll * r_roll) / 0.022).exp();
                                        let t_top_res = 605.0 + rollover * 0.65;
                                        if t >= t_top_res - 14.0 && t <= 638.0 {
                                            let dt_top = t - t_top_res;
                                            base_amp -= 1.35 * trap_w * (-0.03 * dt_top * dt_top).exp();
                                            let dt_flat = t - 636.0;
                                            base_amp += 1.15 * trap_w * (-0.045 * dt_flat * dt_flat).exp();
                                        }
                                    }
                                    base_amp
                                };

                                // Angular unconformity reflection
                                let dt_u = t - t_unconf;
                                if dt_u.abs() < 16.0 {
                                    val += 0.55 * (1.0 - 0.02 * dt_u * dt_u) * (-0.012 * dt_u * dt_u).exp();
                                }

                                // Subtle spatially coherent acquisition/migration texture
                                let h = ((ix.wrapping_mul(2654435761)) ^ (iy.wrapping_mul(2246822519)) ^ (iz.wrapping_mul(3266489917))) as u32;
                                let micro = (((h & 0x3FF) as f32) / 512.0 - 1.0) * 0.028;
                                val = (val + micro) * (1.0 - 0.22 * z_norm);

                                let s_off = off + 240 + iz * 4;
                                out_il_buf[s_off..s_off + 4].copy_from_slice(&val.to_be_bytes());
                            }
                        }
                    });
                }
            });

            writer
                .write_all(&batch_buf)
                .map_err(|e| format!("Trace write error: {e}"))?;
            il_start = il_end;
        }

        writer.flush().map_err(|e| format!("Flush error: {e}"))?;
        Ok(())
    }

    /// Evaluate a Ricker-like seismic smiley signature centered at `(cx, cy)` with radius `rad`
    /// on a 2D slice coordinate `(x, y)` so it renders as crisp positive/negative seismic phase rings!
    #[inline]
    fn seismic_smiley_2d(x: f32, y: f32, cx: f32, cy: f32, rad: f32, wink: f32) -> f32 {
        let dx = (x - cx) / rad;
        let dy = (y - cy) / rad;
        let r = (dx * dx + dy * dy).sqrt();
        if r > 1.35 {
            return 0.0;
        }
        let wave_ring = |d: f32, w: f32| -> f32 {
            let s = d / w;
            (1.0 - 1.6 * s * s) * (-0.9 * s * s).exp()
        };

        // Outer face ring
        let mut out = 1.25 * wave_ring(r - 0.92, 0.075);

        // Left eye at (-0.34, -0.26)
        let dl = ((dx + 0.34).powi(2) + (dy + 0.26).powi(2)).sqrt();
        out += 1.35 * (-((dl / 0.13).powi(2))).exp();

        // Right eye at (+0.34, -0.26) — squints into a horizontal wink line when `wink > 0`!
        let rx_e = (dx - 0.34) / (0.13 + 0.07 * wink);
        let ry_e = (dy + 0.26) / (0.13 * (1.0 - 0.72 * wink).max(0.035));
        let dr = (rx_e * rx_e + ry_e * ry_e).sqrt();
        out += 1.35 * (-(dr * dr)).exp();

        // Smile arc in lower half (dy > 0.02, radius ~ 0.54)
        if dy > -0.02 {
            let ang = dx.atan2(dy);
            if ang.abs() < 1.12 {
                let d_arc = (r - 0.54).abs();
                let taper = (1.0 - (ang.abs() / 1.12).powi(4)).max(0.0);
                out += 1.45 * taper * wave_ring(d_arc, 0.075);
            }
        }
        out
    }

    /// Generate `count` (e.g. 60) high-resolution 3D SEG-Y volumes (`192 x 192 x 360`, ~56 MB each)
    /// in parallel for a 4D 3D-cutaway animation:
    /// - Act 1 (frames 0..22): 3D airgun seismic shot & expanding/reflecting spherical wavefronts
    /// - Act 2 (frames 16..42): buoyant subsurface plume rising & doming up sedimentary horizons
    /// - Act 3 (frames 35..59): FWI anomaly focusing into a crisp 3D seismic smiley that winks!
    pub fn export_showcase_4d_series(out_dir: &Path, count: usize) -> Result<(), String> {
        std::fs::create_dir_all(out_dir).map_err(|e| format!("mkdir failed: {e}"))?;
        let nx = 192usize;
        let ny = 192usize;
        let nz = 360usize;
        let dt_ms = 2.0_f32;
        let max_t = nz as f32 * dt_ms;
        let ref_tbl = Self::build_dense_reflectivity_table(max_t + 240.0);
        let ref_slice = ref_tbl.as_slice();

        let n_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 12);

        let indices: Vec<usize> = (0..count).collect();
        let mut first_err: Option<String> = None;

        for batch in indices.chunks(n_threads) {
            let results: Vec<Result<(), String>> = std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(batch.len());
                for &iter in batch {
                    handles.push(s.spawn(move || -> Result<(), String> {
                        let p_norm = if count > 1 {
                            iter as f32 / (count - 1) as f32
                        } else {
                            1.0
                        };
                        let fname = out_dir.join(format!("fwi_wave_iter_{:03}.sgy", iter + 1));
                        let file = File::create(&fname).map_err(|e| format!("create {}: {e}", fname.display()))?;
                        let mut writer = BufWriter::with_capacity(4 * 1024 * 1024, file);

                        let ebcdic = format!(
                            "C 1 CLIENT: SIMPLE SEISMIC VIEWER         SURVEY: 4D WAVEFIELD & PLUME 3D CUBE\n\
                             C 2 ITERATION {:03}/{:03}                   GRID: 192 IL X 192 XL X 360 SAMPLES",
                            iter + 1,
                            count
                        );
                        writer.write_all(&ascii_to_ebcdic(&ebcdic)).map_err(|e| e.to_string())?;

                        let mut bin = BinaryHeader {
                            job_id: 4000 + iter as i32,
                            line_number: 1000,
                            reel_number: (iter + 1) as i32,
                            sample_interval_us: 2000,
                            samples_per_trace: nz as i16,
                            data_sample_format: 5,
                            segy_revision: 0x0100,
                            fixed_length_flag: 1,
                            ..Default::default()
                        };
                        bin.sync_to_raw();
                        writer.write_all(&bin.raw).map_err(|e| e.to_string())?;

                        // Animation phase weights
                        // Act 1: Expanding 3D spherical shot wavefront + reflection
                        let shot_env = (1.0 - ((p_norm - 0.48) / 0.18).clamp(0.0, 1.0)).powi(2);
                        let r_front = 0.04 + 1.45 * (p_norm / 0.52).clamp(0.0, 1.3);

                        // Act 2: Rising buoyant plume (p_norm 0.22 -> 0.75)
                        let plume_prog = ((p_norm - 0.20) / 0.50).clamp(0.0, 1.0);
                        let plume_fade = 1.0 - ((p_norm - 0.68) / 0.16).clamp(0.0, 1.0);
                        let plume_w_head = 0.90 - 0.48 * plume_prog;
                        let uplift_strength = 48.0 * (plume_prog * std::f32::consts::PI * 0.5).sin();

                        // Act 3: 3D Cutaway Smiley emergence + wink + celebration ripple (p_norm 0.56 -> 1.0)
                        let smile_t = ((p_norm - 0.55) / 0.16).clamp(0.0, 1.0);
                        let smile_env = smile_t * smile_t * (3.0 - 2.0 * smile_t);
                        // Wink peaks around iter 48..54 (p_norm ~ 0.80..0.90)
                        let wink_d = (p_norm - 0.84) / 0.065;
                        let wink = (-wink_d * wink_d).exp();
                        // Final ripple on Z-slice floor (p_norm 0.78 -> 1.0)
                        let rip_prog = ((p_norm - 0.76) / 0.24).clamp(0.0, 1.0);

                        let trace_bytes = 240 + nz * 4;
                        let mut il_buf = vec![0u8; ny * trace_bytes];

                        for ix in 0..nx {
                            let u = ix as f32 / (nx - 1) as f32;
                            for iy in 0..ny {
                                let v = iy as f32 / (ny - 1) as f32;
                                let seq = (ix * ny + iy + 1) as i32;
                                let il = 1000 + ix as i32;
                                let xl = 2000 + iy as i32;
                                let mut th = TraceHeader {
                                    trace_seq_line: seq,
                                    trace_seq_file: seq,
                                    field_record: il,
                                    trace_number: (iy + 1) as i32,
                                    cdp: seq,
                                    cdp_trace: 1,
                                    trace_id_code: 1,
                                    sample_count: nz as i16,
                                    sample_interval_us: 2000,
                                    cdp_x: 450_000 + (ix as i32) * 15,
                                    cdp_y: 6_120_000 + (iy as i32) * 15,
                                    inline_no: il,
                                    crossline_no: xl,
                                    ..Default::default()
                                };
                                th.sync_to_raw();

                                let off = iy * trace_bytes;
                                il_buf[off..off + 240].copy_from_slice(&th.raw);

                                // Distance from cutaway focal axis (0.30, 0.30) and center (0.50, 0.50)
                                let d_center = ((u - 0.50).powi(2) + (v - 0.50).powi(2)).sqrt();
                                let dome = -36.0 * (-(d_center * d_center) / 0.08).exp() - uplift_strength * (-(d_center * d_center) / 0.045).exp();

                                // Precompute smiley on horizontal floor (centered in front open quadrant 0.73, 0.73)
                                let floor_smiley = if smile_env > 0.001 {
                                    Self::seismic_smiley_2d(u, v, 0.72, 0.72, 0.21, wink)
                                } else {
                                    0.0
                                };

                                for iz in 0..nz {
                                    let w = iz as f32 / (nz - 1) as f32;
                                    let t = iz as f32 * dt_ms;

                                    // 1) Base geological stratigraphy (attenuated slightly so dynamic wavefield pops)
                                    let f_shift = 20.0 * ((u - 0.54 - 0.15 * w) * 45.0).tanh();
                                    let t_strat = t + dome * (0.4 + 0.8 * w) - f_shift + 24.0 * u - 16.0 * v;
                                    let mut amp = 0.42 * Self::sample_ref_table(ref_slice, t_strat + 90.0);

                                    // 2) Act 1: Expanding 3D spherical shot from (0.32, 0.32, 0.05) + reservoir reflection
                                    if shot_env > 0.002 {
                                        let dist1 = ((u - 0.32).powi(2) + (v - 0.32).powi(2) + (w - 0.05).powi(2)).sqrt();
                                        let s1 = (dist1 - r_front) / 0.032;
                                        if s1.abs() < 3.2 {
                                            amp += 1.45 * shot_env * (1.0 - 1.8 * s1 * s1) * (-0.85 * s1 * s1).exp();
                                        }
                                        // Reflected wavefront from w = 0.60 mirror source at w = 1.15
                                        if r_front > 0.55 {
                                            let dist_ref = ((u - 0.32).powi(2) + (v - 0.32).powi(2) + (w - 1.15).powi(2)).sqrt();
                                            let sr = (dist_ref - r_front) / 0.036;
                                            if sr.abs() < 3.2 && w < 0.62 {
                                                amp -= 0.95 * shot_env * (1.0 - 1.8 * sr * sr) * (-0.85 * sr * sr).exp();
                                            }
                                        }
                                    }

                                    // 3) Act 2: Rising swirling 3D plume & vortex rings
                                    if plume_prog > 0.001 && plume_fade > 0.001 && w >= plume_w_head - 0.08 {
                                        let r_plume = ((u - 0.55).powi(2) + (v - 0.55).powi(2)).sqrt();
                                        let head_d = ((u - 0.55).powi(2) + (v - 0.55).powi(2) + ((w - plume_w_head) * 1.3).powi(2)).sqrt();
                                        let vortex = (18.0 * head_d - 16.0 * plume_prog).cos() * (-(head_d * head_d) / 0.035).exp();
                                        let stem = (-((r_plume / 0.085).powi(2))).exp() * (26.0 * (w - plume_w_head)).sin() * 0.55;
                                        amp += 1.25 * plume_fade * (vortex + stem);
                                    }

                                    // 4) Act 3: Crisp 3D Cutaway Smiley on both vertical walls AND horizontal floor!
                                    if smile_env > 0.001 {
                                        // Crossline wall (near v = 0.585, u in 0..0.585): center (u=0.29, w=0.33)
                                        let dv_wall = (v - 0.585) / 0.055;
                                        if dv_wall.abs() < 2.5 {
                                            let sm_xl = Self::seismic_smiley_2d(u, w, 0.29, 0.32, 0.21, wink);
                                            amp += smile_env * (-0.5 * dv_wall * dv_wall).exp() * sm_xl;
                                        }
                                        // Inline wall (near u = 0.585, v in 0..0.585): center (v=0.29, w=0.32)
                                        let du_wall = (u - 0.585) / 0.055;
                                        if du_wall.abs() < 2.5 {
                                            let sm_il = Self::seismic_smiley_2d(v, w, 0.29, 0.32, 0.21, wink);
                                            amp += smile_env * (-0.5 * du_wall * du_wall).exp() * sm_il;
                                        }
                                        // Horizontal Z-slice floor (near w = 0.60): front quadrant smiley + celebration ripples
                                        let dw_floor = (w - 0.60) / 0.045;
                                        if dw_floor.abs() < 2.5 {
                                            let w_gauss = (-0.5 * dw_floor * dw_floor).exp();
                                            amp += smile_env * w_gauss * floor_smiley;
                                            if rip_prog > 0.01 {
                                                let d_rip = (((u - 0.72).powi(2) + (v - 0.72).powi(2)).sqrt() - (0.22 + 0.45 * rip_prog)) / 0.028;
                                                if d_rip.abs() < 3.0 {
                                                    amp += 0.85 * (1.0 - rip_prog * 0.5) * w_gauss * (1.0 - 1.6 * d_rip * d_rip) * (-0.9 * d_rip * d_rip).exp();
                                                }
                                            }
                                        }
                                    }

                                    let s_off = off + 240 + iz * 4;
                                    il_buf[s_off..s_off + 4].copy_from_slice(&amp.to_be_bytes());
                                }
                            }
                            writer.write_all(&il_buf).map_err(|e| e.to_string())?;
                        }
                        writer.flush().map_err(|e| e.to_string())?;
                        Ok(())
                    }));
                }
                handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("worker panicked".into()))).collect()
            });

            for res in results {
                if let Err(e) = res {
                    first_err = Some(e);
                    break;
                }
            }
            if first_err.is_some() {
                break;
            }
        }

        if let Some(e) = first_err {
            Err(e)
        } else {
            Ok(())
        }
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
        let mut max_diff = 0.0_f32;
        for ti in (0..v0.n_traces).step_by(16) {
            let (_, t0) = v0.read_trace(ti).unwrap();
            let (_, t11) = v11.read_trace(ti).unwrap();
            for (a, b) in t0.iter().zip(t11.iter()) {
                max_diff = max_diff.max((a - b).abs());
            }
        }
        assert!(max_diff > 400.0, "expected substantial FWI velocity evolution: {max_diff}");
    }
}
