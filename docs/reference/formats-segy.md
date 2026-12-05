# Supported formats and SEG-Y header bytes

Simple Seismic Viewer opens large surveys without loading whole volumes into RAM — only the slices you view are read from disk or network.

## Supported seismic formats

| Format | Extensions / Structure | What is supported |
| :--- | :--- | :--- |
| **SEG-Y** | `.sgy`, `.segy` | Rev 0, Rev 1, and Rev 2; **Big-endian and Little-endian** (auto-detected or manual); 2D lines, regular 3D cubes, irregular 3D surveys, pre-stack/5D multi-header filtering & `Mean stack`, and Extended Textual File Headers. |
| **Zarr** | `.zarr/` directory or remote prefix | Zarr **v2** and **v3** chunked N-D arrays with **Blosc**, **Zstd**, **Gzip**, and **ZFP** compression over local disk, SSH/SFTP, S3, GCS, and HTTPS. |
| **MDIO** | `.mdio/` directory or remote prefix | Native **MDIO v0** and **v1** seismic stores over local disk, SSH/SFTP, S3, GCS, and HTTPS. |
| **Derived Volumes** | Virtual (in-memory) | `Raw (A - B)`, `Abs |A - B|`, `Trace L1`, `Trace L2`, and `Per-Trace RMS` computed on the fly per slice — nothing written to disk. |

## SEG-Y sample formats

Both **Big-endian** and **Little-endian** byte orders are supported for all sample formats below:

| Binary header code (bytes 3225–3226) | Format | Bytes / sample |
| :---: | :--- | :---: |
| `1` | IBM 32-bit floating point | 4 |
| `2` | 32-bit signed integer | 4 |
| `3` | 16-bit signed integer | 2 |
| `5` | IEEE 32-bit floating point | 4 |
| `6` | IEEE 64-bit floating point (Rev 2) | 8 |
| `8` | 8-bit signed integer | 1 |
| `9` | 64-bit signed integer (Rev 2) | 8 |
| `10` | 32-bit unsigned integer (Rev 2) | 4 |
| `11` | 16-bit unsigned integer (Rev 2) | 2 |
| `12` | 64-bit unsigned integer (Rev 2) | 8 |
| `16` | 8-bit unsigned integer (Rev 2) | 1 |

!!! note "Unsupported legacy codes"
    Code `4` (fixed-point with gain) and 24-bit integer codes (`7`, `15`) are not supported; the viewer displays a clear error message if a file uses them.

## Default SEG-Y trace header byte locations

By default, Simple Seismic Viewer reads standard SEG-Y Rev 1 / Rev 2 trace header positions (1-based byte numbers inside the 240-byte trace header):

| Field | Default bytes (1-based) | Type | Used for | Configurable? |
| :--- | :---: | :---: | :--- | :---: |
| **Inline number** | `189–192` | `int32` | 3D grid geometry, axis labels | Yes (auto-detect or manual `int32`/`int16`) |
| **Crossline number** | `193–196` | `int32` | 3D grid geometry, axis labels | Yes (auto-detect or manual `int32`/`int16`) |
| **CDP X** | `181–184` | `int32` | Ruler distances, Header Plot | Yes (in *Advanced*) |
| **CDP Y** | `185–188` | `int32` | Ruler distances, Header Plot | Yes (in *Advanced*) |
| **Coordinate scalar** | `71–72` | `int16` | Scaling `CDP X / Y` (`>0` multiply, `<0` divide) | Yes (in *Advanced*) |
| **CDP** | `21–24` | `int32` | 2D gathers, Header Filters | Fixed (or custom filter byte) |
| **Offset** | `37–40` | `int32` | Header Plot, Header Filters | Fixed (or custom filter byte) |
| **Delay recording time (`t0`)** | `109–110` | `int16` | Vertical time axis start (ms) | Fixed |
| **Samples per trace** | `115–116` | `int16` | Endianness verification | Fixed |
| **Sample interval (`dt`)** | `117–118` | `int16` | Vertical time axis step (µs) | Fixed |

To change Inline, Crossline, CDP X/Y, or Coordinate scalar bytes — or let the viewer detect them automatically — see [Open a SEG-Y and fix its geometry](../workflows/segy-geometry.md).

## Extended Textual File Headers

SEG-Y Rev 1 / Rev 2 files that declare `N > 0` Extended Textual File Header records in binary header bytes `3505–3506` are offset automatically by `N × 3200` bytes so trace reading starts at the exact first trace.
