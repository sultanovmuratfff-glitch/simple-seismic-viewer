# Quick trace QC: spectrum, AGC, bandpass & headers

Simple Seismic Viewer includes fast, non-destructive QC tools so you can check frequency content, test filters, measure travel times and distances, and inspect trace headers without leaving the viewer.

## 1. Inspect a 1D trace and its frequency spectrum

1. In any **2D** viewport, **click on a trace**.
2. A **1D Trace** panel opens alongside the section showing:
   - The raw 1D waveform (amplitude vs time).
   - The **FFT Amplitude Spectrum** and **Phase Spectrum** (in Hz).
3. Press ++esc++ (or click the close button) to clear the selected trace.

## 2. Test AGC and Ormsby bandpass filters on the fly

Filters run in memory on the displayed data — your original files are never modified:

- **2D Section AGC:** Open **Window Objects** and toggle **AGC** (with configurable window length in ms) to balance weak deep reflectors against strong shallow arrivals.
- **1D Trace DSP:** Inside the **1D Trace** window, toggle **RMS AGC**, apply a zero-phase **Ormsby Bandpass filter (`f1`–`f2`–`f3`–`f4` Hz)**, or test **resampling**, and immediately watch how both the waveform and the FFT spectrum respond.

## 3. Measure distances and travel times with the Ruler

1. Press ++r++ (or click **Ruler** inside **Window Objects**) on an active 2D viewport.
2. Click two points on the seismic section to measure:
   - Horizontal trace / coordinate distance ($\Delta x$, in meters or feet using the scaled `CDP X / CDP Y` coordinates when present).
   - Vertical time / depth difference ($\Delta t$ in ms).
   - Apparent slope / velocity.
3. Press ++r++ again to exit ruler mode.

## 4. Plot trace header curves above the section

1. Click the **Header Plot** icon in the viewport toolbar.
2. In **Window Objects**, choose which trace header to plot across the top of the 2D section:
   - `Offset`, `CDP X`, `CDP Y`, `Elevation`, `Inline / Xline`, or `Trace Seq`.

This makes it easy to spot missing offsets, coordinate jumps, or statics anomalies directly above the seismic image.

## 5. Browse EBCDIC, Binary & Trace Headers

Click the **Headers / Structure** icon (table icon) on the left rail to open the full inspector:

![Headers and Structure Inspector](../assets/headers-structure.png)

- **Left column:** EBCDIC Textual Header, **Geometry & Byte Order** settings, Binary Header summary, and **Header Filters** (for multi-header 5D/pre-stack filtering and `Mean stack`).
- **Middle column:** Paged **Trace Headers** table across hundreds of thousands of traces. Type a trace number in `#` to jump directly to any trace.
- **Right column:** Click any row in the Trace Headers table to load and inspect that trace's exact sample values on demand.
- Drag the vertical dividers between columns to resize them.

## If something goes wrong

- **Ruler shows trace count instead of meters:** The file's `CDP X / CDP Y` headers may be zero or in non-standard bytes. Check **Headers / Structure → Geometry & Byte Order → Advanced** to verify where `CDP X`, `CDP Y`, and `Coord scalar` are stored.
- **Frequency axis in FFT looks wrong:** Check **Sample Interval (µs)** in the Binary Header under **Headers / Structure**.
