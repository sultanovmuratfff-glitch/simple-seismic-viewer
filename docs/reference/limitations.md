# Known limitations

Simple Seismic Viewer is focused on fast, reliable, read-only visualization and QC. Here is what it intentionally does **not** do today:

- **Read-only viewer (no SEG-Y editing/export):** Your original seismic files are never modified on disk. Changes in *Headers / Structure* (`Apply Header Changes`), AGC, and bandpass filters apply only in memory for display and QC.
- **No horizon picking, fault interpretation, or well-log display:** For full structural interpretation and well-tie workflows, use a dedicated interpretation package after quick QC here.
- **Legacy SEG-Y sample codes `4`, `7`, and `15`:** Fixed-point with gain (`4`) and 24-bit integer formats (`7`, `15`) are not supported. All standard Rev 1 and Rev 2 formats (`1`, `2`, `3`, `5`, `6`, `8`, `9`, `10`, `11`, `12`, `16`) are supported in both Big-endian and Little-endian.
- **Variable-length traces & variable extended textual headers (`-1`):** SEG-Y files with variable trace lengths (`fixed_length_flag = 0`) or an unspecified number of extended textual headers (`-1` terminated by `((SEG: EndText))`) are not yet supported.
- **Time-slice speed on remote SEG-Y:** Because SEG-Y stores traces sequentially, reading a horizontal Time Slice over SSH or S3 touches every trace in the cube. For fast interactive time-slicing over a network, convert or store cubes in **Zarr** or **MDIO**.
- **Interactive PNG export:** Use your OS screenshot tool (or the scripted CLI `--screenshot` flag for automated workflows).
