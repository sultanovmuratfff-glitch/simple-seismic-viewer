# Your first survey in 5 minutes

This short walkthrough takes you from opening a folder of seismic data to slicing in 2D, rotating a 3D cube, and checking a trace spectrum.

## 1. Prepare a sample survey

You can use any folder on your computer that contains one or more `.sgy` / `.segy`, Zarr, or MDIO datasets.

If you do not have a survey handy, the open **Netherlands Offshore F3 Block** 3D seismic survey (provided by dGB Earth Sciences / NLOG under CC BY-SA) is an ideal test dataset:

- Download the F3 3D SEG-Y volume from [TerraNubis (F3 Demo)](https://terranubis.com/datainfo/F3-Demo-2023) and place it in a folder such as `~/Seismic/F3_Netherlands/`.

## 2. Open the project folder

Simple Seismic Viewer works on **project folders** rather than single isolated files — every dataset inside the folder appears in the **Project Objects** sidebar, and your workspace layouts are saved automatically per folder.

=== "macOS"
    Press ++cmd+o++ or choose **File → Open Local Folder...** (or drag the folder from Finder onto the window).

=== "Windows"
    Press ++ctrl+o++ or choose **File → Open Local Folder...** (or drag the folder from File Explorer onto the window).

=== "Linux"
    Press ++ctrl+o++ or choose **File → Open Local Folder...** (or drag the folder from your file manager onto the window).

![2D Seismic Exploration](../assets/2d-exploration.png)

## 3. Display a 2D section and step through slices

1. Drag your 3D survey from **Project Objects** on the left onto the main viewport.
2. Use the viewport toolbar at the top of the pane:
   - Switch between **Inline**, **Crossline**, **Time Slice**, and **Arbitrary Cut**.
   - Click `<` / `>` to step through slices, or change the step size next to the arrows.
   - Toggle **1:1** to lock true aspect ratio, or click the palette icon to show the **Colorbar**.
3. Pan by dragging on the section, and zoom with your mouse wheel or trackpad pinch.

!!! tip "Did your cube look scrambled or open as a 2D line?"
    Some SEG-Y exports store inline and crossline numbers in non-standard header bytes. If Simple Seismic Viewer detects a 3D grid in another byte location, a blue banner appears at the top of the workspace — click **Use these** to fix it in one click. See [Open a SEG-Y and fix its geometry](../workflows/segy-geometry.md).

## 4. Switch to an interactive 3D cube

1. Click the **`2D` / `3D`** toggle in the top-right corner of the viewport bar.
2. Drag to orbit the 3D cube and scroll/pinch to zoom.
3. Open **Window Objects** (the list icon on the top-left of the viewport) to toggle individual **Inline**, **Crossline**, and **Z** planes, enable **Cutaway** mode, or slice along an arbitrary **Cut Plane**.

![3D Cube View](../assets/3d-cube.png)

## 5. Inspect a single trace and its spectrum

1. Switch back to **2D** and click anywhere on the seismic section.
2. A **1D Trace** panel opens showing the exact waveform at that location alongside its **FFT Amplitude & Phase** spectrum.
3. Try toggling **AGC** or adjusting the **Bandpass (`f1`–`f4`)** cutoffs to test a filter on the fly.
4. Press ++esc++ when you want to close the 1D trace inspector.

## Where to go next

- Take a 2-minute [Interface tour](interface-tour.md) to see where every control lives.
- Connect to your cluster in [View data on an HPC cluster](../workflows/hpc-cluster.md).
- Compare two processing runs side by side in [Compare two processing runs](../workflows/compare-runs.md).
