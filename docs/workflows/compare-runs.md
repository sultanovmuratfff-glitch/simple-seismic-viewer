# Compare two processing runs

Whether you are comparing **PSTM vs PSDM**, checking **before and after denoising**, or inspecting a **velocity model overlaid on a seismic image**, Simple Seismic Viewer gives you three fast ways to compare datasets: linked side-by-side panes, in-pane layer blending, and on-the-fly Difference / Norm volumes.

![Side-by-side Linked Comparison Workspace](../assets/compare-runs.png)

## Option 1 — Linked side-by-side view

1. In the top workspace bar, set **`Layout: 1 × 2`**.
2. Drag Run A (for example `pstm_stack.sgy`) onto Window `#1`, and Run B (`psdm_stack.sgy`) onto Window `#2`.
3. Click the **Link** button in the top-right toolbar of both windows.
4. Now stepping slices, panning, zooming, or orbiting in 3D moves both windows together.

## Option 2 — Overlay and swipe inside one window

1. Drag **both** Run A and Run B into the **same** viewport window.
2. Open **Window Objects** (the list icon in the top-left of the viewport).
3. Adjust each layer independently — for example, give a velocity model a sequential colormap (**Turbo** or **Viridis**) with **Asym %** clipping, and keep the seismic image in **Grayscale** or **Red-White-Blue** with **Sym %** clipping.
4. Pick a **Layer Blend** mode:

| Blend mode | Best for |
| :--- | :--- |
| **Swipe Curtain** | Drag a vertical or horizontal divider back and forth across the section to compare before/after processing directly. |
| **Wiggle over Color** | Display seismic wiggles on top of a colored attribute, velocity model, or impedance cube. |
| **Alpha** | Smooth transparency blend between two cubes (great for velocity overlaid on reflectivity). |
| **Checkerboard** | Alternating tiles of Dataset A and Dataset B to check reflector alignment across the whole section. |
| **Interleaved** | Alternating blocks of traces from A and B to spot subtle phase or timing shifts. |

## Option 3 — Compute an instant Difference or Norm volume

When subtle changes are hard to spot by eye, compute a virtual difference volume — **nothing is written to disk**, and every slice is computed on the fly:

1. Choose **Tools → Difference / Norm...**.
2. Select **Volume A** and **Volume B** (they must share the same grid dimensions).
3. Choose a metric:
   - **`Raw (A - B)`** — signed amplitude difference (shows residual signal and polarity).
   - **`Abs |A - B|`** — absolute magnitude of change.
   - **`Trace L1`** / **`Trace L2`** / **`Per-Trace RMS`** — per-trace misfit norms for quick quantitative QC.
4. Give the derived volume a name and click **Create**. It appears under **Derived** in **Project Objects** — drag it into any 2D or 3D viewport just like a normal dataset.

!!! tip "Lock the color scale for fair comparisons"
    In **Window Objects**, switch clipping from `Sym %` to **`Manual`** and enter the same `[Min, Max]` range on both windows (or on the Difference volume) so amplitude changes are not hidden by automatic per-slice rescaling.

## If something goes wrong

- **"Dimension mismatch" when creating a Difference volume:** Both datasets must have the same number of inlines, crosslines, and samples per trace. Check each dataset's dimensions in **Headers / Structure**.
- **Two layers look misaligned in Swipe Curtain:** Verify that both files have the same inline/crossline numbering and start time (`t0`).
