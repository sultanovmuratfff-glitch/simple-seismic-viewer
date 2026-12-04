use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use simple_seismic_viewer::cloud::CloudAuthConfig;
use simple_seismic_viewer::derived::DiffMetric;
use simple_seismic_viewer::dsp::Colormap;
use simple_seismic_viewer::segy::{BinaryHeader, SeismicVolume, SliceAxis, TraceHeader};
use simple_seismic_viewer::GViewerApp;
use zarrs::array::{data_type, ArrayBuilder, ArraySubset};
use zarrs::filesystem::FilesystemStore;

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "{prefix}_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { path: dir }
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn make_harness(cfg_dir: PathBuf, restore_last_folder: bool) -> Harness<'static, Option<GViewerApp>> {
    Harness::builder()
        .with_size(egui::Vec2::new(1440.0, 900.0))
        .build_state(
            move |ctx, slot: &mut Option<GViewerApp>| {
                let app = slot.get_or_insert_with(|| {
                    if restore_last_folder {
                        GViewerApp::new_for_test_with_restore(ctx, cfg_dir.clone())
                    } else {
                        GViewerApp::new_for_test(ctx, cfg_dir.clone())
                    }
                });
                app.update_ui(ctx);
            },
            None,
        )
}

fn app_ref<'a>(h: &'a Harness<'static, Option<GViewerApp>>) -> &'a GViewerApp {
    h.state().as_ref().expect("GViewerApp must be initialized")
}

fn app_mut<'a>(h: &'a mut Harness<'static, Option<GViewerApp>>) -> &'a mut GViewerApp {
    h.state_mut().as_mut().expect("GViewerApp must be initialized")
}

fn type_into(h: &mut Harness<'static, Option<GViewerApp>>, label: &str, text: &str) {
    h.get_by_label(label).focus();
    h.step();
    h.get_by_label(label).type_text(text);
    h.run();
}

fn step_until_idle(h: &mut Harness<'static, Option<GViewerApp>>, timeout_secs: u64) {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    for _ in 0..8 {
        h.step();
    }
    while Instant::now() < deadline {
        if !app_ref(h).has_pending_jobs() {
            for _ in 0..4 {
                h.step();
            }
            if !app_ref(h).has_pending_jobs() {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(30));
        h.step();
    }
    panic!(
        "Timed out after {timeout_secs}s waiting for background jobs; status='{}'",
        app_ref(h).status_message()
    );
}

fn write_demo_zarr_cube(zarr_dir: &Path) {
    std::fs::create_dir_all(zarr_dir).unwrap();
    let store = Arc::new(FilesystemStore::new(zarr_dir).unwrap());
    let (nx, ny, nz) = (4usize, 4usize, 8usize);
    let builder = ArrayBuilder::new(
        vec![nx as u64, ny as u64, nz as u64],
        vec![4, 4, 8],
        data_type::float32(),
        0.0f32,
    );
    let arr = builder.build(store, "/").unwrap();
    arr.store_metadata().unwrap();
    let mut cube = Vec::with_capacity(nx * ny * nz);
    for ix in 0..nx {
        for iy in 0..ny {
            for iz in 0..nz {
                cube.push((ix as f32) * 1.1 - (iy as f32) * 0.4 + (iz as f32) * 0.2);
            }
        }
    }
    arr.store_array_subset(
        &ArraySubset::new_with_start_shape(vec![0, 0, 0], vec![nx as u64, ny as u64, nz as u64])
            .unwrap(),
        cube,
    )
    .unwrap();
}

fn write_5d_multi_offset_segy(path: &Path) {
    use std::io::Write;
    let mut f = std::fs::File::create(path).unwrap();
    f.write_all(&[0x40u8; 3200]).unwrap();
    let nx = 4usize;
    let ny = 4usize;
    let nz = 12usize;
    let offsets = [100i32, 200, 300];
    let mut bh = BinaryHeader {
        samples_per_trace: nz as i16,
        sample_interval_us: 2000,
        data_sample_format: 5,
        ..Default::default()
    };
    bh.sync_to_raw();
    f.write_all(&bh.raw).unwrap();
    let mut seq = 1i32;
    for ix in 0..nx {
        for iy in 0..ny {
            for &off in &offsets {
                let mut th = TraceHeader {
                    trace_seq_line: seq,
                    trace_seq_file: seq,
                    inline_no: 100 + ix as i32,
                    crossline_no: 200 + iy as i32,
                    offset: off,
                    cdp: (ix * ny + iy + 1) as i32,
                    sample_count: nz as i16,
                    sample_interval_us: 2000,
                    ..Default::default()
                };
                th.sync_to_raw();
                f.write_all(&th.raw).unwrap();
                for iz in 0..nz {
                    let amp = ((ix + 1) as f32) * 0.5 + ((off as f32) * 0.01) - (iz as f32) * 0.03;
                    f.write_all(&amp.to_be_bytes()).unwrap();
                }
                seq += 1;
            }
        }
    }
}

#[test]
fn gui_startup_layout_workspaces_and_sidebar() {
    let cfg = TempDirGuard::new("vp_gui_startup");
    let mut h = make_harness(cfg.path.clone(), false);
    h.run();

    assert!(h.query_by_label("Remote").is_some(), "expected Remote pill");
    assert!(h.query_by_label("Toggle Sidebar").is_some());
    assert!(h.query_by_label("Workspace 15").is_some());
    assert!(h.query_by_label("Project Objects").is_some());

    // Switch to Workspace 5 via rail button
    h.get_by_label("Workspace 5").click();
    h.run();
    assert_eq!(app_ref(&h).active_workspace_index(), 4);

    // Switch to Headers mode via rail button
    h.get_by_label("Headers").click();
    h.run();
    assert!(app_ref(&h).active_mode_is_headers());

    // Switch back to Workspace 1 and collapse sidebar
    h.get_by_label("Workspace 1").click();
    h.run();
    assert_eq!(app_ref(&h).active_workspace_index(), 0);
    assert!(!app_ref(&h).active_mode_is_headers());

    h.get_by_label("Toggle Sidebar").click();
    h.run();
    assert!(h.query_by_label("Project Objects").is_none());

    h.get_by_label("Toggle Sidebar").click();
    h.run();
    assert!(h.query_by_label("Project Objects").is_some());
}

#[test]
fn gui_local_folder_multiformat_discovery_and_headers() {
    let cfg = TempDirGuard::new("vp_gui_local_cfg");
    let data = TempDirGuard::new("vp_gui_local_data");
    let ext = TempDirGuard::new("vp_gui_local_ext");

    let demo = SeismicVolume::generate_demo_cube();
    demo.save_to_file(&data.path.join("cube_a.sgy")).unwrap();
    demo.save_to_file(&ext.path.join("ext_cube.sgy")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(ext.path.join("ext_cube.sgy"), data.path.join("linked_cube.sgy")).unwrap();
    write_demo_zarr_cube(&data.path.join("sample_cube.zarr"));

    let mut h = make_harness(cfg.path.clone(), false);
    app_mut(&mut h).open_local_folder(data.path.clone());
    step_until_idle(&mut h, 10);

    let names = app_ref(&h).volume_names();
    assert!(names.iter().any(|n| n == "cube_a.sgy"), "names={names:?}");
    assert!(names.iter().any(|n| n == "sample_cube.zarr"), "names={names:?}");
    #[cfg(unix)]
    assert!(names.iter().any(|n| n == "linked_cube.sgy"), "names={names:?}");

    // Ensure Project Objects cannot be deleted from project tree
    assert!(h.query_by_label("Delete Object").is_none());

    // Headers view for SEG-Y & Zarr
    h.get_by_label("Headers").click();
    h.run();
    assert!(app_ref(&h).active_mode_is_headers());
    assert!(h.query_by_label("SEG-Y").is_some() || h.query_by_label_contains("Binary").is_some() || h.query_by_label_contains("EBCDIC").is_some());
}

#[test]
fn gui_2d_viewer_controls_dsp_blending_and_1d_trace() {
    let cfg = TempDirGuard::new("vp_gui_2d_cfg");
    let data = TempDirGuard::new("vp_gui_2d_data");
    SeismicVolume::generate_demo_4d_fwi_iteration(0, 4)
        .save_to_file(&data.path.join("iter_00.sgy"))
        .unwrap();
    SeismicVolume::generate_demo_4d_fwi_iteration(1, 4)
        .save_to_file(&data.path.join("iter_01.sgy"))
        .unwrap();

    let mut h = make_harness(cfg.path.clone(), false);
    app_mut(&mut h).open_local_folder(data.path.clone());
    step_until_idle(&mut h, 10);
    app_mut(&mut h).add_volume_to_active_window(0);
    app_mut(&mut h).add_volume_to_active_window(1);
    h.run();

    // Exercise 2D axes, slice scrubbing, colormaps, and DSP toggles
    for ax in [SliceAxis::Inline, SliceAxis::Crossline, SliceAxis::TimeSlice] {
        app_mut(&mut h).set_slice_axis(ax);
        app_mut(&mut h).set_slice_index(2);
        h.run();
    }
    for cm in [Colormap::RedWhiteBlue, Colormap::Grayscale, Colormap::Turbo, Colormap::Viridis] {
        app_mut(&mut h).set_active_colormap(cm);
        h.run();
    }

    // Step slice using window '>' and '<' buttons
    if h.query_all_by_label(">").next().map(|b| b.click()).is_some() {
        h.run();
    }
    if h.query_all_by_label("<").next().map(|b| b.click()).is_some() {
        h.run();
    }

    // Check Layer Blend + Wiggle + AGC + Clip + Gain controls render when 2 volumes are in the window
    assert!(h.query_by_label("Layer Blend").is_some(), "expected Layer Blend section");
    assert!(h.query_all_by_label("Wiggle").next().is_some());
    assert!(h.query_all_by_label("AGC").next().is_some());
    assert!(h.query_all_by_label_contains("Clip").next().is_some());
    assert!(h.query_all_by_label_contains("Gain").next().is_some());

    // Toggle Wiggle & AGC checkboxes interactively via GUI
    h.query_all_by_label("Wiggle").next().unwrap().click();
    h.run();
    h.query_all_by_label("AGC").next().unwrap().click();
    h.run();
}

#[test]
fn gui_3d_cube_viewer_controls_and_stale_while_loading() {
    let cfg = TempDirGuard::new("vp_gui_3d_cfg");
    let data = TempDirGuard::new("vp_gui_3d_data");
    SeismicVolume::generate_demo_cube()
        .save_to_file(&data.path.join("cube3d.sgy"))
        .unwrap();

    let mut h = make_harness(cfg.path.clone(), false);
    app_mut(&mut h).open_local_folder(data.path.clone());
    step_until_idle(&mut h, 10);
    app_mut(&mut h).add_volume_to_active_window(0);
    h.run();

    // Toggle 2D -> 3D button in viewport header
    h.get_by_label("2D").click();
    h.run();
    assert!(
        h.query_all_by_label("3D").count() >= 2,
        "window should toggle to 3D mode (badge + toggle button)"
    );

    // Scrub slices rapidly in 3D mode and ensure no panics or blocked UI
    for idx in 1..6 {
        app_mut(&mut h).set_slice_index(idx);
        h.step();
    }
    step_until_idle(&mut h, 10);
}

#[test]
fn gui_multidim_segy_header_filters() {
    let cfg = TempDirGuard::new("vp_gui_5d_cfg");
    let data = TempDirGuard::new("vp_gui_5d_data");
    write_5d_multi_offset_segy(&data.path.join("prestack_5d.sgy"));

    let mut h = make_harness(cfg.path.clone(), false);
    app_mut(&mut h).open_local_folder(data.path.clone());
    step_until_idle(&mut h, 10);

    // Never advertise "(3D/5D/6D+)" anywhere in UI
    assert!(h.query_by_label_contains("3D/5D/6D+").is_none());

    app_mut(&mut h).open_nd_filter_for_volume(0);
    h.run();

    // Scan headers & add Offset filter rule via GUI controls
    h.get_by_label("Scan All Headers").click();
    step_until_idle(&mut h, 10);

    h.get_by_label("+ Add Filter").click();
    h.run();
    h.get_by_label("Apply Filter").click();
    step_until_idle(&mut h, 10);

    let (matched, total) = app_ref(&h).active_volume_matched_traces(0).unwrap();
    assert_eq!(total, 48);
    assert_eq!(matched, 16, "filtering a single offset out of 3 should yield 16 traces");

    // Click Reset inside the "Header Filters" window specifically (avoiding viewport 2D "Reset")
    h.get_by_label_contains("Header Filters —")
        .get_by_label("Reset")
        .click();
    step_until_idle(&mut h, 10);
    let (matched_after, _) = app_ref(&h).active_volume_matched_traces(0).unwrap();
    assert_eq!(matched_after, 48);
}

#[test]
fn gui_4d_animation_and_derived_diff_norm() {
    let cfg = TempDirGuard::new("vp_gui_4d_cfg");
    let data = TempDirGuard::new("vp_gui_4d_data");
    for it in 0..4 {
        SeismicVolume::generate_demo_4d_fwi_iteration(it, 4)
            .save_to_file(&data.path.join(format!("vp_iter_{it:02}.sgy")))
            .unwrap();
    }

    let mut h = make_harness(cfg.path.clone(), false);
    app_mut(&mut h).open_local_folder(data.path.clone());
    step_until_idle(&mut h, 10);
    app_mut(&mut h).add_volume_to_active_window(0);
    h.run();

    assert_eq!(app_ref(&h).volume_count(), 4);
    assert!(app_mut(&mut h).create_4d_series_from_all_volumes("FWI_Seq"));
    h.run();
    assert!(h.query_all_by_label_contains("FWI_Seq").next().is_some());

    // Create derived Difference cube
    assert!(app_mut(&mut h).create_derived_diff_between(0, 3, DiffMetric::Raw, "IterDiff"));
    h.run();
    assert_eq!(app_ref(&h).volume_count(), 5);
    assert!(h.query_all_by_label_contains("IterDiff").next().is_some());

    // Open Difference / Norm from Tools menu and create diff object via GUI button
    h.get_by_label("Tools").click();
    h.run();
    h.get_by_label("Difference / Norm...").click();
    h.run();
    assert!(h.query_by_label("Tools — Difference / Per-Trace Norm").is_some());
    h.get_by_label("Create Temporary Diff Object").click();
    h.run();
    assert_eq!(app_ref(&h).volume_count(), 6);

    // Open 4D Animation builder from Tools menu
    h.get_by_label("Tools").click();
    h.run();
    h.get_by_label("4D Animation...").click();
    h.run();
    assert!(h.query_by_label("New 4D Animation").is_some());
}

#[test]
fn gui_cache_window_and_workspace_config_persistence() {
    let cfg = TempDirGuard::new("vp_gui_cfg_persist");
    let data = TempDirGuard::new("vp_gui_data_persist");
    SeismicVolume::generate_demo_cube()
        .save_to_file(&data.path.join("persist_demo.sgy"))
        .unwrap();

    {
        let mut h = make_harness(cfg.path.clone(), false);
        app_mut(&mut h).open_local_folder(data.path.clone());
        step_until_idle(&mut h, 10);

        // Open Cache & Storage window by clicking telemetry button or Tools menu
        h.get_by_label("Tools").click();
        h.run();
        h.get_by_label("Cache & Storage...").click();
        h.run();
        assert!(app_ref(&h).is_cache_window_open());
        h.get_by_label("Clear All").click();
        h.run();

        // Configure Workspace 3 and save config to temp dir
        h.get_by_label("Workspace 3").click();
        h.run();
        app_mut(&mut h).set_active_colormap(Colormap::Turbo);
        app_mut(&mut h).save_config_now();
    }

    assert!(cfg.path.join("config_v2.txt").exists());
    let mut h2 = make_harness(cfg.path.clone(), true);
    step_until_idle(&mut h2, 10);
    assert_eq!(app_ref(&h2).volume_count(), 1);
    assert_eq!(app_ref(&h2).active_workspace_index(), 2);
}

#[test]
fn gui_vscode_remote_palette_profiles_and_ssh_parser() {
    let cfg = TempDirGuard::new("vp_gui_palette_cfg");
    let mut h = make_harness(cfg.path.clone(), false);
    h.run();

    // Open VS Code Remote Palette from bottom-left Remote pill
    h.get_by_label("Remote").click();
    h.run();
    assert!(app_ref(&h).is_remote_palette_open());

    // Add New SSH / SFTP Host via palette
    h.get_by_label("+ Add New SSH / SFTP Host...").click();
    h.run();

    type_into(
        &mut h,
        "SSH Command",
        "ssh hpcuser@cluster.internal:/lustre/data -p 2222 -J jumpbox -i ~/.ssh/id_test",
    );
    h.get_by_label("Parse").click();
    h.run();

    type_into(&mut h, "Profile Name", "TestHPC");
    h.get_by_label("Save Profile").click();
    h.run();
    assert_eq!(app_ref(&h).profile_count(), 1);

    // Go back & add an S3 profile with a secret; secret must NOT be in profiles.json
    h.get_by_label("< Back").click();
    h.run();
    h.get_by_label("+ Add New S3 / S3-Compatible...").click();
    h.run();

    type_into(&mut h, "Profile Name", "TestS3");
    type_into(&mut h, "Folder URI", "s3://my-bucket/proj/");
    type_into(&mut h, "Access Key ID", "AKIA_TEST");
    type_into(&mut h, "Secret Key", "super-secret-value-123");
    h.get_by_label("Save Profile").click();
    h.run();
    assert_eq!(app_ref(&h).profile_count(), 2);

    let prof_json = std::fs::read_to_string(cfg.path.join("profiles.json")).unwrap();
    assert!(prof_json.contains("TestHPC"));
    assert!(prof_json.contains("TestS3"));
    assert!(prof_json.contains("AKIA_TEST"));
    assert!(!prof_json.contains("super-secret-value-123"), "secret leaked into profiles.json: {prof_json}");

    // Return to Connect view, test Edit + Search Smart Paste + GCS/HTTP forms + Delete + Close
    h.get_by_label("< Back").click();
    h.run();
    h.query_all_by_label("Edit")
        .next()
        .expect("Edit profile button")
        .click();
    h.run();
    assert!(h.query_by_label("Configure SSH / SFTP Connection").is_some());

    h.get_by_label("< Back").click();
    h.run();
    type_into(&mut h, "Palette Search", "s3://quick-bucket/data/");
    assert!(h.query_by_label("Quick Connect: s3://quick-bucket/data/").is_some());
    h.get_by_label("Quick Connect: s3://quick-bucket/data/").click();
    h.run();
    assert!(h.query_by_label("Configure S3 / S3-Compatible Connection").is_some());

    h.get_by_label("< Back").click();
    h.run();
    h.get_by_label("+ Add New Google Cloud Storage (GCS)...").click();
    h.run();
    assert!(h.query_by_label("Configure Google Cloud Storage (GCS)").is_some());

    h.get_by_label("< Back").click();
    h.run();
    h.get_by_label("+ Add New HTTP(S) Storage...").click();
    h.run();
    assert!(h.query_by_label("Configure HTTP(S) Storage").is_some());

    h.get_by_label("< Back").click();
    h.run();
    h.query_all_by_label("Delete")
        .next()
        .expect("Delete profile button")
        .click();
    h.run();
    assert_eq!(app_ref(&h).profile_count(), 1);

    h.get_by_label("Close").click();
    h.run();
    assert!(!app_ref(&h).is_remote_palette_open());
}

#[test]
fn gui_help_shortcuts_and_file_menu_remote_entry() {
    let cfg = TempDirGuard::new("vp_gui_help_menu");
    let mut h = make_harness(cfg.path.clone(), false);
    h.run();

    h.get_by_label("Help").click();
    h.run();
    assert!(
        h.query_by_label("Shortcuts & Trackpad Gestures").is_none(),
        "Old shortcuts popup item must be removed from Help menu"
    );
    assert!(
        h.query_by_label("Documentation").is_some(),
        "Documentation item must exist in Help menu"
    );
    h.get_by_label("About Simple Seismic Viewer").click();
    h.run();
    assert!(h.query_by_label("About Simple Seismic Viewer").is_some());

    h.get_by_label("File").click();
    h.run();
    assert!(
        h.query_by_label_contains("Export PNG").is_none(),
        "Export PNG must be removed from File menu"
    );
    assert!(
        h.query_by_label_contains("Save Active SEG-Y").is_none(),
        "Save Active SEG-Y must be removed from File menu"
    );
    h.get_by_label("Connect to Remote... (Ctrl+Shift+O)").click();
    h.run();
    assert!(app_ref(&h).is_remote_palette_open());
}

#[test]
fn gui_remote_browse_current_folder_stays_open() {
    let cfg = TempDirGuard::new("vp_gui_browse_cur");
    let mut h = make_harness(cfg.path.clone(), false);
    h.run();

    app_mut(&mut h).set_watched_cloud_for_test(CloudAuthConfig {
        uri: "s3://demo-bucket/sub/".to_string(),
        endpoint: "http://127.0.0.1:1".to_string(),
        allow_http: true,
        skip_signature: true,
        ..Default::default()
    });
    h.run();

    h.get_by_label("S3: demo-bucket").click();
    h.run();
    assert!(app_ref(&h).is_remote_palette_open());
    assert!(h.query_by_label("Browse Current Folder").is_some());

    h.get_by_label("Browse Current Folder").click();
    h.run();
    assert!(
        app_ref(&h).is_remote_palette_open(),
        "Remote palette must stay open after clicking Browse Current Folder"
    );
    assert!(
        h.query_by_label("Select Remote Folder (S3)").is_some(),
        "Browse Current Folder must switch palette to BrowseFolder step"
    );
}

#[test]
#[ignore = "Requires local test-infra vp-test-hpc-bastion (2223) + vp-test-hpc-node (2224)"]
fn live_gui_vscode_palette_sftp_proxyjump_and_15gb_browse() {
    let cfg = TempDirGuard::new("vp_gui_live_sftp");
    let mut h = make_harness(cfg.path.clone(), false);
    h.run();

    // Pass canonical absolute path (contains space in "Craft Anything") to verify ProxyJump -F fix
    let abs_ssh_cfg = std::fs::canonicalize("test-infra/ssh/config")
        .unwrap()
        .to_string_lossy()
        .to_string();
    assert!(abs_ssh_cfg.contains(' '), "expected space in path for regression test: {abs_ssh_cfg}");
    app_mut(&mut h).set_ssh_config_path(&abs_ssh_cfg);
    h.get_by_label("Remote").click();
    h.run();

    // Click SSH Config host 'viscopuppy-hpc' (uses ProxyJump via viscopuppy-bastion)
    h.get_by_label("viscopuppy-hpc").click();
    step_until_idle(&mut h, 20);

    // Navigate via Configure -> /lustre/seismic -> Browse Folders...
    h.get_by_label("Configure Connection...").click();
    h.run();
    h.get_by_label("Clear").click();
    h.run();
    app_mut(&mut h).set_ssh_config_path(&abs_ssh_cfg);
    type_into(&mut h, "SSH Host", "viscopuppy-hpc");
    type_into(&mut h, "Remote Path", "/lustre/seismic");
    h.get_by_label("Browse Folders...").click();
    step_until_idle(&mut h, 20);

    assert!(h.query_all_by_label_contains("synth_15gb_sparse.sgy").next().is_some());

    // Enter s3 subdirectory in remote browser and verify f3.sgy & synth_50mb.sgy
    h.get_by_label("s3").click();
    step_until_idle(&mut h, 20);
    assert!(h.query_all_by_label_contains("synth_50mb.sgy").next().is_some());
    assert!(h.query_all_by_label_contains("f3.sgy").next().is_some());
    h.get_by_label("Up").click();
    step_until_idle(&mut h, 20);
    assert!(h.query_all_by_label_contains("synth_15gb_sparse.sgy").next().is_some());

    h.get_by_label("Connect / Open Folder").click();
    step_until_idle(&mut h, 30);

    assert!(app_ref(&h).is_remote_connected());
    assert!(app_ref(&h).remote_indicator_label().contains("SSH: viscopuppy-hpc"));
    let names = app_ref(&h).volume_names();
    assert!(names.iter().any(|n| n == "synth_15gb_sparse.sgy"), "names={names:?}");

    // Reopen palette and verify Browse Current Folder keeps palette open
    h.get_by_label_contains("SSH:").click();
    h.run();
    h.get_by_label("Browse Current Folder").click();
    step_until_idle(&mut h, 20);
    assert!(app_ref(&h).is_remote_palette_open());
    h.get_by_label("< Back").click();
    h.run();

    // Close remote connection cleanly
    h.get_by_label("Close Remote Connection").click();
    h.run();
    assert!(!app_ref(&h).is_remote_connected());
}

#[test]
#[ignore = "Requires local test-infra SeaweedFS (9000) & fake-gcs-server (4443)"]
fn live_gui_vscode_palette_s3_and_gcs_browse_and_open() {
    let cfg = TempDirGuard::new("vp_gui_live_cloud");
    let mut h = make_harness(cfg.path.clone(), false);
    h.run();

    // 1. SeaweedFS S3 via VS Code Remote Palette
    h.get_by_label("Remote").click();
    h.run();
    h.get_by_label("+ Add New S3 / S3-Compatible...").click();
    h.run();
    type_into(&mut h, "Folder URI", "s3://seismic-test/");
    type_into(&mut h, "Endpoint URL", "http://127.0.0.1:9000");
    type_into(&mut h, "Region", "us-east-1");
    type_into(&mut h, "Access Key ID", "minioadmin");
    type_into(&mut h, "Secret Key", "minioadmin");
    h.get_by_label("Allow HTTP").click();
    h.run();
    h.get_by_label("Browse Folders...").click();
    step_until_idle(&mut h, 20);
    h.get_by_label("Connect / Open Folder").click();
    step_until_idle(&mut h, 20);

    assert!(app_ref(&h).is_remote_connected());
    assert!(app_ref(&h).remote_indicator_label().contains("S3: seismic-test"));
    assert!(app_ref(&h).volume_count() >= 1);

    // 2. fake-GCS via VS Code Remote Palette
    h.get_by_label_contains("S3:").click();
    h.run();
    h.get_by_label("+ Add New Google Cloud Storage (GCS)...").click();
    h.run();
    type_into(&mut h, "Folder URI", "gs://seismic-gcs-test/");
    type_into(&mut h, "Endpoint URL", "http://127.0.0.1:4443");
    h.get_by_label("Anonymous (skip signing)").click();
    h.run();
    h.get_by_label("Allow HTTP").click();
    h.run();
    h.get_by_label("Browse Folders...").click();
    step_until_idle(&mut h, 20);
    h.get_by_label("Connect / Open Folder").click();
    step_until_idle(&mut h, 20);

    assert!(app_ref(&h).is_remote_connected());
    assert!(app_ref(&h).remote_indicator_label().contains("GCS: seismic-gcs-test"));
    assert!(app_ref(&h).volume_count() >= 1);
}
