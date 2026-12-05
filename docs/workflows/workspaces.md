# Organize workspaces and linked views

When doing QC on a real survey, you often want several views open at once — an Inline, a Crossline, a Time Slice, a 3D Cutaway, and a comparison grid. Simple Seismic Viewer gives you **15 persistent workspaces** for every project folder.

## 1. Switch between 15 independent workspaces

- Click numbers **`1`–`15`** on the left icon rail.
- Each workspace has its own color dot, grid layout (`N × M`), loaded datasets, colormaps, clipping, and slice positions.
- Everything is saved automatically **per folder** (local or remote). When you reopen a folder next week, all 15 workspaces return exactly as you left them.

## 2. Build custom `N × M` grids

1. In the top workspace bar, set **`Layout: Rows × Columns`** (up to `20 × 20`).
2. Drag the borders between panes to give one view more room — or adjust the exact **`Win: W × H`** pixel dimensions for the active pane.
3. If your panes are larger than the screen, scrollbars appear automatically so you can pan around a large workspace wall.
4. Click **Fit** at any time to reset all panes to equal proportions inside the window.

## 3. Link viewports so they move together

Click the **Link** button in the toolbar of two or more viewports to synchronize them:

- Stepping **Inline**, **Crossline**, or **Time Slice** updates all linked panes together.
- **Pan and zoom** stay locked across linked 2D sections.
- **3D camera orbit and zoom** stay synchronized across linked 3D cubes.
- **4D animation playback** stays in lockstep across linked panes.

!!! tip "Recommended 4-pane QC layout (`2 × 2`)"
    - Top-left: **Inline** (2D, Linked)
    - Top-right: **Crossline** (2D, Linked)
    - Bottom-left: **Time Slice** (2D, Linked)
    - Bottom-right: **3D Cutaway** (3D, Linked)

    Save this in **Workspace 1**, and keep **Workspace 2** as a `1 × 2` comparison grid!
