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
    pub look: u8,
    /// Klase sa maliliit na mapa (KLASE).
    pub klase: u8,
    pub squad: u8,
    /// Kusang pumulot ng bala at gamit.
    pub autoloot: bool,
    pub voice: Voice,
    pub voice_vol: f32,
    /// Laki ng render kumpara sa screen (0.5-1.0); pinakamabisang pampabilis.
    pub render: f32,
    /// 0 = walang hangganan
    pub fps: u32,
    /// Camera sa likod ng balikat (B).
    pub third: bool,
    pub fx: Effects,
}
/// Mga epektong puwedeng buksan at isara nang isa-isa.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct Effects {
    pub soft: bool,
    pub ao: bool,
    pub sss: bool,
    pub reflect: bool,
    pub gpu: bool,
    pub volume: bool,
    pub blur: bool,
    pub grade: bool,
    pub bloom: bool,
    pub shock: bool,
    /// Buhok na gumagalaw, may kintab ng hibla.
    pub hair: bool,
    /// Mga tipak at makapal na alikabok ng gumuguhong gusali.
    pub guho: bool,
}
impl Default for Effects {
    fn default() -> Self {
        Effects::of(Quality::High)
    }
}
impl Effects {
    /// Karaniwang ayos ng bawat antas. Sa Low ay sarado lahat para sa mahihinang PC, maliban sa buhok na halos walang bigat.
    pub fn of(q: Quality) -> Effects {
        let (medium, high, ultra) = (q >= Quality::Medium, q >= Quality::High, q >= Quality::Ultra);
        Effects { soft: high, ao: high, sss: medium, reflect: ultra, gpu: medium, volume: high, blur: high, grade: medium, bloom: medium, shock: medium, hair: true, guho: medium }
    }
    pub const NAMES: [&'static str; 12] = ["Soft shadows", "Ambient occlusion", "Subsurface (skin)", "Planar reflection", "GPU particles", "Volumetric light", "Motion blur", "Color grade", "Bloom", "Explosion shockwave", "Moving hair", "Debris and dust"];
    pub fn at(&mut self, i: usize) -> &mut bool {
        [&mut self.soft, &mut self.ao, &mut self.sss, &mut self.reflect, &mut self.gpu, &mut self.volume, &mut self.blur, &mut self.grade, &mut self.bloom, &mut self.shock, &mut self.hair, &mut self.guho].into_iter().nth(i).unwrap()
    }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    Off,
    /// Pindutin ang V para magsalita
    Push,
    Open,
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
            master: "http://127.0.0.1:8080".into(), username: String::new(), address: "127.0.0.1:27100".into(), look: 0, klase: 0, squad: 1, autoloot: true, voice: Voice::Push, voice_vol: 1.0, render: 1.0, fps: 0, third: false, fx: Effects::default(),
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
        let text = std::fs::read_to_string(path()).unwrap_or_default();
        let mut s: Settings = serde_json::from_str(&text).unwrap_or_default();
        // lumang settings: ayon sa napili nang antas
        if !text.contains("\"fx\"") {
            s.fx = Effects::of(s.quality);
        }
        // server.txt sa tabi ng laro: address ng server ng tropa, para hindi na kailangang i-type
        if s.address.trim().is_empty() || s.address == Settings::default().address {
            let f = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("server.txt"))).and_then(|p| std::fs::read_to_string(p).ok());
            if let Some(a) = f.as_deref().and_then(|t| t.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))) {
                s.address = a.to_string();
            }
        }
        s
    }
    pub fn write(&self) {
        let p = path();
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).ok();
        }
        std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default()).ok();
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
            s.write();
        }
    }
}
