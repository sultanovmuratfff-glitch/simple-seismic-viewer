use crate::segy::SeismicVolume;
use rustfft::{num_complex::Complex, FftPlanner};

/// Gaussian decay constant for Gaussian-weighted AGC.
const GAGC_SIGMA_FACTOR: f32 = 3.8090231;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colormap {
    RedWhiteBlue,
    BlueWhiteRed,
    Grayscale,
    SeismicClassic,
    Turbo,
    Jet,
    Viridis,
    Inferno,
    Plasma,
}

impl Colormap {
    pub const ALL: [Colormap; 9] = [
        Colormap::RedWhiteBlue,
        Colormap::BlueWhiteRed,
        Colormap::Grayscale,
        Colormap::SeismicClassic,
        Colormap::Turbo,
        Colormap::Jet,
        Colormap::Viridis,
        Colormap::Inferno,
        Colormap::Plasma,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Colormap::RedWhiteBlue => "Red-White-Blue",
            Colormap::BlueWhiteRed => "Blue-White-Red",
            Colormap::Grayscale => "Grayscale",
            Colormap::SeismicClassic => "Seismic Classic",
            Colormap::Turbo => "Turbo",
            Colormap::Jet => "Jet",
            Colormap::Viridis => "Viridis",
            Colormap::Inferno => "Inferno",
            Colormap::Plasma => "Plasma",
        }
    }

    pub fn is_sequential(self) -> bool {
        matches!(
            self,
            Colormap::Turbo | Colormap::Jet | Colormap::Viridis | Colormap::Inferno | Colormap::Plasma
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClipMode {
    SymmetricPercentile,
    AsymmetricPercentile,
    Manual,
}

impl ClipMode {
    pub const ALL: [ClipMode; 3] = [
        ClipMode::SymmetricPercentile,
        ClipMode::AsymmetricPercentile,
        ClipMode::Manual,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ClipMode::SymmetricPercentile => "Sym %",
            ClipMode::AsymmetricPercentile => "Asym %",
            ClipMode::Manual => "Manual",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PhysicalUnit {
    Amplitude,
    VelocityMs,
    VelocityKms,
    DensityGcm3,
    DensityKgm3,
    Impedance,
    Gradient,
}

impl PhysicalUnit {
    pub const ALL: [PhysicalUnit; 7] = [
        PhysicalUnit::Amplitude,
        PhysicalUnit::VelocityMs,
        PhysicalUnit::VelocityKms,
        PhysicalUnit::DensityGcm3,
        PhysicalUnit::DensityKgm3,
        PhysicalUnit::Impedance,
        PhysicalUnit::Gradient,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PhysicalUnit::Amplitude => "Amplitude",
            PhysicalUnit::VelocityMs => "m/s",
            PhysicalUnit::VelocityKms => "km/s",
            PhysicalUnit::DensityGcm3 => "g/cm³",
            PhysicalUnit::DensityKgm3 => "kg/m³",
            PhysicalUnit::Impedance => "kg/(m²·s)",
            PhysicalUnit::Gradient => "Gradient",
        }
    }

    pub fn short_unit(self) -> &'static str {
        match self {
            PhysicalUnit::Amplitude => "",
            PhysicalUnit::VelocityMs => "m/s",
            PhysicalUnit::VelocityKms => "km/s",
            PhysicalUnit::DensityGcm3 => "g/cm³",
            PhysicalUnit::DensityKgm3 => "kg/m³",
            PhysicalUnit::Impedance => "kg/(m²·s)",
            PhysicalUnit::Gradient => "grad",
        }
    }
}

/// Symmetric quantile clipping across trace samples.
#[allow(dead_code)]
pub fn apply_qclip(trace: &mut [f32], q: f32) {
    if trace.is_empty() {
        return;
    }
    let mut abs_vals: Vec<f32> = trace.iter().map(|&v| v.abs()).collect();
    let idx = ((q.clamp(0.0, 1.0) * abs_vals.len() as f32) - 0.5)
        .floor()
        .clamp(0.0, (abs_vals.len() - 1) as f32) as usize;
    let (_, nth, _) = abs_vals.select_nth_unstable_by(idx, |a, b| a.total_cmp(b));
    let clip = *nth;
    for v in trace.iter_mut() {
        *v = v.clamp(-clip, clip);
    }
}

/// Compute `[lo, hi]` clip range from data using symmetric/asymmetric percentile clipping or manual bounds.
pub fn compute_clip_range(
    data: &[f32],
    mode: ClipMode,
    percentile: f32,
    manual_min: f32,
    manual_max: f32,
) -> (f32, f32) {
    if mode == ClipMode::Manual {
        let lo = manual_min.min(manual_max);
        let hi = manual_max.max(lo + 1e-9);
        return (lo, hi);
    }

    let stride = (data.len() / 250_000).max(1);
    let mut vals: Vec<f32> = data
        .iter()
        .step_by(stride)
        .copied()
        .filter(|v| v.is_finite())
        .collect();
    if vals.is_empty() {
        return (-1.0, 1.0);
    }
    let n = vals.len();
    let pct = percentile.clamp(50.0, 100.0);

    match mode {
        ClipMode::SymmetricPercentile => {
            for v in &mut vals {
                *v = v.abs();
            }
            let idx = (((pct / 100.0) * (n - 1) as f32).round() as usize).min(n - 1);
            let (_, nth, _) = vals.select_nth_unstable_by(idx, |a, b| a.total_cmp(b));
            let q = (*nth).max(1e-9);
            (-q, q)
        }
        ClipMode::AsymmetricPercentile => {
            let tail = ((100.0 - pct) * 0.5 / 100.0).clamp(0.0, 0.25);
            let idx_lo = ((tail * (n - 1) as f32).floor() as usize).min(n - 1);
            let idx_hi = (((1.0 - tail) * (n - 1) as f32).ceil() as usize).min(n - 1).max(idx_lo);
            let lo = *vals.select_nth_unstable_by(idx_lo, |a, b| a.total_cmp(b)).1;
            let hi = *vals.select_nth_unstable_by(idx_hi, |a, b| a.total_cmp(b)).1;
            (lo, hi.max(lo + 1e-9))
        }
        ClipMode::Manual => unreachable!(),
    }
}

/// Normalize a value inside `[lo, hi]` into `[-1, +1]` (before clamping), scaled by `gain`.
#[inline]
pub fn normalize_range(amp: f32, lo: f32, hi: f32, gain: f32) -> f32 {
    let lo = lo.min(hi);
    let hi = hi.max(lo + 1e-9);
    let mid = 0.5 * (lo + hi);
    let half = 0.5 * (hi - lo);
    ((amp - mid) / half) * gain
}

/// Effective value range mapped to `[-1, +1]` after applying `gain`.
#[inline]
pub fn effective_display_range(lo: f32, hi: f32, gain: f32) -> (f32, f32) {
    let lo = lo.min(hi);
    let hi = hi.max(lo + 1e-9);
    let mid = 0.5 * (lo + hi);
    let half = 0.5 * (hi - lo) / gain.abs().max(1e-6);
    (mid - half, mid + half)
}

/// Normalize an amplitude value using either custom `[clip_min, clip_max]` or symmetric `auto_clip_val`, scaled by per-object `gain`.
#[allow(dead_code)]
#[inline]
pub fn normalize_amp(
    amp: f32,
    gain: f32,
    custom_clip: bool,
    clip_min: f32,
    clip_max: f32,
    auto_clip_val: f32,
) -> f32 {
    if custom_clip {
        normalize_range(amp, clip_min, clip_max, gain)
    } else {
        let denom = auto_clip_val.max(1e-9);
        (amp / denom) * gain
    }
}

#[inline]
fn sample_lut(stops: &[[u8; 3]], u: f32) -> [u8; 3] {
    let x = u.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i0 = (x.floor() as usize).min(stops.len() - 1);
    let i1 = (i0 + 1).min(stops.len() - 1);
    let f = x - i0 as f32;
    let c0 = stops[i0];
    let c1 = stops[i1];
    [
        (c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * f).round() as u8,
        (c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * f).round() as u8,
        (c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * f).round() as u8,
    ]
}

const VIRIDIS_STOPS: [[u8; 3]; 16] = [
    [68, 1, 84],
    [72, 23, 105],
    [72, 43, 122],
    [66, 64, 134],
    [57, 85, 140],
    [48, 104, 142],
    [40, 121, 142],
    [33, 138, 141],
    [30, 155, 138],
    [38, 173, 129],
    [62, 189, 114],
    [98, 203, 95],
    [141, 215, 73],
    [186, 222, 47],
    [226, 228, 29],
    [253, 231, 37],
];

const INFERNO_STOPS: [[u8; 3]; 16] = [
    [0, 0, 4],
    [14, 11, 41],
    [40, 11, 84],
    [72, 11, 108],
    [104, 21, 110],
    [136, 34, 106],
    [168, 46, 95],
    [198, 60, 77],
    [222, 81, 56],
    [239, 109, 36],
    [249, 140, 15],
    [252, 173, 18],
    [249, 205, 53],
    [244, 232, 102],
    [245, 249, 152],
    [252, 255, 164],
];

const PLASMA_STOPS: [[u8; 3]; 16] = [
    [13, 8, 135],
    [47, 5, 150],
    [76, 2, 161],
    [104, 0, 168],
    [132, 5, 167],
    [158, 24, 157],
    [181, 47, 140],
    [201, 70, 122],
    [219, 92, 104],
    [234, 114, 87],
    [245, 139, 71],
    [252, 166, 54],
    [253, 195, 40],
    [248, 223, 37],
    [240, 249, 33],
    [240, 249, 33],
];

const JET_STOPS: [[u8; 3]; 9] = [
    [0, 0, 127],
    [0, 0, 255],
    [0, 127, 255],
    [0, 255, 255],
    [127, 255, 127],
    [255, 255, 0],
    [255, 127, 0],
    [255, 0, 0],
    [127, 0, 0],
];

#[inline]
fn turbo_rgb(x: f32) -> [u8; 3] {
    let x = x.clamp(0.0, 1.0);
    let r = 0.13572138
        + x * (4.61539260 + x * (-42.66032258 + x * (132.13108234 + x * (-152.94239396 + x * 59.28637943))));
    let g = 0.09140261
        + x * (2.19418839 + x * (4.84296658 + x * (-14.18503333 + x * (4.27729857 + x * 2.82956604))));
    let b = 0.10667330
        + x * (12.64194608 + x * (-60.58204836 + x * (110.36276771 + x * (-89.90310912 + x * 27.34824973))));
    [
        (r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (b.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

#[inline]
pub fn map_amplitude_to_rgb(norm: f32, cmap: Colormap) -> [u8; 3] {
    let t = norm.clamp(-1.0, 1.0);
    let u01 = (t * 0.5 + 0.5).clamp(0.0, 1.0);
    match cmap {
        Colormap::RedWhiteBlue => {
            // Positive = red, zero = white, negative = blue
            if t >= 0.0 {
                let g = (255.0 * (1.0 - t)).round() as u8;
                let b = (255.0 * (1.0 - t)).round() as u8;
                [255, g, b]
            } else {
                let u = -t;
                let r = (255.0 * (1.0 - u)).round() as u8;
                let g = (255.0 * (1.0 - u)).round() as u8;
                [r, g, 255]
            }
        }
        Colormap::BlueWhiteRed => {
            if t >= 0.0 {
                let r = (255.0 * (1.0 - t)).round() as u8;
                let g = (255.0 * (1.0 - t)).round() as u8;
                [r, g, 255]
            } else {
                let u = -t;
                let g = (255.0 * (1.0 - u)).round() as u8;
                let b = (255.0 * (1.0 - u)).round() as u8;
                [255, g, b]
            }
        }
        Colormap::Grayscale => {
            let v = (u01 * 255.0).round().clamp(0.0, 255.0) as u8;
            [v, v, v]
        }
        Colormap::SeismicClassic => {
            if t >= 0.0 {
                let r = 255;
                let g = (255.0 * (1.0 - 0.85 * t)).round() as u8;
                let b = (240.0 * (1.0 - t)).round() as u8;
                [r, g, b]
            } else {
                let u = -t;
                let r = (230.0 * (1.0 - u)).round() as u8;
                let g = (235.0 * (1.0 - 0.65 * u)).round() as u8;
                let b = (245.0 - 55.0 * u).round() as u8;
                [r, g, b]
            }
        }
        Colormap::Turbo => turbo_rgb(u01),
        Colormap::Jet => sample_lut(&JET_STOPS, u01),
        Colormap::Viridis => sample_lut(&VIRIDIS_STOPS, u01),
        Colormap::Inferno => sample_lut(&INFERNO_STOPS, u01),
        Colormap::Plasma => sample_lut(&PLASMA_STOPS, u01),
    }
}

/// RMS sliding-window Automatic Gain Control (AGC) in O(N) via prefix sums.
pub fn apply_rms_agc(trace: &mut [f32], half_win: usize) {
    let n = trace.len();
    if n == 0 || half_win == 0 {
        return;
    }
    let hw = half_win.min(n);
    let mut prefix_sq = Vec::with_capacity(n + 1);
    prefix_sq.push(0.0_f64);
    let mut acc = 0.0_f64;
    for &v in trace.iter() {
        let vd = if v.is_finite() { v as f64 } else { 0.0 };
        acc += vd * vd;
        prefix_sq.push(acc);
    }
    for i in 0..n {
        let lo = i.saturating_sub(hw);
        let hi = (i + hw + 1).min(n);
        let count = (hi - lo) as f64;
        let sum_sq = (prefix_sq[hi] - prefix_sq[lo]).max(0.0);
        let rms = (sum_sq / count).sqrt() as f32;
        let v = trace[i];
        trace[i] = if rms > 1e-12 && v.is_finite() { v / rms } else { 0.0 };
    }
}

/// Gaussian-weighted Automatic Gain Control (GAGC).
pub fn apply_gaussian_agc(trace: &mut [f32], half_win: usize) {
    let n = trace.len();
    if n == 0 || half_win < 2 {
        return;
    }
    let hw = half_win.min(n);
    let sigma_inv = GAGC_SIGMA_FACTOR / (hw as f32);
    let mut weights = vec![0.0f32; hw + 1];
    for (k, w) in weights.iter_mut().enumerate() {
        let x = (k as f32) * sigma_inv;
        *w = (-x * x).exp();
    }

    let mut out = vec![0.0f32; n];
    for i in 0..n {
        let mut w_sum = weights[0] * trace[i] * trace[i];
        let mut k_norm = weights[0];
        for k in 1..=hw {
            let wk = weights[k];
            if i >= k {
                let v = trace[i - k];
                w_sum += wk * v * v;
                k_norm += wk;
            }
            if i + k < n {
                let v = trace[i + k];
                w_sum += wk * v * v;
                k_norm += wk;
            }
        }
        let rms = (w_sum / k_norm.max(1e-12)).sqrt();
        out[i] = if rms > 1e-12 { trace[i] / rms } else { 0.0 };
    }
    trace.copy_from_slice(&out);
}

/// Zero-phase Ormsby trapezoidal bandpass filter via FFT.
pub fn apply_bandpass(trace: &mut [f32], dt_ms: f32, f1: f32, f2: f32, f3: f32, f4: f32) {
    let n = trace.len();
    if n < 4 || dt_ms <= 0.0 {
        return;
    }
    let nfft = n.next_power_of_two();
    let mut planner = FftPlanner::<f32>::new();
    let fft_fwd = planner.plan_fft_forward(nfft);
    let fft_inv = planner.plan_fft_inverse(nfft);

    let mut buf = vec![Complex::new(0.0f32, 0.0f32); nfft];
    for (i, &v) in trace.iter().enumerate() {
        buf[i].re = v;
    }

    fft_fwd.process(&mut buf);

    let fs = 1000.0 / dt_ms;
    let df = fs / (nfft as f32);

    for (k, c) in buf.iter_mut().enumerate() {
        let fk = if k <= nfft / 2 {
            k as f32 * df
        } else {
            (nfft - k) as f32 * df
        };
        let gain = if fk < f1 || fk > f4 {
            0.0
        } else if fk < f2 && f2 > f1 {
            (fk - f1) / (f2 - f1)
        } else if fk > f3 && f4 > f3 {
            (f4 - fk) / (f4 - f3)
        } else {
            1.0
        };
        *c *= gain;
    }

    fft_inv.process(&mut buf);
    let inv_n = 1.0 / (nfft as f32);
    for (i, v) in trace.iter_mut().enumerate() {
        *v = buf[i].re * inv_n;
    }
}

/// Compute averaged amplitude spectrum in dB for a slice of traces.
pub fn compute_amplitude_spectrum(traces: &[&[f32]], dt_ms: f32) -> Vec<(f32, f32)> {
    if traces.is_empty() || dt_ms <= 0.0 {
        return Vec::new();
    }
    let n = traces[0].len();
    if n < 4 {
        return Vec::new();
    }
    let nfft = n.next_power_of_two().max(256);
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(nfft);

    let half = nfft / 2 + 1;
    let mut avg_mag = vec![0.0f64; half];
    let mut buf = vec![Complex::new(0.0f32, 0.0f32); nfft];

    for tr in traces {
        for c in buf.iter_mut() {
            *c = Complex::new(0.0, 0.0);
        }
        let len = tr.len().min(nfft);
        // Hann window to reduce spectral leakage
        for i in 0..len {
            let w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (len.saturating_sub(1).max(1) as f32)).cos());
            buf[i].re = tr[i] * w;
        }
        fft.process(&mut buf);
        for k in 0..half {
            avg_mag[k] += buf[k].norm() as f64;
        }
    }

    let inv_cnt = 1.0 / (traces.len() as f64);
    let mut max_mag = 1e-12f64;
    for m in &mut avg_mag {
        *m *= inv_cnt;
        if *m > max_mag {
            max_mag = *m;
        }
    }

    let fs = 1000.0 / dt_ms;
    let df = fs / (nfft as f32);
    let mut out = Vec::with_capacity(half);
    for (k, &m) in avg_mag.iter().enumerate() {
        let freq = k as f32 * df;
        let db = 20.0 * ((m / max_mag).max(1e-6)).log10() as f32;
        out.push((freq, db));
    }
    out
}

/// Compute single-trace FFT amplitude spectrum (dB) and phase spectrum (radians, -pi..pi).
pub fn compute_trace_fft(trace: &[f32], dt_ms: f32) -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
    let n = trace.len();
    if n < 4 || dt_ms <= 0.0 {
        return (Vec::new(), Vec::new());
    }
    let nfft = n.next_power_of_two().max(256);
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(nfft);

    let mut buf = vec![Complex::new(0.0f32, 0.0f32); nfft];
    for i in 0..n {
        let w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (n.saturating_sub(1).max(1) as f32)).cos());
        buf[i].re = trace[i] * w;
    }
    fft.process(&mut buf);

    let half = nfft / 2 + 1;
    let mut max_mag = 1e-12f32;
    for c in &buf[..half] {
        let m = c.norm();
        if m > max_mag {
            max_mag = m;
        }
    }

    let fs = 1000.0 / dt_ms;
    let df = fs / (nfft as f32);
    let mut amp_db = Vec::with_capacity(half);
    let mut phase_rad = Vec::with_capacity(half);
    for (k, c) in buf[..half].iter().enumerate() {
        let freq = k as f32 * df;
        let db = 20.0 * ((c.norm() / max_mag).max(1e-6)).log10();
        let ph = c.im.atan2(c.re);
        amp_db.push((freq, db));
        phase_rad.push((freq, ph));
    }
    (amp_db, phase_rad)
}

/// Resample a SeismicVolume to `new_dt_ms` using linear interpolation.
pub fn resample_volume(vol: &SeismicVolume, new_dt_ms: f32) -> SeismicVolume {
    if new_dt_ms <= 0.05 || (new_dt_ms - vol.dt_ms).abs() < 1e-4 {
        return vol.clone();
    }
    let total_ms = (vol.nz.saturating_sub(1) as f32) * vol.dt_ms;
    let new_nz = ((total_ms / new_dt_ms).floor() as usize + 1).max(2);
    let mut new_samples = Vec::with_capacity(vol.n_traces * new_nz);

    for ti in 0..vol.n_traces {
        let base = ti * vol.nz;
        let tr = &vol.samples[base..base + vol.nz];
        for iz in 0..new_nz {
            let t_ms = iz as f32 * new_dt_ms;
            let f_idx = t_ms / vol.dt_ms;
            let i0 = (f_idx.floor() as usize).min(vol.nz.saturating_sub(1));
            let i1 = (i0 + 1).min(vol.nz.saturating_sub(1));
            let frac = (f_idx - i0 as f32).clamp(0.0, 1.0);
            let v = tr[i0] * (1.0 - frac) + tr[i1] * frac;
            new_samples.push(v);
        }
    }

    let mut out = vol.clone();
    out.nz = new_nz;
    out.dt_ms = new_dt_ms;
    out.samples = new_samples;
    out.bin_header.sample_interval_us = (new_dt_ms * 1000.0).round() as i16;
    out.bin_header.samples_per_trace = new_nz as i16;
    out.bin_header.sync_to_raw();
    for th in &mut out.trace_headers {
        th.sample_count = new_nz as i16;
        th.sample_interval_us = out.bin_header.sample_interval_us;
        th.sync_to_raw();
    }
    out.recompute_stats();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequential_colormaps_produce_valid_distinct_endpoints() {
        for cm in [
            Colormap::Turbo,
            Colormap::Jet,
            Colormap::Viridis,
            Colormap::Inferno,
            Colormap::Plasma,
        ] {
            assert!(cm.is_sequential());
            let c_lo = map_amplitude_to_rgb(-1.0, cm);
            let c_mid = map_amplitude_to_rgb(0.0, cm);
            let c_hi = map_amplitude_to_rgb(1.0, cm);
            assert_ne!(c_lo, c_hi);
            assert_ne!(c_lo, c_mid);
        }
        assert!(!Colormap::RedWhiteBlue.is_sequential());
    }

    #[test]
    fn symmetric_percentile_clip_rejects_singularities() {
        let mut data: Vec<f32> = (-100..=100).map(|i| i as f32 * 0.01).collect();
        data.push(1.0e6);
        data.push(-1.0e6);
        let (lo, hi) = compute_clip_range(&data, ClipMode::SymmetricPercentile, 98.0, 0.0, 0.0);
        assert!(lo < 0.0 && hi > 0.0);
        assert!((lo + hi).abs() < 1e-5);
        assert!(hi < 5.0, "singularity leaked into clip: {hi}");
    }

    #[test]
    fn asymmetric_percentile_clip_preserves_positive_velocity_range() {
        let mut data: Vec<f32> = (0..1000).map(|i| 1500.0 + (i as f32 / 999.0) * 3000.0).collect();
        data.push(1.0e5);
        data.push(10.0);
        let (lo, hi) = compute_clip_range(&data, ClipMode::AsymmetricPercentile, 99.0, 0.0, 0.0);
        assert!(lo >= 1490.0 && lo <= 1600.0, "unexpected lo: {lo}");
        assert!(hi >= 4400.0 && hi <= 4600.0, "unexpected hi: {hi}");
    }

    #[test]
    fn asymmetric_manual_normalize_and_display_range() {
        let lo = 1500.0;
        let hi = 4500.0;
        assert!((normalize_range(1500.0, lo, hi, 1.0) + 1.0).abs() < 1e-5);
        assert!((normalize_range(3000.0, lo, hi, 1.0)).abs() < 1e-5);
        assert!((normalize_range(4500.0, lo, hi, 1.0) - 1.0).abs() < 1e-5);
        let (d_lo, d_hi) = effective_display_range(lo, hi, 2.0);
        assert!((d_lo - 2250.0).abs() < 1e-3);
        assert!((d_hi - 3750.0).abs() < 1e-3);
    }

    #[test]
    fn rms_agc_matches_naive_and_handles_zeros() {
        let orig: Vec<f32> = (0..64)
            .map(|i| {
                let env = if i < 20 { 0.2 } else if i < 45 { 5.0 } else { 0.5 };
                env * ((i as f32 * 0.37).sin())
            })
            .collect();
        let hw = 7usize;
        let mut fast = orig.clone();
        apply_rms_agc(&mut fast, hw);

        for i in 0..orig.len() {
            let lo = i.saturating_sub(hw);
            let hi = (i + hw + 1).min(orig.len());
            let sum_sq: f64 = orig[lo..hi].iter().map(|&v| (v as f64) * (v as f64)).sum();
            let rms = (sum_sq / (hi - lo) as f64).sqrt() as f32;
            let expected = if rms > 1e-12 { orig[i] / rms } else { 0.0 };
            assert!(
                (fast[i] - expected).abs() < 1e-5,
                "mismatch at {i}: fast={} expected={expected}",
                fast[i]
            );
        }

        let mut zeros = vec![0.0_f32; 32];
        apply_rms_agc(&mut zeros, 5);
        assert!(zeros.iter().all(|&v| v == 0.0 && v.is_finite()));
    }
}
