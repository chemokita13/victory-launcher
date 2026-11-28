use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphicProfile {
    SeriesS,
    SeriesXBalanced,
    SeriesXQuality,
    RayTracingUltra,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsrPreset {
    Off,
    Quality,
    Balanced,
    Performance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherSettings {
    pub game_dir: String,
    pub profile: GraphicProfile,
    pub fsr: FsrPreset,
    pub enable_ray_tracing: bool,
    pub safe_mode: bool,
    pub enable_kbm_gta: bool,
    pub mouse_sensitivity: f32,
    pub mouse_invert_y: bool,
    pub window_limit: Option<String>,
    pub enable_render_patches: bool,
    pub ambient_settle: bool,
    pub fidelityfx_dir: Option<String>,
    pub custom_env: HashMap<String, String>,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            game_dir: String::new(),
            profile: GraphicProfile::SeriesS, // Default to Series S for best compatibility on mid-tier hardware
            fsr: FsrPreset::Off,
            enable_ray_tracing: false,
            safe_mode: false,
            enable_kbm_gta: true,
            mouse_sensitivity: 1.0,
            mouse_invert_y: false,
            window_limit: Some("1920x1080".into()),
            enable_render_patches: true,
            ambient_settle: true,
            fidelityfx_dir: None,
            custom_env: HashMap::new(),
        }
    }
}

#[allow(dead_code)]
impl LauncherSettings {
    /// Loads settings from disk or returns default if not found
    pub fn load_from_file(path: &Path) -> Self {
        if let Ok(content) = std::fs::read_to_string(path) {
            if let Ok(settings) = serde_json_from_str_basic(&content) {
                return settings;
            }
        }
        Self::default()
    }

    /// Saves settings to disk
    pub fn save_to_file(&self, path: &Path) -> Result<(), std::io::Error> {
        let json = self.to_json_string();
        std::fs::write(path, json)
    }

    /// Generates victory.toml content
    pub fn generate_victory_toml(&self) -> String {
        let mut out = String::new();
        out.push_str("# Generado automaticamente por VIctory Launcher\n");
        out.push_str("[paths]\n");
        out.push_str(&format!("game_dir = '{}'\n", self.game_dir.replace('\\', "/")));
        if let Some(ref fx) = self.fidelityfx_dir {
            if !fx.is_empty() {
                out.push_str(&format!("fidelityfx_dir = '{}'\n", fx.replace('\\', "/")));
            }
        }
        out
    }

    /// Generates full environment variables map for the game process
    pub fn generate_env_vars(&self) -> HashMap<String, String> {
        let mut env = HashMap::new();

        // Baseline settings from play.ps1
        env.insert("VICTORY_TEXTURE_NO_WAIT".into(), "1".into());
        env.insert("VICTORY_RELAY".into(), "2".into());
        env.insert("VICTORY_WIDE_BACK".into(), "1".into());
        env.insert("VICTORY_CARD_REHASH_RUNS".into(), "1".into());
        env.insert("VICTORY_JOIN_COPIES".into(), "1".into());
        env.insert("VICTORY_INDIRECT_WINDOW".into(), "1".into());
        env.insert("VICTORY_RELAY_COPY".into(), "1".into());
        env.insert("VICTORY_CARD_STEPS".into(), "2".into());
        env.insert("VICTORY_INDIRECT_BATCH".into(), "2".into());
        env.insert("VICTORY_MAP_THREADS".into(), "1".into());
        env.insert("VICTORY_TITLE_PRIORITIES".into(), "0".into());
        env.insert("VICTORY_CARD_AWAKE".into(), "1".into());
        env.insert("VICTORY_SHOW_AFTER".into(), "1".into());
        env.insert("VICTORY_AMBIENT".into(), "0.8".into());

        if self.safe_mode {
            env.insert("VICTORY_UNDER_WIDE".into(), "0".into());
            env.insert("VICTORY_LAND_ECHO".into(), "0".into());
        } else {
            env.insert("VICTORY_THIN".into(), "1".into());
            env.insert("VICTORY_JOIN_PARTS".into(), "8".into());
            env.insert("VICTORY_UPLOAD_AHEAD".into(), "1".into());
        }

        // Render patches (huge performance uplift)
        if self.enable_render_patches {
            env.insert("VICTORY_PORT_CONSTANTS".into(), "1".into());
            env.insert("VICTORY_PORT_DESCRIPTORS".into(), "1".into());
            env.insert("VICTORY_PORT_CBV".into(), "1".into());
            env.insert("VICTORY_PORT_GUARD".into(), "1".into());
            env.insert("VICTORY_PORT_JOURNAL".into(), "1".into());
        }

        // Ray tracing
        if self.enable_ray_tracing || self.profile == GraphicProfile::RayTracingUltra {
            env.insert("VICTORY_BVH_BUILDER".into(), "1".into());
        }

        // FSR 4K
        match self.fsr {
            FsrPreset::Quality => { env.insert("VICTORY_FSR_4K".into(), "quality".into()); }
            FsrPreset::Balanced => { env.insert("VICTORY_FSR_4K".into(), "balanced".into()); }
            FsrPreset::Performance => { env.insert("VICTORY_FSR_4K".into(), "performance".into()); }
            FsrPreset::Off => {}
        }

        // Window size limit
        if let Some(ref win) = self.window_limit {
            if !win.is_empty() {
                env.insert("VICTORY_WINDOW_MAX".into(), win.clone());
            }
        }

        // Controls
        if self.enable_kbm_gta {
            env.insert("VICTORY_KBM_GTA".into(), "1".into());
            env.insert("VICTORY_MOUSE_SENS".into(), format!("{:.2}", self.mouse_sensitivity));
            if self.mouse_invert_y {
                env.insert("VICTORY_MOUSE_INVERT_Y".into(), "1".into());
            }
        }

        // Ambient lighting settle
        if self.ambient_settle {
            env.insert("VICTORY_AMBIENT_SETTLE".into(), "250,3".into());
        } else {
            env.insert("VICTORY_AMBIENT_SETTLE".into(), "0".into());
        }

        // User custom overrides
        for (k, v) in &self.custom_env {
            env.insert(k.clone(), v.clone());
        }

        env
    }

    /// Generates CLI arguments for victory.exe
    pub fn generate_cli_args(&self, exe_path: &str) -> Vec<String> {
        let mut args = vec!["run".into(), exe_path.into()];

        match self.profile {
            GraphicProfile::SeriesS => {
                args.push("--console".into());
                args.push("series-s".into());
            }
            _ => {
                args.push("--console".into());
                args.push("series-x".into());
            }
        }

        args.push("--execute".into());
        args
    }

    pub fn to_json_string(&self) -> String {
        format!(
            "{{\n  \"game_dir\": \"{}\",\n  \"profile\": \"{:?}\",\n  \"fsr\": \"{:?}\",\n  \"enable_ray_tracing\": {},\n  \"safe_mode\": {},\n  \"enable_kbm_gta\": {},\n  \"mouse_sensitivity\": {:.2},\n  \"mouse_invert_y\": {},\n  \"window_limit\": {},\n  \"enable_render_patches\": {},\n  \"ambient_settle\": {}\n}}",
            self.game_dir.replace('\\', "\\\\").replace('"', "\\\""),
            self.profile,
            self.fsr,
            self.enable_ray_tracing,
            self.safe_mode,
            self.enable_kbm_gta,
            self.mouse_sensitivity,
            self.mouse_invert_y,
            self.window_limit.as_ref().map(|s| format!("\"{}\"", s)).unwrap_or_else(|| "null".into()),
            self.enable_render_patches,
            self.ambient_settle
        )
    }
}

#[allow(dead_code)]
fn serde_json_from_str_basic(s: &str) -> Result<LauncherSettings, ()> {
    let mut settings = LauncherSettings::default();

    if let Some(pos) = s.find("\"game_dir\":") {
        let rest = &s[pos + 11..];
        if let Some(start) = rest.find('"') {
            let inner = &rest[start + 1..];
            if let Some(end) = inner.find('"') {
                settings.game_dir = inner[..end].replace("\\\\", "\\").to_string();
            }
        }
    }

    if s.contains("\"SeriesS\"") {
        settings.profile = GraphicProfile::SeriesS;
    } else if s.contains("\"SeriesXBalanced\"") {
        settings.profile = GraphicProfile::SeriesXBalanced;
    } else if s.contains("\"SeriesXQuality\"") {
        settings.profile = GraphicProfile::SeriesXQuality;
    } else if s.contains("\"RayTracingUltra\"") {
        settings.profile = GraphicProfile::RayTracingUltra;
    }

    if s.contains("\"enable_ray_tracing\": true") {
        settings.enable_ray_tracing = true;
    }
    if s.contains("\"safe_mode\": true") {
        settings.safe_mode = true;
    }
    if s.contains("\"enable_kbm_gta\": false") {
        settings.enable_kbm_gta = false;
    }

    Ok(settings)
}
