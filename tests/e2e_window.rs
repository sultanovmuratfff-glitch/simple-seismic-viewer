use std::path::PathBuf;
use std::process::Command;

use simple_seismic_viewer::automation::{AutomationRunner, AutomationStateView};
use simple_seismic_viewer::segy::SeismicVolume;

#[test]
fn automation_script_json_round_trip() {
    let json = r#"{
        "timeout_secs": 30,
        "steps": [
            { "type": "open_local_folder", "path": "/tmp/demo" },
            { "type": "wait_idle", "timeout_ms": 5000 },
            { "type": "assert_volume_count", "min": 1 },
            { "type": "switch_workspace", "index": 2 },
            { "type": "set_slice_axis", "axis": "crossline" },
            { "type": "set_colormap", "name": "turbo" },
            { "type": "open_remote_palette" },
            { "type": "close_remote_palette" }
        ]
    }"#;
    let mut runner = AutomationRunner::from_json_str(json).expect("valid automation json");
    let ok_state = AutomationStateView {
        has_pending_jobs: false,
        volume_names: vec!["demo.sgy".to_string()],
        remote_connected: false,
        waiting_screenshot: false,
    };

    // Execute through all steps and verify exit code 0
    for _ in 0..20 {
        if runner.is_finished() {
            break;
        }
        runner.tick(&ok_state);
    }
    assert_eq!(runner.exit_code, Some(0));

    // Verify failing assertion produces exit code 1
    let fail_json = r#"{ "steps": [ { "type": "assert_volume_exists", "name": "missing.sgy" } ] }"#;
    let mut fail_runner = AutomationRunner::from_json_str(fail_json).unwrap();
    fail_runner.tick(&ok_state);
    assert_eq!(fail_runner.exit_code, Some(1));
}

#[test]
#[ignore = "Launches real native GUI window via eframe::run_native (requires active windowing session)"]
fn e2e_real_window_script_local_and_screenshot() {
    let base = std::env::temp_dir().join(format!("vp_e2e_win_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let data_dir = base.join("data");
    let cfg_dir = base.join("cfg");
    std::fs::create_dir_all(&data_dir).unwrap();
    std::fs::create_dir_all(&cfg_dir).unwrap();

    SeismicVolume::generate_demo_cube()
        .save_to_file(&data_dir.join("e2e_demo.sgy"))
        .unwrap();

    let shot_path = base.join("e2e_shot.png");
    let script_path = base.join("script.json");
    let script = serde_json::json!({
        "timeout_secs": 45,
        "steps": [
            { "type": "open_local_folder", "path": data_dir.to_string_lossy() },
            { "type": "wait_idle", "timeout_ms": 15000 },
            { "type": "assert_volume_count", "min": 1, "max": 1 },
            { "type": "assert_volume_exists", "name": "e2e_demo.sgy" },
            { "type": "switch_workspace", "index": 1 },
            { "type": "set_slice_axis", "axis": "inline" },
            { "type": "set_slice_index", "index": 3 },
            { "type": "set_colormap", "name": "turbo" },
            { "type": "open_remote_palette" },
            { "type": "wait_frames", "count": 4 },
            { "type": "save_screenshot", "path": shot_path.to_string_lossy() },
            { "type": "close_remote_palette" }
        ]
    });
    std::fs::write(&script_path, serde_json::to_string_pretty(&script).unwrap()).unwrap();

    let bin: PathBuf = env!("CARGO_BIN_EXE_simple-seismic-viewer").into();
    let out = Command::new(bin)
        .arg("--config-dir")
        .arg(&cfg_dir)
        .arg("--test-script")
        .arg(&script_path)
        .output()
        .expect("spawn simple-seismic-viewer");

    assert!(
        out.status.success(),
        "real window runner failed: stdout={}, stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let meta = std::fs::metadata(&shot_path).expect("screenshot PNG must be saved");
    assert!(meta.len() > 1000, "screenshot file unexpectedly small: {}", meta.len());
    let img = image::open(&shot_path).expect("screenshot must decode cleanly as valid PNG");
    assert!(img.width() > 200 && img.height() > 200, "unexpected image dimensions {}x{}", img.width(), img.height());

    let _ = std::fs::remove_dir_all(&base);
}
