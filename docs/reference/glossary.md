# Glossary

Plain-language definitions of seismic and viewer terms used throughout this guide.

**AGC (Automatic Gain Control)**
:   A sliding-window amplitude normalization that boosts weak deep reflections so they are easier to see alongside strong shallow arrivals.

**Arbitrary Cut**
:   An oblique vertical or dipping slice through a 3D cube at any azimuth and dip angle, not restricted to inline or crossline axes.

**Asymmetric / Symmetric Percentile Clipping (`Asym %` / `Sym %`)**
:   Automatic color-scale range selection. Use **Sym %** (centered around zero) for seismic reflection amplitudes, and **Asym %** for positive-only properties such as velocity ($V_p$) or impedance.

**Byte Order (Big-endian / Little-endian)**
:   The order in which multi-byte numbers are stored in a SEG-Y file. Traditional SEG-Y files are **Big-endian**, whereas Seismic Unix and some PC exports write **Little-endian**. Simple Seismic Viewer detects this automatically.

**CDP (Common Depth Point) / CMP**
:   A midpoint bin on the subsurface grid; `CDP X` and `CDP Y` store its map coordinates (scaled by the coordinate scalar in byte 71).

**Crossline (Xline)**
:   A vertical 2D section perpendicular to the primary acquisition (inline) direction.

**Derived Volume**
:   A virtual volume computed on the fly from two loaded volumes (such as `Raw A - B`, `Abs |A - B|`, or per-trace `RMS`) without writing a new file to disk.

**EBCDIC Textual Header**
:   The 3200-byte human-readable text block at the start of a SEG-Y file, typically containing acquisition, processing history, projection, and byte-location notes.

**FWI (Full Waveform Inversion)**
:   An iterative seismic imaging method that updates a subsurface velocity model across dozens of iterations — often inspected as a **4D Animation**.

**Geometry Index (`.idx`)**
:   A small cached lookup table created once for irregular 3D SEG-Y surveys (surveys with missing traces or non-rectangular outlines) so subsequent opens and slices are instant.

**Inline**
:   A vertical 2D section parallel to the primary acquisition direction.

**MDIO / Zarr**
:   Modern cloud-native, chunked seismic storage formats that allow fast slicing along all three axes (Inline, Crossline, and Time Slice) over S3, GCS, HTTP, or SSH.

**Ormsby Bandpass Filter**
:   A zero-phase trapezoidal frequency filter defined by four corner frequencies (`f1`–`f2`–`f3`–`f4` Hz) to isolate a frequency band during trace QC.

**Swipe Curtain**
:   A layer-blending mode with a draggable divider that reveals Dataset A on one side and Dataset B on the other.

**Time Slice (Z Slice)**
:   A horizontal map-view slice through a 3D seismic cube at a constant two-way travel time (ms) or depth.
