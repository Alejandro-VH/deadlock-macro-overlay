use deadlock_overlay::hero_tracker::{
    get_all_heroes, is_match_end_line, map_internal_hero_id, parse_game_mode_from_log_line,
    parse_hero_from_log_line, DetectedGameMode, HeroSelectionSource, HeroTracker,
};
use std::fs::File;
use std::io::Write;

#[test]
fn test_map_internal_hero_id_known() {
    assert_eq!(map_internal_hero_id("hero_hornet"), "Vindicta");
    assert_eq!(map_internal_hero_id("hero_inferno"), "Infernus");
    assert_eq!(map_internal_hero_id("hero_gigawatt"), "Seven");
    assert_eq!(map_internal_hero_id("hero_atlas"), "Abrams");
    assert_eq!(map_internal_hero_id("hero_werewolf"), "Shiv");
    assert_eq!(map_internal_hero_id("hero_ghost"), "Lady Geist");
    assert_eq!(map_internal_hero_id("hero_tengu"), "Ivy");
    assert_eq!(map_internal_hero_id("hero_archer"), "Grey Talon");
    assert_eq!(map_internal_hero_id("hero_mirage"), "Mirage");
    assert_eq!(map_internal_hero_id("hero_kali"), "Calico");
    assert_eq!(map_internal_hero_id("hero_astro"), "Holliday");
}

#[test]
fn test_map_internal_hero_id_unknown() {
    assert_eq!(
        map_internal_hero_id("hero_experimental_guy"),
        "Experimental Guy"
    );
    assert_eq!(map_internal_hero_id("unknown_stranger"), "Unknown Stranger");
}

#[test]
fn test_parse_hero_from_spawn_line() {
    let line = "10/31 23:44:09 Attempting to spawn hero hero_hornet (3). GameState is 7";
    assert_eq!(parse_hero_from_log_line(line), Some("hero_hornet".to_string()));
}

#[test]
fn test_parse_hero_ignores_server_loaded_lines() {
    // [Server] Loaded hero lines contain bots and other players; must be ignored
    let line = "10/31 23:44:10 [Server] Loaded hero 2838/hero_hornet";
    assert_eq!(parse_hero_from_log_line(line), None);
}

#[test]
fn test_parse_hero_from_irrelevant_line() {
    let line = "10/31 23:44:10 C_BasePlayerPawn::OnPostPredictionError() visual prediction distance 0.000";
    assert_eq!(parse_hero_from_log_line(line), None);
}

#[test]
fn test_is_match_end_line() {
    assert!(is_match_end_line("10/31 23:44:24 Destroying the match data watcher"));
    assert!(is_match_end_line("10/31 23:44:24 [HostStateManager] Disconnecting from server"));
    assert!(is_match_end_line("10/31 23:44:24 CPlayerVoiceListener::GameShutdown()"));
    assert!(!is_match_end_line("10/31 23:44:09 Attempting to spawn hero hero_hornet (3)"));
}

#[test]
fn test_get_all_heroes_contains_core_roster() {
    let heroes = get_all_heroes();
    assert!(heroes.iter().any(|(id, name)| *id == "hero_hornet" && *name == "Vindicta"));
    assert!(heroes.iter().any(|(id, name)| *id == "hero_inferno" && *name == "Infernus"));
    assert!(heroes.iter().any(|(id, name)| *id == "hero_gigawatt" && *name == "Seven"));
}

#[test]
fn test_tracker_polls_appended_lines() {
    let dir = std::env::temp_dir().join("deadlock_test_log_poll");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Log initialization").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    assert_eq!(tracker.get_hero().display_name, "None");

    // Append spawn line
    {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&log_file)
            .unwrap();
        writeln!(
            f,
            "10/31 23:44:09 Attempting to spawn hero hero_hornet (3). GameState is 7"
        )
        .unwrap();
    }

    let detected = tracker.poll_log();
    assert_eq!(detected, Some("Vindicta".to_string()));
    let hero = tracker.get_hero();
    assert_eq!(hero.display_name, "Vindicta");
    assert_eq!(hero.source, HeroSelectionSource::Auto);

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_tracker_manual_override_persists() {
    let dir = std::env::temp_dir().join("deadlock_test_log_override");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Initial line").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    tracker.set_manual_hero("Seven");

    let hero = tracker.get_hero();
    assert_eq!(hero.display_name, "Seven");
    assert_eq!(hero.source, HeroSelectionSource::Manual);

    // Appending a new hero line should NOT overwrite manual selection
    {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&log_file)
            .unwrap();
        writeln!(f, "Attempting to spawn hero hero_hornet (3).").unwrap();
    }

    let detected = tracker.poll_log();
    assert_eq!(detected, Some("Vindicta".to_string())); // detected parsed name
    let hero_after = tracker.get_hero();
    assert_eq!(hero_after.display_name, "Seven");
    assert_eq!(hero_after.source, HeroSelectionSource::Manual);

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_tracker_reset_to_auto() {
    let dir = std::env::temp_dir().join("deadlock_test_log_reset_auto");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Start").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    tracker.set_manual_hero("Abrams");
    assert_eq!(tracker.get_hero().source, HeroSelectionSource::Manual);

    // Reset back to auto
    tracker.reset_to_auto();
    assert_eq!(tracker.get_hero().source, HeroSelectionSource::Auto);

    // Now write a new hero line
    {
        let mut f = std::fs::OpenOptions::new().append(true).open(&log_file).unwrap();
        writeln!(f, "Attempting to spawn hero hero_hornet (3).").unwrap();
    }

    let detected = tracker.poll_log();
    assert_eq!(detected, Some("Vindicta".to_string()));
    assert_eq!(tracker.get_hero().display_name, "Vindicta");
    assert_eq!(tracker.get_hero().source, HeroSelectionSource::Auto);

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_tracker_reads_tail_on_startup_for_existing_log() {
    let dir = std::env::temp_dir().join("deadlock_test_log_startup_tail");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    // Game already running and wrote spawn event before overlay was opened
    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Game started earlier").unwrap();
        writeln!(f, "Attempting to spawn hero hero_gigawatt (3).").unwrap();
    }

    // Overlay starts now
    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    let detected = tracker.poll_log();
    assert_eq!(detected, Some("Seven".to_string()));
    assert_eq!(tracker.get_hero().display_name, "Seven");

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_tracker_handles_partial_line_without_advancing_offset() {
    let dir = std::env::temp_dir().join("deadlock_test_log_partial");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Line 1").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    tracker.poll_log();

    // Incomplete write: no newline at end
    {
        let mut f = std::fs::OpenOptions::new().append(true).open(&log_file).unwrap();
        write!(f, "Attempting to spawn hero hero_").unwrap();
        f.flush().unwrap();
    }

    // Should not consume incomplete line
    let detected = tracker.poll_log();
    assert_eq!(detected, None);

    // Finish writing the line
    {
        let mut f = std::fs::OpenOptions::new().append(true).open(&log_file).unwrap();
        writeln!(f, "hornet (3).").unwrap();
    }

    // Next poll should cleanly read full line
    let detected = tracker.poll_log();
    assert_eq!(detected, Some("Vindicta".to_string()));
    assert_eq!(tracker.get_hero().display_name, "Vindicta");

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_tracker_handles_file_truncation() {
    let dir = std::env::temp_dir().join("deadlock_test_log_trunc");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        for _ in 0..10 {
            writeln!(f, "Initial long line of log text before truncation").unwrap();
        }
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    tracker.poll_log();

    // Now recreate file shorter (truncation on restart)
    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Attempting to spawn hero hero_inferno").unwrap();
    }

    let detected = tracker.poll_log();
    assert_eq!(detected, Some("Infernus".to_string()));

    let _ = std::fs::remove_file(log_file);
}


#[test]
fn test_poll_log_events_disconnect_then_spawn_preserves_new_hero() {
    let dir = std::env::temp_dir().join("deadlock_test_log_order");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Disconnecting from server: user left match").unwrap();
        writeln!(f, "Attempting to spawn hero hero_tengu (4). GameState is 7").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    let (detected, match_ended, _mode) = tracker.poll_log_events();

    assert_eq!(detected, Some("Ivy".to_string()));
    assert_eq!(tracker.get_hero().display_name, "Ivy");
    assert!(!match_ended, "Hero spawn after disconnect must cancel match_ended flag");

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_parse_map_load_dl_midtown() {
    let line = "Loading map \"dl_midtown\"";
    assert_eq!(parse_game_mode_from_log_line(line), Some(DetectedGameMode::Standard6v6));
}

#[test]
fn test_parse_map_load_dl_hideout() {
    let line = "Loading map \"dl_hideout\"";
    assert_eq!(parse_game_mode_from_log_line(line), Some(DetectedGameMode::Hideout));
}

#[test]
fn test_parse_street_brawl_event() {
    let line = "street_brawl_state_changed overrides identical base gameevent";
    assert_eq!(parse_game_mode_from_log_line(line), Some(DetectedGameMode::StreetBrawl));
}

#[test]
fn test_poll_log_events_reports_detected_game_mode() {
    let dir = std::env::temp_dir().join("deadlock_test_log_mode");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Loading map \"dl_midtown\"").unwrap();
        writeln!(f, "Attempting to spawn hero hero_atlas (1). GameState is 7").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));
    let (detected, match_ended, mode) = tracker.poll_log_events();

    assert_eq!(detected, Some("Abrams".to_string()));
    assert!(!match_ended);
    assert_eq!(mode, Some(DetectedGameMode::Standard6v6));

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_tracker_survives_non_utf8_bytes() {
    let dir = std::env::temp_dir().join("deadlock_test_non_utf8");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Initial log line").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));

    {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&log_file)
            .unwrap();
        f.write_all(b"Player chat with invalid utf8: \xFF\xFE\xFD\n").unwrap();
        writeln!(
            f,
            "Attempting to spawn hero hero_atlas (1). GameState is 7"
        )
        .unwrap();
    }

    let (detected, match_ended, _) = tracker.poll_log_events();
    assert_eq!(detected, Some("Abrams".to_string()));
    assert!(!match_ended);

    let _ = std::fs::remove_file(log_file);
}

#[test]
fn test_poll_log_events_hideout_followed_by_spawn_keeps_match_ended() {
    let dir = std::env::temp_dir().join("deadlock_test_hideout_spawn_batch");
    let _ = std::fs::create_dir_all(&dir);
    let log_file = dir.join("console.log");

    {
        let mut f = File::create(&log_file).unwrap();
        writeln!(f, "Initial log line").unwrap();
    }

    let mut tracker = HeroTracker::new(Some(log_file.clone()));

    {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&log_file)
            .unwrap();
        writeln!(f, "Loading map \"dl_hideout\"").unwrap();
        writeln!(
            f,
            "Attempting to spawn hero hero_hornet (3). GameState is 7"
        )
        .unwrap();
    }

    let (_detected, match_ended, mode) = tracker.poll_log_events();
    assert!(match_ended);
    assert_eq!(mode, Some(DetectedGameMode::Hideout));

    let _ = std::fs::remove_file(log_file);
}
