# Open a SEG-Y and fix its geometry

SEG-Y files coming out of different processing packages or archive exports do not always place **Inline** and **Crossline** numbers in the standard Rev 1 byte positions (`189` and `193`), and some tools write **Little-endian** files instead of standard **Big-endian**.

Simple Seismic Viewer handles both automatically — and gives you live preview controls when a file needs manual adjustment.

![Headers and Structure Inspector](../assets/headers-structure.png)

## 1. Automatic detection (most files)

When you open a folder containing SEG-Y files:

1. **Byte order is detected automatically** (Big-endian or Little-endian), including SEG-Y Rev 2 markers and binary-header checks. Little-endian files show an `LE` badge in **Project Objects**.
2. **Standard bytes (`189 / 193`) are checked first.** If they form a regular 3D grid, the volume opens immediately with no prompts.
3. **If standard bytes do not form a 3D grid**, the viewer scans a sample of trace headers to see if another pair of header bytes forms a clean 3D grid.
   - When a confident match is found, a blue banner appears at the top of your workspace:
     > *`survey.sgy: Inline/crossline not found in standard bytes (189/193). Found a 3D grid using bytes 9 / 21 (est. 651 × 951).`*
   - Click **Use these** to reopen the cube immediately as a 3D volume, **Details...** to inspect the values first, or **Keep as is** if the file is genuinely a 2D line.

## 2. Set custom header bytes manually (with live preview)

If you know the exact byte positions from the processing report or EBCDIC header (or want to verify them):

1. Click the dataset in **Project Objects**, then click the **Headers / Structure** icon (table icon) on the left rail.
2. Expand **Geometry & Byte Order** below the EBCDIC Textual Header.
3. Choose **Byte order** (`Auto`, `Big-endian`, or `Little-endian`) if needed.
4. Enter the 1-based **Inline byte** and **Crossline byte** — or click **Detect automatically** to let the viewer search again, or **Standard (189 / 193)** to restore standard bytes.
5. Expand **Advanced (CDP X/Y, scalar, integer size)** if your file uses `int16` instead of `int32`, or stores **CDP X / CDP Y** or **Coordinate scalar** in non-standard positions.
6. Check the **live preview** right below the inputs:
   - Green: **3D regular grid** with exact inline × crossline counts.
   - Amber: **3D irregular grid** — the viewer will build a small geometry index once and cache it on disk.
   - Red: **Values look constant or mismatched** — adjust the byte numbers before applying.
7. Optionally check **Use for all SEG-Y files in this folder** if every file in the delivery shares the same header layout.
8. Click **Apply & Reopen**.

## 3. How settings are remembered

Settings are saved automatically per folder with the priority **file → folder → automatic**:

- A setting applied to a single file is remembered only for that file.
- Checking **Use for all SEG-Y files in this folder** applies to all SEG-Y files in that folder that do not have their own per-file override.
- There is no global override across unrelated folders, so standard SEG-Y surveys in other projects are never affected.
- Click **Reset to auto / standard** at any time to clear custom settings for a file.

## 4. Irregular surveys & indexing

If your 3D survey has missing traces, dead corners, or non-rectangular acquisition geometry:

- Small and medium surveys (up to 50,000 traces) are indexed automatically on open.
- Larger irregular surveys open immediately in **2D fallback** mode so you never wait on a slow network or cluster link. To build the exact 3D index on demand, open **Tools → Cache & Storage...** and click **Build .idx** next to the volume. The index is saved in your local disk cache so the survey opens instantaneously next time.

## If something goes wrong

- **The section looks scrambled or diagonal:** Inline and Crossline may be swapped, or one of them is a 2-byte (`int16`) field instead of 4-byte (`int32`). Open **Geometry & Byte Order → Advanced** and inspect the first 6 rows in the live preview table.
- **Trace amplitudes look like random noise or huge spikes (`1e+38`):** The file is probably **Little-endian** (or the binary header sample format code is wrong). Try switching **Byte order** between **Big-endian** and **Little-endian** in **Geometry & Byte Order**.
- **My survey has multiple offsets per Inline/Crossline bin (pre-stack / 5D):** Open **Header Filters** in **Window Objects** (or in **Headers / Structure**) to filter by `Offset`, `CDP`, or any custom byte, or switch duplicate handling to **Mean stack**.
