use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Resource, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub sensitivity: f32,
    pub volume: f32,
    pub fov: f32,
    pub quality: Quality,
    /// false hanggang mapili ang graphics ayon sa GPU sa unang bukas.
    pub detected: bool,
    pub fullscreen: bool,
    pub master: String,
    pub username: String,
    pub address: String,
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Quality {
    Low,
    Medium,
    High,
    Ultra,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            name: "Player".into(), sensitivity: 1.0, volume: 0.7, fov: 80.0, quality: Quality::High, detected: false, fullscreen: false,
            master: "http://127.0.0.1:8080".into(), username: String::new(), address: "127.0.0.1:27100".into(),
        }
    }
}
fn path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| ".".into());
    base.join("kampilan").join("settings.json")
}
impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
}
/// I-save kapag may nagbago (mga isang segundo matapos ang huling galaw).
pub fn autosave(s: Res<Settings>, time: Res<Time>, mut wait: Local<f32>) {
    if s.is_changed() && !s.is_added() {
        *wait = 1.0;
    }
    if *wait > 0.0 {
        *wait -= time.delta_secs();
        if *wait <= 0.0 {
            let p = path();
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).ok();
            }
            std::fs::write(p, serde_json::to_string_pretty(&*s).unwrap_or_default()).ok();
        }
    }
}
