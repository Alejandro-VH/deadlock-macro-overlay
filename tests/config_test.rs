use deadlock_overlay::config::OverlayConfig;
use std::fs;

#[test]
fn test_default_config_for_resolution() {
    let cfg = OverlayConfig::default_for_resolution(1920, 1080);
    assert_eq!(cfg.win_x, 1920 - 300);
    assert_eq!(cfg.win_y, 100);
    assert_eq!(cfg.roi_x, 900); // 1920/2 - 60
    assert_eq!(cfg.roi_y, 8);
    assert_eq!(cfg.roi_w, 120);
    assert_eq!(cfg.roi_h, 42);
}

#[test]
fn test_save_and_load_round_trip() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config.cfg");
    let mut original = OverlayConfig::default_for_resolution(2560, 1440);
    original.win_x = 2100;
    original.win_y = 150;
    original.roi_x = 1220;
    original.roi_y = 12;

    original.save_to_file(&test_path).expect("Failed to save config");

    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert_eq!(loaded.win_x, 2100);
    assert_eq!(loaded.win_y, 150);
    assert_eq!(loaded.roi_x, 1220);
    assert_eq!(loaded.roi_y, 12);
    assert_eq!(loaded.roi_w, 120);
    assert_eq!(loaded.roi_h, 42);

    let _ = fs::remove_file(test_path);
}

#[test]
fn test_save_and_load_hero_persistence() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_hero.cfg");
    let mut original = OverlayConfig::default_for_resolution(1920, 1080);
    original.last_hero = "Vindicta".to_string();

    original.save_to_file(&test_path).expect("Failed to save config");

    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert_eq!(loaded.last_hero, "Vindicta");

    let _ = fs::remove_file(test_path);
}

#[test]
fn test_save_and_load_mute_persistence() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_mute.cfg");
    let mut original = OverlayConfig::default_for_resolution(1920, 1080);
    original.is_muted = true;

    original.save_to_file(&test_path).expect("Failed to save config");

    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert!(loaded.is_muted);

    let _ = fs::remove_file(test_path);
}

#[test]
fn test_load_fallback_on_missing_file() {
    let non_existent = "non_existent_config.cfg";
    let loaded = OverlayConfig::load_from_file(non_existent, 1920, 1080);
    let expected = OverlayConfig::default_for_resolution(1920, 1080);
    assert_eq!(loaded.win_x, expected.win_x);
    assert_eq!(loaded.roi_x, expected.roi_x);
}


#[test]
fn test_config_keybind_defaults_and_persistence() {
    use deadlock_overlay::config::{display_name_to_key, key_to_display_name};

    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_keys.cfg");

    // 1. Check default keys: F8 (0x77), F9 (0x78), F10 (0x79)
    let def = OverlayConfig::default_for_resolution(1920, 1080);
    assert_eq!(def.key_box_timer, 0x77);
    assert_eq!(def.key_midboss, 0x78);
    assert_eq!(def.key_interactive, 0x79);
    assert_eq!(key_to_display_name(def.key_box_timer), "F8");
    assert_eq!(key_to_display_name(def.key_midboss), "F9");

    // 2. Set custom keys: Mouse4 (0x05) and V key (0x56)
    let mut custom = def.clone();
    custom.key_box_timer = 0x05; // Mouse4
    custom.key_midboss = 0x56;   // V key
    custom.save_to_file(&test_path).expect("Failed to save config with custom keys");

    // 3. Load and verify
    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert_eq!(loaded.key_box_timer, 0x05);
    assert_eq!(loaded.key_midboss, 0x56);
    assert_eq!(key_to_display_name(loaded.key_box_timer), "Mouse4");
    assert_eq!(key_to_display_name(loaded.key_midboss), "V");

    // 4. Test resolver conversions
    assert_eq!(display_name_to_key("Mouse4"), Some(0x05));
    assert_eq!(display_name_to_key("Mouse5"), Some(0x06));
    assert_eq!(display_name_to_key("F8"), Some(0x77));
    assert_eq!(display_name_to_key("V"), Some(0x56));

    let _ = fs::remove_file(test_path);
}

#[test]
fn test_config_extended_settings_defaults_and_persistence() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_extended.cfg");

    // 1. Defaults
    let def = OverlayConfig::default_for_resolution(1920, 1080);
    assert!(def.alert_30s_sound);
    assert!((def.hud_scale - 1.0).abs() < 0.001);
    assert!((def.bg_opacity - 0.92).abs() < 0.001);

    // 2. Custom values
    let mut custom = def;
    custom.alert_30s_sound = false;
    custom.hud_scale = 1.15;
    custom.bg_opacity = 0.75;
    custom.save_to_file(&test_path).expect("Failed to save extended config");

    // 3. Load & verify round trip
    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert!(!loaded.alert_30s_sound);
    assert!((loaded.hud_scale - 1.15).abs() < 0.001);
    assert!((loaded.bg_opacity - 0.75).abs() < 0.001);

    let _ = fs::remove_file(test_path);
}


#[test]
fn test_resolve_config_path_uses_appdata_when_present() {
    use std::ffi::OsStr;
    let fake_appdata = OsStr::new(r"C:\Users\TestUser\AppData\Roaming");
    let path = OverlayConfig::resolve_config_path_from_env(Some(fake_appdata));
    assert_eq!(
        path,
        std::path::PathBuf::from(r"C:\Users\TestUser\AppData\Roaming\DeadlockMacroOverlay\deadlock_overlay.cfg")
    );
}

#[test]
fn test_resolve_config_path_falls_back_when_appdata_missing() {
    let path = OverlayConfig::resolve_config_path_from_env(None);
    assert_eq!(path, std::path::PathBuf::from("deadlock_overlay.cfg"));
}

#[test]
fn test_load_or_create_generates_file_in_nested_directory_on_first_run() {
    let temp_dir = std::env::temp_dir().join("dtmo_test_first_run");
    let _ = std::fs::remove_dir_all(&temp_dir);
    let cfg_path = temp_dir.join("DeadlockMacroOverlay").join("deadlock_overlay.cfg");

    assert!(!cfg_path.exists());
    let cfg = OverlayConfig::load_or_create(&cfg_path, 2560, 1440);
    assert!(cfg_path.exists(), "Config file must be auto-created on first launch");
    assert_eq!(cfg.win_x, 2560 - 300);
    assert_eq!(cfg.roi_x, (2560 / 2) - 60);

    let _ = std::fs::remove_dir_all(&temp_dir);
}


#[test]
fn test_load_or_create_clamps_offscreen_dpi_coordinates_to_visible_monitor() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_offscreen_dpi.cfg");

    // Simulate a config corrupted by 150% DPI scaling multiplication (e.g. 1620 * 1.5 = 2430 on 1920x1080)
    let mut offscreen = OverlayConfig::default_for_resolution(1920, 1080);
    offscreen.win_x = 2430;
    offscreen.win_y = -32000; // Windows minimized coordinate
    offscreen.save_to_file(&test_path).expect("Failed to save offscreen config");

    let loaded = OverlayConfig::load_or_create(&test_path, 1920, 1080);
    assert!(
        loaded.win_x >= 0 && loaded.win_x <= 1920 - 280,
        "win_x ({}) must be clamped inside visible 1920 width",
        loaded.win_x
    );
    assert!(
        loaded.win_y >= 0 && loaded.win_y <= 1080 - 120,
        "win_y ({}) must be clamped inside visible 1080 height",
        loaded.win_y
    );

    let _ = fs::remove_file(test_path);
}

#[test]
fn test_logical_position_compensates_for_dpi_scaling() {
    let cfg = OverlayConfig::default_for_resolution(1920, 1080); // win_x = 1620, win_y = 100
    let (lx, ly) = cfg.logical_position(1.25);
    assert!(((lx * 1.25) - 1620.0).abs() < 0.1);
    assert!(((ly * 1.25) - 100.0).abs() < 0.1);
}

#[test]
fn test_default_config_for_laptop_dpi_selects_compact_scale() {
    // 1920x1080 at 125% DPI -> logical width = 1536
    let cfg = OverlayConfig::default_for_resolution_and_dpi(1920, 1080, 1.25);
    assert!((cfg.hud_scale - 0.80).abs() < 0.001);
    assert!(!cfg.minimal_hud);
}

#[test]
fn test_default_config_for_desktop_selects_standard_scale() {
    // 1920x1080 at 100% DPI -> logical width = 1920
    let cfg = OverlayConfig::default_for_resolution_and_dpi(1920, 1080, 1.0);
    assert!((cfg.hud_scale - 1.00).abs() < 0.001);
}

#[test]
fn test_minimal_hud_round_trip_persistence() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_minimal_hud.cfg");

    let mut cfg = OverlayConfig::default_for_resolution(1920, 1080);
    cfg.minimal_hud = true;
    cfg.save_to_file(&test_path).expect("Failed to save config");

    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert!(loaded.minimal_hud);

    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_load_or_create_with_laptop_dpi_sets_compact_scale() {
    let temp_dir = std::env::temp_dir().join("dtmo_test_laptop_dpi");
    let _ = std::fs::remove_dir_all(&temp_dir);
    let cfg_path = temp_dir.join("deadlock_overlay.cfg");

    let cfg = OverlayConfig::load_or_create_with_dpi(&cfg_path, 1920, 1080, 1.25);
    assert!((cfg.hud_scale - 0.80).abs() < 0.001);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_config_passthrough_key_and_custom_log_path() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_robustness.cfg");

    let mut cfg = OverlayConfig::default_for_resolution(1920, 1080);
    assert_eq!(cfg.key_passthrough, 0x09); // Default Tab
    assert_eq!(cfg.custom_log_path, None);

    cfg.key_passthrough = 0x14; // CapsLock
    cfg.custom_log_path = Some(r"F:\Games\Steam\steamapps\common\Deadlock\game\citadel\console.log".to_string());
    cfg.save_to_file(&test_path).expect("Failed to save config with passthrough and log path");

    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert_eq!(loaded.key_passthrough, 0x14);
    assert_eq!(
        loaded.custom_log_path,
        Some(r"F:\Games\Steam\steamapps\common\Deadlock\game\citadel\console.log".to_string())
    );

    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_load_from_file_clamps_invalid_hud_scale_and_opacity() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_clamp.cfg");

    std::fs::write(&test_path, "hud_scale=NaN\nbg_opacity=-1.0\nroi_w=0\nroi_h=-5\n").unwrap();
    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert!((loaded.hud_scale - 1.0).abs() < f32::EPSILON);
    assert!((loaded.bg_opacity - 0.10).abs() < f32::EPSILON);
    assert_eq!(loaded.roi_w, 1);
    assert_eq!(loaded.roi_h, 1);

    std::fs::write(&test_path, "hud_scale=5.0\nbg_opacity=2.5\n").unwrap();
    let loaded_high = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert!((loaded_high.hud_scale - 2.00).abs() < f32::EPSILON);
    assert!((loaded_high.bg_opacity - 1.00).abs() < f32::EPSILON);

    std::fs::write(&test_path, "hud_scale=0.0\n").unwrap();
    let loaded_zero = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert!((loaded_zero.hud_scale - 0.50).abs() < f32::EPSILON);

    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_load_from_file_strips_quotes_from_log_path() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_quotes.cfg");

    std::fs::write(
        &test_path,
        "log_path=\"C:\\Steam\\Deadlock\\console.log\"\n",
    )
    .unwrap();
    let loaded = OverlayConfig::load_from_file(&test_path, 1920, 1080);
    assert_eq!(
        loaded.custom_log_path,
        Some(r"C:\Steam\Deadlock\console.log".to_string())
    );

    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_load_or_create_with_dpi_preserves_dpi_default_when_hud_scale_missing() {
    let mut test_path = std::env::temp_dir();
    test_path.push("test_deadlock_config_partial_dpi.cfg");

    std::fs::write(&test_path, "win_x=100\nwin_y=100\n").unwrap();
    // 1920 physical / 1.5 DPI = 1280 logical <= 1536 -> compact 0.80 scale
    let loaded = OverlayConfig::load_or_create_with_dpi(&test_path, 1920, 1080, 1.5);
    assert!((loaded.hud_scale - 0.80).abs() < f32::EPSILON);

    let _ = std::fs::remove_file(test_path);
}
