# Watch FWI / RTM iterations live (4D)

When running **Full Waveform Inversion (FWI)**, **RTM** iterations, or **4D time-lapse** reservoir monitoring, you often have dozens of 3D cubes (`vp_iter_000.sgy`, `vp_iter_001.sgy`, ...) sitting in a local or cluster folder. Simple Seismic Viewer turns them into a smooth 4D animation — and can watch the folder live while your cluster writes new iterations.

![60-Iteration 4D Seismic Animation in 3D Cutaway View](../assets/4d-animation.gif)

## 1. Build a 4D animation series

1. Open the local or remote folder containing your iteration cubes (for example over [SSH on your HPC cluster](hpc-cluster.md)).
2. Choose **Tools → 4D Animation...** to open the **4D Animation Builder**.
3. Give the series a name (such as `FWI Velocity Updates`), filter/select your iteration cubes in order, and click **Save**.
4. The series appears under **4D Animations** in **Project Objects**. Drag it onto any 2D or 3D viewport.

!!! tip "Consistent naming saves time"
    Zero-padded filenames like `vp_iter_000.sgy`, `vp_iter_001.sgy`, ..., `vp_iter_059.sgy` sort in exact numerical order automatically.

## 2. Scrub, play, and lock the color scale

Once a 4D series is loaded into a viewport, the **4D Scrubber** appears along the bottom of the pane:

- Click **Play / Pause** or drag the frame slider to step through iterations in 2D or 3D (including **3D Cutaway** mode).
- Adjust **FPS** and toggle **Loop** as needed.
- Turn on **Clip Locked** so the color scale stays fixed across all frames — this ensures you see true velocity or amplitude evolution instead of per-frame auto-rescaling.
- Put two viewports side by side (`Layout: 1 × 2`), turn on **Link**, and watch a 2D Inline and a 3D Cutaway animate in lockstep.

## 3. Follow a running cluster job in Live mode

1. Toggle **Live** on the 4D Scrubber.
2. Every few seconds, Simple Seismic Viewer checks the folder (local or remote SSH/Cloud) for newly written or updated files matching your series and automatically appends new iterations as they arrive.
3. Because only the visible slice of each frame is read, you can monitor a multi-terabyte FWI run from your laptop without slowing down the cluster.

## If something goes wrong

- **Frames jump in brightness from one iteration to the next:** Enable **Clip Locked** on the 4D Scrubber, or set a **Manual** `[Min, Max]` range in **Window Objects**.
- **New iterations do not appear in Live mode:** Make sure the cluster job has finished writing and closing the file (partial files still being written may have incomplete headers until flushed). Click the refresh icon in **Project Objects** to force an immediate rescan.
