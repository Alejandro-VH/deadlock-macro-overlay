use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeroSelectionSource {
    Auto,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroInfo {
    pub id: String,
    pub display_name: String,
    pub source: HeroSelectionSource,
}

impl Default for HeroInfo {
    fn default() -> Self {
        Self {
            id: String::new(),
            display_name: "None".to_string(),
            source: HeroSelectionSource::Auto,
        }
    }
}

pub static HERO_ROSTER: &[(&str, &str)] = &[
    ("hero_hornet", "Vindicta"),
    ("hero_inferno", "Infernus"),
    ("hero_gigawatt", "Seven"),
    ("hero_atlas", "Abrams"),
    ("hero_werewolf", "Shiv"),
    ("hero_chrono", "Paradox"),
    ("hero_yamato", "Yamato"),
    ("hero_haze", "Haze"),
    ("hero_kelvin_v2", "Kelvin"),
    ("hero_dynamo", "Dynamo"),
    ("hero_ghost", "Lady Geist"),
    ("hero_digger", "Mo & Krill"),
    ("hero_bebop", "Bebop"),
    ("hero_warden", "Warden"),
    ("hero_wraith", "Wraith"),
    ("hero_mcginnis", "McGinnis"),
    ("hero_viscous", "Viscous"),
    ("hero_mirage", "Mirage"),
    ("hero_pocket", "Pocket"),
    ("hero_lash", "Lash"),
    ("hero_tengu", "Ivy"),
    ("hero_archer", "Grey Talon"),
    ("hero_kali", "Calico"),
    ("hero_calico", "Calico"),
    ("hero_astro", "Holliday"),
    ("hero_slork", "Slork"),
    ("hero_wrecker", "Wrecker"),
];

pub fn get_all_heroes() -> &'static [(&'static str, &'static str)] {
    HERO_ROSTER
}

pub fn map_internal_hero_id(internal_id: &str) -> String {
    for (id, display) in HERO_ROSTER {
        if *id == internal_id {
            return display.to_string();
        }
    }

    // Fallback: strip "hero_" prefix and title case words
    let cleaned = internal_id.strip_prefix("hero_").unwrap_or(internal_id);
    cleaned
        .split('_')
        .map(|word| {
            let mut c = word.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// Strictly parses local client hero spawn lines (ignoring remote bots and enemies).
pub fn parse_hero_from_log_line(line: &str) -> Option<String> {
    if let Some(pos) = line.find("Attempting to spawn hero ") {
        let remainder = &line[pos + "Attempting to spawn hero ".len()..];
        let token = remainder.split_whitespace().next().unwrap_or("");
        let hero_id = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '_');
        if !hero_id.is_empty() {
            return Some(hero_id.to_string());
        }
    }

    None
}

/// Game mode detected from log stream markers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedGameMode {
    Standard6v6,
    Hideout,
    StreetBrawl,
}

/// Parses map load and game mode events from Citadel console logs.
pub fn parse_game_mode_from_log_line(line: &str) -> Option<DetectedGameMode> {
    if line.contains("Loading map \"dl_midtown\"") || line.contains("Loading map \"street_test\"") {
        Some(DetectedGameMode::Standard6v6)
    } else if line.contains("Loading map \"dl_hideout\"") {
        Some(DetectedGameMode::Hideout)
    } else if line.contains("street_brawl") || line.contains("streetbrawl") {
        Some(DetectedGameMode::StreetBrawl)
    } else {
        None
    }
}

/// Detects match disconnection or game quit events from Citadel logs.
pub fn is_match_end_line(line: &str) -> bool {
    line.contains("Destroying the match data watcher")
        || line.contains("Disconnecting from server")
        || line.contains("GameShutdown()")
        || line.contains("Loading map \"dl_hideout\"")
}

pub struct HeroTracker {
    current_hero: HeroInfo,
    log_path: Option<PathBuf>,
    last_offset: u64,
    last_created: Option<SystemTime>,
}

impl HeroTracker {
    pub fn new(custom_log_path: Option<PathBuf>) -> Self {
        let path = custom_log_path.or_else(Self::find_default_deadlock_log_path);
        let (initial_offset, initial_created) = if let Some(ref p) = path {
            if let Ok(m) = std::fs::metadata(p) {
                let len = m.len();
                let mut offset = len.saturating_sub(64 * 1024);
                if offset > 0 {
                    if let Ok(f) = File::open(p) {
                        let mut reader = BufReader::new(f);
                        if reader.seek(SeekFrom::Start(offset)).is_ok() {
                            let mut discard = Vec::new();
                            if let Ok(skipped) = reader.read_until(b'\n', &mut discard) {
                                offset = offset.saturating_add(skipped as u64);
                            }
                        }
                    }
                }
                (offset, m.created().ok())
            } else {
                (0, None)
            }
        } else {
            (0, None)
        };

        Self {
            current_hero: HeroInfo::default(),
            log_path: path,
            last_offset: initial_offset,
            last_created: initial_created,
        }
    }

    pub fn get_hero(&self) -> HeroInfo {
        self.current_hero.clone()
    }

    pub fn set_manual_hero(&mut self, hero_name: &str) {
        self.current_hero = HeroInfo {
            id: String::new(),
            display_name: hero_name.to_string(),
            source: HeroSelectionSource::Manual,
        };
    }

    pub fn reset_to_auto(&mut self) {
        self.current_hero.source = HeroSelectionSource::Auto;
    }

    pub fn reset_hero_state(&mut self) {
        if self.current_hero.source == HeroSelectionSource::Auto {
            self.current_hero = HeroInfo::default();
        }
    }

    /// Polls log for hero spawns, match lifecycle termination, and game mode updates.
    pub fn poll_log_events(&mut self) -> (Option<String>, bool, Option<DetectedGameMode>) {
        let Some(path) = self.log_path.as_ref() else {
            return (None, false, None);
        };
        let Ok(file) = File::open(path) else {
            return (None, false, None);
        };
        let Ok(metadata) = file.metadata() else {
            return (None, false, None);
        };
        let file_len = metadata.len();
        let created = metadata.created().ok();

        if self.last_created.is_none() && created.is_some() {
            self.last_created = created;
        } else if (self.last_created.is_some() && created != self.last_created)
            || file_len < self.last_offset
        {
            // File was truncated or recreated on game restart
            self.last_offset = 0;
            self.last_created = created;
        }

        let mut reader = BufReader::new(file);
        if reader.seek(SeekFrom::Start(self.last_offset)).is_err() {
            return (None, false, None);
        }

        let mut latest_detected = None;
        let mut match_ended = false;
        let mut detected_mode = None;
        let mut raw_buf = Vec::new();
        let mut current_pos = self.last_offset;

        while let Ok(bytes_read) = reader.read_until(b'\n', &mut raw_buf) {
            if bytes_read == 0 {
                break;
            }

            // Do not consume incomplete lines written mid-flight
            if !raw_buf.ends_with(b"\n") && !raw_buf.ends_with(b"\r") {
                break;
            }

            current_pos += bytes_read as u64;
            let line = String::from_utf8_lossy(&raw_buf);

            if let Some(mode) = parse_game_mode_from_log_line(&line) {
                detected_mode = Some(mode);
                if mode == DetectedGameMode::Hideout {
                    match_ended = true;
                    self.reset_hero_state();
                    latest_detected = None;
                }
            }

            if is_match_end_line(&line) {
                match_ended = true;
                self.reset_hero_state();
                latest_detected = None;
            }

            if let Some(hero_id) = parse_hero_from_log_line(&line) {
                let display = map_internal_hero_id(&hero_id);
                if self.current_hero.source != HeroSelectionSource::Manual {
                    self.current_hero = HeroInfo {
                        id: hero_id,
                        display_name: display.clone(),
                        source: HeroSelectionSource::Auto,
                    };
                }
                latest_detected = Some(display);
                if detected_mode != Some(DetectedGameMode::Hideout) {
                    match_ended = false;
                }
            }
            raw_buf.clear();
        }

        self.last_offset = current_pos;

        if match_ended {
            self.reset_hero_state();
        }

        (latest_detected, match_ended, detected_mode)
    }

    pub fn poll_log(&mut self) -> Option<String> {
        self.poll_log_events().0
    }

    pub fn find_default_deadlock_log_path() -> Option<PathBuf> {
        let candidate_paths = [
            r"C:\Program Files (x86)\Steam\steamapps\common\Deadlock\game\citadel\console.log",
            r"D:\SteamLibrary\steamapps\common\Deadlock\game\citadel\console.log",
            r"E:\SteamLibrary\steamapps\common\Deadlock\game\citadel\console.log",
            r"C:\SteamLibrary\steamapps\common\Deadlock\game\citadel\console.log",
        ];

        for path in candidate_paths {
            let p = PathBuf::from(path);
            if p.exists() {
                return Some(p);
            }
        }

        None
    }
}
