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
}

impl Colormap {
    pub fn label(self) -> &'static str {
        match self {
            Colormap::RedWhiteBlue => "Red-White-Blue",
            Colormap::BlueWhiteRed => "Blue-White-Red",
            Colormap::Grayscale => "Grayscale",
            Colormap::SeismicClassic => "Seismic Classic",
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

/// Normalize an amplitude value using either custom `[clip_min, clip_max]` or symmetric `auto_clip_val`, scaled by per-object `gain`.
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
        let lo = clip_min.min(clip_max);
        let hi = clip_max.max(lo + 1e-9);
        let mid = 0.5 * (lo + hi);
        let half = 0.5 * (hi - lo);
        ((amp - mid) / half) * gain
    } else {
        let denom = auto_clip_val.max(1e-9);
        (amp / denom) * gain
    }
}

#[inline]
pub fn map_amplitude_to_rgb(norm: f32, cmap: Colormap) -> [u8; 3] {
    let t = norm.clamp(-1.0, 1.0);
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
            let v = ((t * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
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
    }
}

/// RMS sliding-window Automatic Gain Control (AGC).
pub fn apply_rms_agc(trace: &mut [f32], half_win: usize) {
    let n = trace.len();
    if n == 0 || half_win == 0 {
        return;
    }
    let mut out = vec![0.0f32; n];
    let hw = half_win.min(n);
    for i in 0..n {
        let lo = i.saturating_sub(hw);
        let hi = (i + hw + 1).min(n);
        let count = (hi - lo) as f32;
        let mut sum_sq = 0.0f32;
        for &v in &trace[lo..hi] {
            sum_sq += v * v;
        }
        let rms = (sum_sq / count).sqrt();
        out[i] = if rms > 1e-12 { trace[i] / rms } else { 0.0 };
    }
    trace.copy_from_slice(&out);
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
