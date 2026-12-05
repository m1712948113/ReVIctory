//! Switches that can change while the title runs: each starts from its
//! `VICTORY_*` variable (read on first use, as before) and is then an
//! atomic the code reads where it acts, which the overlay's menu sets
//! ([`entries`]; each change logs "menu: NAME = VALUE"). The other switches
//! are read once at the start and the menu only shows them.

use std::sync::atomic::{AtomicU8, AtomicU64, Ordering::Relaxed};

/// An on/off switch.
pub(crate) struct LiveBool {
    pub(crate) name: &'static str,
    init: fn() -> bool,
    /// 0: not read yet; 1: off; 2: on.
    state: AtomicU8,
    /// 0: not read yet; 1: off; 2: on.
    start: AtomicU8,
}

impl LiveBool {
    pub(crate) const fn new(name: &'static str, init: fn() -> bool) -> LiveBool {
        LiveBool { name, init, state: AtomicU8::new(0), start: AtomicU8::new(0) }
    }

    fn begin(&self) -> u8 {
        let at_start = 1 + u8::from((self.init)());
        let _ = self.start.compare_exchange(0, at_start, Relaxed, Relaxed);
        let _ = self.state.compare_exchange(0, at_start, Relaxed, Relaxed);
        self.state.load(Relaxed)
    }

    #[inline]
    pub(crate) fn get(&self) -> bool {
        match self.state.load(Relaxed) {
            0 => self.begin() == 2,
            s => s == 2,
        }
    }

    /// What the run started with.
    pub(crate) fn start(&self) -> bool {
        self.get();
        self.start.load(Relaxed) == 2
    }

    /// Sets it without a line (a hotkey that says its own).
    pub(crate) fn store(&self, on: bool) {
        self.get();
        self.state.store(1 + u8::from(on), Relaxed);
    }

    /// Sets it from the menu.
    pub(crate) fn set(&self, on: bool) {
        if self.get() != on {
            self.store(on);
            tracing::info!("menu: {} = {}", self.name, u8::from(on));
        }
    }
}

/// A number.
pub(crate) struct LiveF32 {
    pub(crate) name: &'static str,
    init: fn() -> f32,
    /// The f32's bits; above `u32::MAX`: not read yet.
    bits: AtomicU64,
    start: AtomicU64,
}

const UNREAD: u64 = u64::MAX;

impl LiveF32 {
    pub(crate) const fn new(name: &'static str, init: fn() -> f32) -> LiveF32 {
        LiveF32 { name, init, bits: AtomicU64::new(UNREAD), start: AtomicU64::new(UNREAD) }
    }

    fn begin(&self) -> u64 {
        let at_start = u64::from((self.init)().to_bits());
        let _ = self.start.compare_exchange(UNREAD, at_start, Relaxed, Relaxed);
        let _ = self.bits.compare_exchange(UNREAD, at_start, Relaxed, Relaxed);
        self.bits.load(Relaxed)
    }

    #[inline]
    pub(crate) fn get(&self) -> f32 {
        let bits = match self.bits.load(Relaxed) {
            UNREAD => self.begin(),
            bits => bits,
        };
        f32::from_bits(bits as u32)
    }

    pub(crate) fn start(&self) -> f32 {
        self.get();
        f32::from_bits(self.start.load(Relaxed) as u32)
    }

    pub(crate) fn store(&self, v: f32) {
        self.get();
        self.bits.store(u64::from(v.to_bits()), Relaxed);
    }

    pub(crate) fn set(&self, v: f32) {
        if self.get() != v {
            self.store(v);
            tracing::info!("menu: {} = {}", self.name, v);
        }
    }
}

fn env_f32(name: &str) -> Option<f32> {
    std::env::var(name).ok()?.trim().parse::<f32>().ok().filter(|v| v.is_finite())
}

/// The stand-in's level for the indirect light (`crate::ambient`): the
/// estimate's share or the constant, whichever `VICTORY_AMBIENT` set.
pub(crate) static AMBIENT_LEVEL: LiveF32 = LiveF32::new("VICTORY_AMBIENT", ambient_at_start);

#[cfg(windows)]
fn ambient_at_start() -> f32 {
    crate::ambient::level_at_start()
}

#[cfg(not(windows))]
fn ambient_at_start() -> f32 {
    0.0
}

/// The stand-in reads the camera's near plane and vertical field of view from
/// each view's constants (`crate::ambient`, `VICTORY_AMBIENT_CAMERA`; on, `0`
/// or `off`: the fixed 0.1 m and 0.45 as before).
pub(crate) static AMBIENT_CAMERA: LiveBool = LiveBool::new("VICTORY_AMBIENT_CAMERA", || {
    std::env::var("VICTORY_AMBIENT_CAMERA").map_or(true, |v| !matches!(v.trim(), "0" | "off"))
});

/// The creases' shade is on.
pub(crate) static AMBIENT_SHADED: LiveBool = LiveBool::new("VICTORY_AMBIENT_SHADE on", || true);
/// The creases' shade: strength and radius in metres (`VICTORY_AMBIENT_SHADE`).
pub(crate) static AMBIENT_STRENGTH: LiveF32 = LiveF32::new("VICTORY_AMBIENT_SHADE strength", || shade_set()[0]);
pub(crate) static AMBIENT_RADIUS: LiveF32 = LiveF32::new("VICTORY_AMBIENT_SHADE radius", || shade_set()[1]);
/// The most the air scatters indoors, as a multiple of the light around
/// (`VICTORY_AMBIENT_AIR`, default 2.5 indoors; `0` or `off`: what the title has).
pub(crate) static AMBIENT_AIR: LiveF32 = LiveF32::new("VICTORY_AMBIENT_AIR", air_at_start);

#[cfg(windows)]
fn air_at_start() -> f32 {
    crate::ambient::air_at_start()
}

#[cfg(not(windows))]
fn air_at_start() -> f32 {
    0.0
}
/// The most the alpha light froxels hold indoors (glass, smoke, particles and
/// haze), as a multiple of the light around (`VICTORY_AMBIENT_ALPHA`, default 2;
/// `0` or `off`: what the title has).
pub(crate) static AMBIENT_ALPHA: LiveF32 = LiveF32::new("VICTORY_AMBIENT_ALPHA", alpha_at_start);

#[cfg(windows)]
fn alpha_at_start() -> f32 {
    crate::ambient::alpha_at_start()
}

#[cfg(not(windows))]
fn alpha_at_start() -> f32 {
    0.0
}
/// How fast the slow mean of the light around follows (time constant in ms;
/// 0: 0.04 of the way a frame) and the factor of a change taken at once
/// (`VICTORY_AMBIENT_SETTLE=<ms>,<jump>`).
pub(crate) static AMBIENT_SETTLE_MS: LiveF32 = LiveF32::new("VICTORY_AMBIENT_SETTLE ms", || settle_set()[0]);
pub(crate) static AMBIENT_JUMP: LiveF32 = LiveF32::new("VICTORY_AMBIENT_SETTLE jump", || settle_set()[1]);

/// The reflections' stand-in (`crate::ambient`, `VICTORY_REFLECT_STANDIN`):
/// the estimate's share (0: the title's reflections), the most a pixel
/// reflects as a multiple of it (`VICTORY_REFLECT_STANDIN_MOST`, 2) and the
/// least (`VICTORY_REFLECT_STANDIN_LEAST`, 0).
pub(crate) static REFLECT_LEVEL: LiveF32 = LiveF32::new("VICTORY_REFLECT_STANDIN", reflect_at_start);
/// The glass reflections' stand-in (`crate::ambient`, `VICTORY_REFLECT_GLASS`,
/// on by default at 1; `0` or `off`: off; shares limit/floor/sky-lit test with
/// opaque).
pub(crate) static REFLECT_GLASS: LiveF32 = LiveF32::new("VICTORY_REFLECT_GLASS", glass_reflect_at_start);
/// The water reflections' stand-in (`crate::ambient`, `VICTORY_REFLECT_WATER`,
/// on by default at 1; `0` or `off`: off; shares limit/floor/sky-lit test with
/// opaque).
pub(crate) static REFLECT_WATER: LiveF32 = LiveF32::new("VICTORY_REFLECT_WATER", water_reflect_at_start);
/// Post-`CS_RayMiss` reflection bound (`crate::ambient`, `VICTORY_REFLECT_RAYMISS`,
/// on by default at 1; `0` or `off`: off; bounds missed rays at half-res before
/// spatial/temporal denoising using the ray's own packed direction).
pub(crate) static REFLECT_RAYMISS: LiveF32 = LiveF32::new("VICTORY_REFLECT_RAYMISS", raymiss_reflect_at_start);
/// Secondary views' ambient stand-in (`crate::ambient`, `VICTORY_AMBIENT_SECONDARY`,
/// on by default at 1; `0` or `off`: off; pause menu, wardrobe, and mirrors via
/// `CS_ApplyProbeIrradiance`).
pub(crate) static AMBIENT_SECONDARY: LiveF32 = LiveF32::new("VICTORY_AMBIENT_SECONDARY", secondary_at_start);
/// Off-screen local light gathering (`crate::ambient`, `VICTORY_AMBIENT_LIGHTS`,
/// on by default at 1; `0` or `off`: off; injects nearby behind-camera lamps and
/// signs from the title's uploaded light list into the ambient estimate).
pub(crate) static AMBIENT_LIGHTS: LiveF32 = LiveF32::new("VICTORY_AMBIENT_LIGHTS", lights_at_start);
/// Depth-buffer ray march for laser sights (`crate::ambient`, `VICTORY_LASER_DEPTH`,
/// on by default; `0` or `off`: off).
pub(crate) static LASER_DEPTH: LiveBool = LiveBool::new("VICTORY_LASER_DEPTH", || {
    std::env::var("VICTORY_LASER_DEPTH").map_or(true, |v| !matches!(v.trim(), "0" | "off"))
});
/// Depth-buffer collision stand-in for GPU particles (`crate::ambient`,
/// `VICTORY_PARTICLE_DEPTH`, on by default; `0` or `off`: off).
pub(crate) static PARTICLE_DEPTH: LiveBool = LiveBool::new("VICTORY_PARTICLE_DEPTH", || {
    std::env::var("VICTORY_PARTICLE_DEPTH").map_or(true, |v| !matches!(v.trim(), "0" | "off"))
});
pub(crate) static REFLECT_MOST: LiveF32 = LiveF32::new("VICTORY_REFLECT_STANDIN_MOST", || {
    env_f32("VICTORY_REFLECT_STANDIN_MOST").filter(|v| *v >= 0.0).unwrap_or(2.0)
});
pub(crate) static REFLECT_LEAST: LiveF32 = LiveF32::new("VICTORY_REFLECT_STANDIN_LEAST", || {
    env_f32("VICTORY_REFLECT_STANDIN_LEAST").filter(|v| *v >= 0.0).unwrap_or(0.0)
});
/// The reflections' stand-in counts a view as out of doors (where the
/// title's reflections stay) only where the title's own diffuse light is
/// the sky's, a fair part of what its sky probe gives (`crate::ambient`,
/// `VICTORY_REFLECT_SKYLIT`; on, `0` or `off`: by sky in the view or the
/// title's light against the screen's alone, as before).
pub(crate) static REFLECT_SKYLIT: LiveBool = LiveBool::new("VICTORY_REFLECT_SKYLIT", || {
    std::env::var("VICTORY_REFLECT_SKYLIT").map_or(true, |v| !matches!(v.trim(), "0" | "off"))
});
/// Reflections and alpha froxels evaluate the outdoors/sky-lit gate per place
/// from the smoothed local title diffuse light (`crate::ambient`,
/// `VICTORY_AMBIENT_LOCAL_GATE`; on, `0` or `off`: whole-view median as before).
pub(crate) static AMBIENT_LOCAL_GATE: LiveBool = LiveBool::new("VICTORY_AMBIENT_LOCAL_GATE", || {
    std::env::var("VICTORY_AMBIENT_LOCAL_GATE").map_or(true, |v| !matches!(v.trim(), "0" | "off"))
});

#[cfg(windows)]
fn reflect_at_start() -> f32 {
    crate::ambient::reflect_at_start()
}

#[cfg(not(windows))]
fn reflect_at_start() -> f32 {
    0.0
}

#[cfg(windows)]
fn glass_reflect_at_start() -> f32 {
    crate::ambient::glass_reflect_at_start()
}

#[cfg(not(windows))]
fn glass_reflect_at_start() -> f32 {
    0.0
}

#[cfg(windows)]
fn water_reflect_at_start() -> f32 {
    crate::ambient::water_reflect_at_start()
}

#[cfg(not(windows))]
fn water_reflect_at_start() -> f32 {
    0.0
}

#[cfg(windows)]
fn raymiss_reflect_at_start() -> f32 {
    crate::ambient::raymiss_reflect_at_start()
}

#[cfg(not(windows))]
fn raymiss_reflect_at_start() -> f32 {
    0.0
}

#[cfg(windows)]
fn secondary_at_start() -> f32 {
    crate::ambient::secondary_at_start()
}

#[cfg(not(windows))]
fn secondary_at_start() -> f32 {
    0.0
}

#[cfg(windows)]
fn lights_at_start() -> f32 {
    crate::ambient::lights_at_start()
}

#[cfg(not(windows))]
fn lights_at_start() -> f32 {
    0.0
}

fn shade_set() -> [f32; 2] {
    // With real camera distances (near 0.05 m in play instead of the old fixed
    // 0.1 m), 0.3 m in real metres matches the reach 0.6 m had before.
    let default_radius = if AMBIENT_CAMERA.start() { 0.3 } else { 0.6 };
    let mut shade = [1.0, default_radius];
    let set = std::env::var("VICTORY_AMBIENT_SHADE").unwrap_or_default();
    for (to, v) in shade.iter_mut().zip(set.split(',')) {
        if let Ok(v) = v.trim().parse() {
            *to = v;
        }
    }
    shade
}

fn settle_set() -> [f32; 2] {
    let set = std::env::var("VICTORY_AMBIENT_SETTLE").unwrap_or_else(|_| "250,3".to_owned());
    let mut parts = set.split(',').map(|p| p.trim().parse::<f32>().ok());
    let ms = parts.next().flatten().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0);
    let jump = parts.next().flatten().filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(3.0);
    [ms, jump]
}

/// Our frame clock's interval in place of the title's (`crate::frame`,
/// `VICTORY_FRAME_INTERVAL_MS`): whether it is used, and the milliseconds.
pub(crate) static FRAME_INTERVAL_SET: LiveBool =
    LiveBool::new("VICTORY_FRAME_INTERVAL_MS set", || crate::frame::asked().is_some());
pub(crate) static FRAME_INTERVAL_MS: LiveF32 = LiveF32::new("VICTORY_FRAME_INTERVAL_MS", || {
    crate::frame::asked().map_or(33.333, |d| d.as_secs_f32() * 1000.0)
});
/// The waiting for host pipelines allowed per title frame
/// (`crate::pipeline` make, `VICTORY_PIPELINE_WAIT_MS`).
pub(crate) static PIPELINE_WAIT_MS: LiveF32 = LiveF32::new("VICTORY_PIPELINE_WAIT_MS", || {
    let millis = std::env::var("VICTORY_PIPELINE_WAIT_MS").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(500);
    tracing::info!(millis, "host pipeline wait budget per frame");
    millis as f32
});
/// A view of the title's CPU occlusion image that would be null while its
/// texture waits shows a far depth instead (`crate::descriptor::host`
/// `neutral_for`; `VICTORY_OCCLUSION_FAR`, on unless 0; from VIda: most of the
/// scene gone for a frame).
pub(crate) static OCCLUSION_FAR: LiveBool =
    LiveBool::new("VICTORY_OCCLUSION_FAR", || std::env::var_os("VICTORY_OCCLUSION_FAR").is_none_or(|v| v != "0"));
/// Tables with unordered access views are copied when the draw or dispatch
/// is recorded, not read from the title's slots when the card runs it
/// (`crate::draw` `State::tables`; `VICTORY_SNAPSHOT_UAV_TABLES`, on unless 0;
/// from VIda: trees vanishing for a frame).
pub(crate) static SNAPSHOT_UAV_TABLES: LiveBool =
    LiveBool::new("VICTORY_SNAPSHOT_UAV_TABLES", || std::env::var_os("VICTORY_SNAPSHOT_UAV_TABLES").is_none_or(|v| v != "0"));
/// A big list translated by several threads (`crate::list::thin`
/// `Recording::split`; `VICTORY_THIN_SPLIT=1`; off by default): with
/// [`crate::list::thin`]'s `SPLIT_MIN` or more pieces of a direct list queued
/// behind its translating thread, another thread takes the later ones into a
/// list of ours of its own, begun with what the title set where they begin
/// (followed from the words, `crate::draw::checkpoint`). Its host lists run
/// right after the first part's, in recording order.
pub(crate) static THIN_SPLIT: LiveBool =
    LiveBool::new("VICTORY_THIN_SPLIT", || std::env::var_os("VICTORY_THIN_SPLIT").is_some_and(|v| v == "1"));
/// What the title set, followed from a list's words, compared with the
/// translating thread's state where each piece begins: the evidence that
/// [`THIN_SPLIT`] begins its parts right (`VICTORY_THIN_SPLIT_CHECK=1`; off
/// by default; nothing is split by it).
pub(crate) static THIN_SPLIT_CHECK: LiveBool =
    LiveBool::new("VICTORY_THIN_SPLIT_CHECK", || std::env::var_os("VICTORY_THIN_SPLIT_CHECK").is_some_and(|v| v == "1"));
/// Texture refreshes (`crate::texture`): not waiting for the runtime's
/// remapping, and hot textures.
pub(crate) static TEXTURE_NO_WAIT: LiveBool =
    LiveBool::new("VICTORY_TEXTURE_NO_WAIT", || std::env::var_os("VICTORY_TEXTURE_NO_WAIT").is_some_and(|v| v == "1"));
pub(crate) static TEXTURE_HOT: LiveBool =
    LiveBool::new("VICTORY_TEXTURE_HOT", || std::env::var_os("VICTORY_TEXTURE_HOT").is_none_or(|v| v != "0"));
/// The overlay's size (`VICTORY_OVERLAY_SCALE` if set; else saved `overlay_scale`; default 1.0).
pub(crate) static OVERLAY_SCALE: LiveF32 = LiveF32::new("VICTORY_OVERLAY_SCALE", || {
    env_f32("VICTORY_OVERLAY_SCALE")
        .or_else(|| crate::overlay::saved("overlay_scale")?.parse::<f32>().ok().filter(|v| v.is_finite()))
        .filter(|v| (0.5..=3.0).contains(v))
        .unwrap_or(1.0)
});

pub(crate) fn overlay_scale_changed() {
    crate::overlay::save("overlay_scale", &format!("{:.2}", OVERLAY_SCALE.get()));
}

/// F3 HUD background/scrim opacity (`VICTORY_HUD_OPACITY` or saved `hud_opacity`, default 0.85).
pub(crate) static HUD_OPACITY: LiveF32 = LiveF32::new("VICTORY_HUD_OPACITY", || {
    env_f32("VICTORY_HUD_OPACITY")
        .or_else(|| crate::overlay::saved("hud_opacity")?.parse::<f32>().ok().filter(|v| v.is_finite()))
        .filter(|v| (0.35..=1.0).contains(v))
        .unwrap_or(0.85)
});

pub(crate) fn hud_opacity_changed() {
    crate::overlay::save("hud_opacity", &format!("{:.2}", HUD_OPACITY.get()));
}

/// F3 HUD: show live frame-time sparkline graph (default on).
pub(crate) static HUD_SHOW_GRAPH: LiveBool =
    LiveBool::new("VICTORY_HUD_GRAPH", || postfx_env_or_saved("VICTORY_HUD_GRAPH", "hud_graph"));

fn hud_graph_changed() {
    crate::overlay::save("hud_graph", if HUD_SHOW_GRAPH.get() { "1" } else { "0" });
}

/// F3 HUD: show CPU load and system RAM usage (default on).
pub(crate) static HUD_SHOW_CPU_RAM: LiveBool =
    LiveBool::new("VICTORY_HUD_CPU_RAM", || postfx_env_or_saved("VICTORY_HUD_CPU_RAM", "hud_cpu_ram"));

fn hud_cpu_ram_changed() {
    crate::overlay::save("hud_cpu_ram", if HUD_SHOW_CPU_RAM.get() { "1" } else { "0" });
}

/// F3 HUD: show translator developer metrics (Submit ms and Late lists; default off).
pub(crate) static HUD_SHOW_DEV: LiveBool = LiveBool::new("VICTORY_HUD_DEV", || match std::env::var_os("VICTORY_HUD_DEV") {
    Some(v) => v != "0",
    None => crate::overlay::saved("hud_dev").is_some_and(|v| v == "1"),
});

fn hud_dev_changed() {
    crate::overlay::save("hud_dev", if HUD_SHOW_DEV.get() { "1" } else { "0" });
}

/// The menu's opt-in Developer Mode tab (`VICTORY_DEV_MODE` if set; else saved
/// `dev_mode`; off by default). Keeps deep translator, pipeline, lighting
/// stand-in internals, and diagnostic tools out of the player menu unless needed.
pub(crate) static DEV_MODE: LiveBool = LiveBool::new("VICTORY_DEV_MODE", || match std::env::var_os("VICTORY_DEV_MODE") {
    Some(v) => v != "0",
    None => crate::overlay::saved("dev_mode").is_some_and(|v| v == "1"),
});

fn dev_mode_changed() {
    crate::overlay::save("dev_mode", if DEV_MODE.get() { "1" } else { "0" });
}

/// F3 HUD layout style (saved in `overlay.txt` as `hud_style`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum HudStyle {
    /// Default: frameless shadow-backed floating text with thin colored accent ticks.
    Frameless = 0,
    /// Single-row horizontal glass bar along the top or bottom edge.
    Ticker = 1,
    /// Compact frosted Vice Glass vertical card with mini utilization bars.
    Card = 2,
    /// Ultra-compact single-line floating FPS & VRAM pill.
    Pill = 3,
}

impl HudStyle {
    pub(crate) const ALL: [HudStyle; 4] = [HudStyle::Frameless, HudStyle::Ticker, HudStyle::Card, HudStyle::Pill];

    pub(crate) fn key(self) -> &'static str {
        match self {
            HudStyle::Frameless => "frameless",
            HudStyle::Ticker => "ticker",
            HudStyle::Card => "card",
            HudStyle::Pill => "pill",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            HudStyle::Frameless => "无边框",
            HudStyle::Ticker => "紧凑条",
            HudStyle::Card => "遥测卡片",
            HudStyle::Pill => "紧凑徽章",
        }
    }

    fn from_key(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "frameless" => Some(HudStyle::Frameless),
            "ticker" | "bar" => Some(HudStyle::Ticker),
            "card" => Some(HudStyle::Card),
            "pill" | "minimal" => Some(HudStyle::Pill),
            _ => None,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => HudStyle::Ticker,
            2 => HudStyle::Card,
            3 => HudStyle::Pill,
            _ => HudStyle::Frameless,
        }
    }
}

/// F3 HUD anchor corner (saved in `overlay.txt` as `hud_corner`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum HudCorner {
    TopLeft = 0,
    TopRight = 1,
    BottomLeft = 2,
    BottomRight = 3,
}

impl HudCorner {
    pub(crate) const ALL: [HudCorner; 4] =
        [HudCorner::TopLeft, HudCorner::TopRight, HudCorner::BottomLeft, HudCorner::BottomRight];

    pub(crate) fn key(self) -> &'static str {
        match self {
            HudCorner::TopLeft => "tl",
            HudCorner::TopRight => "tr",
            HudCorner::BottomLeft => "bl",
            HudCorner::BottomRight => "br",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            HudCorner::TopLeft => "左上",
            HudCorner::TopRight => "右上",
            HudCorner::BottomLeft => "左下",
            HudCorner::BottomRight => "右下",
        }
    }

    fn from_key(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "tl" | "top-left" | "topleft" => Some(HudCorner::TopLeft),
            "tr" | "top-right" | "topright" => Some(HudCorner::TopRight),
            "bl" | "bottom-left" | "bottomleft" => Some(HudCorner::BottomLeft),
            "br" | "bottom-right" | "bottomright" => Some(HudCorner::BottomRight),
            _ => None,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => HudCorner::TopRight,
            2 => HudCorner::BottomLeft,
            3 => HudCorner::BottomRight,
            _ => HudCorner::TopLeft,
        }
    }
}

const HUD_UNINIT: u8 = u8::MAX;
static HUD_STYLE_STATE: AtomicU8 = AtomicU8::new(HUD_UNINIT);
static HUD_CORNER_STATE: AtomicU8 = AtomicU8::new(HUD_UNINIT);

pub(crate) fn hud_style() -> HudStyle {
    let cur = HUD_STYLE_STATE.load(Relaxed);
    if cur != HUD_UNINIT {
        return HudStyle::from_u8(cur);
    }
    let init = std::env::var("VICTORY_HUD_STYLE")
        .ok()
        .and_then(|v| HudStyle::from_key(&v))
        .or_else(|| crate::overlay::saved("hud_style").and_then(|v| HudStyle::from_key(&v)))
        .unwrap_or(HudStyle::Frameless);
    let _ = HUD_STYLE_STATE.compare_exchange(HUD_UNINIT, init as u8, Relaxed, Relaxed);
    HudStyle::from_u8(HUD_STYLE_STATE.load(Relaxed))
}

pub(crate) fn set_hud_style(style: HudStyle) {
    if hud_style() != style {
        HUD_STYLE_STATE.store(style as u8, Relaxed);
        crate::overlay::save("hud_style", style.key());
        tracing::info!("menu: hud_style = {}", style.key());
    }
}

pub(crate) fn hud_corner() -> HudCorner {
    let cur = HUD_CORNER_STATE.load(Relaxed);
    if cur != HUD_UNINIT {
        return HudCorner::from_u8(cur);
    }
    let init = std::env::var("VICTORY_HUD_CORNER")
        .ok()
        .and_then(|v| HudCorner::from_key(&v))
        .or_else(|| crate::overlay::saved("hud_corner").and_then(|v| HudCorner::from_key(&v)))
        .unwrap_or(HudCorner::TopLeft);
    let _ = HUD_CORNER_STATE.compare_exchange(HUD_UNINIT, init as u8, Relaxed, Relaxed);
    HudCorner::from_u8(HUD_CORNER_STATE.load(Relaxed))
}

pub(crate) fn set_hud_corner(corner: HudCorner) {
    if hud_corner() != corner {
        HUD_CORNER_STATE.store(corner as u8, Relaxed);
        crate::overlay::save("hud_corner", corner.key());
        tracing::info!("menu: hud_corner = {}", corner.key());
    }
}

/// FSR frame generation (`crate::framegen`): `VICTORY_FSR_FRAMEGEN` if set;
/// else what the menu saved last; off by default. It switches live once the
/// swap chain is FFX's (made at the start when asked for and the DLL is
/// there); otherwise a change applies at the next start. Saved when changed
/// in the menu.
pub(crate) static FRAMEGEN: LiveBool = LiveBool::new("VICTORY_FSR_FRAMEGEN", crate::framegen::asked);

fn framegen_changed() {
    crate::overlay::save("fsr_framegen", if FRAMEGEN.get() { "1" } else { "0" });
}

/// The menu's Cheats tab (`VICTORY_CHEATS` if set; else what the menu saved
/// last; off by default). Saved when changed in the menu.
pub(crate) static CHEATS: LiveBool = LiveBool::new("VICTORY_CHEATS", || match std::env::var_os("VICTORY_CHEATS") {
    Some(v) => v != "0",
    None => crate::overlay::saved("cheats").is_some_and(|v| v == "1"),
});

fn cheats_changed() {
    crate::overlay::save("cheats", if CHEATS.get() { "1" } else { "0" });
}

/// Allow in-game movement/input while the F1 overlay menu is open
/// (`VICTORY_MENU_PASSTHROUGH` if set; else saved `menu_passthrough`; off by default).
pub(crate) static MENU_PASSTHROUGH: LiveBool =
    LiveBool::new("VICTORY_MENU_PASSTHROUGH", || match std::env::var_os("VICTORY_MENU_PASSTHROUGH") {
        Some(v) => v != "0" && v != "off",
        None => crate::overlay::saved("menu_passthrough").is_some_and(|v| v == "1"),
    });

pub(crate) fn menu_passthrough_changed() {
    crate::overlay::save("menu_passthrough", if MENU_PASSTHROUGH.get() { "1" } else { "0" });
}

/// F1 Menu layout mode (saved in `overlay.txt` as `menu_layout`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum MenuLayout {
    /// Full-height docked side drawer on the left edge (default).
    Left = 0,
    /// Full-height docked side drawer on the right edge.
    Right = 1,
    /// Freely movable and resizable floating window.
    Floating = 2,
}

impl MenuLayout {
    pub(crate) const ALL: [MenuLayout; 3] = [MenuLayout::Left, MenuLayout::Right, MenuLayout::Floating];

    pub(crate) fn key(self) -> &'static str {
        match self {
            MenuLayout::Left => "left",
            MenuLayout::Right => "right",
            MenuLayout::Floating => "floating",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            MenuLayout::Left => "左侧抽屉",
            MenuLayout::Right => "右侧抽屉",
            MenuLayout::Floating => "浮动窗口",
        }
    }

    pub(crate) fn short_label(self) -> &'static str {
        match self {
            MenuLayout::Left => "停靠：左",
            MenuLayout::Right => "停靠：右",
            MenuLayout::Floating => "浮动",
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            MenuLayout::Left => MenuLayout::Right,
            MenuLayout::Right => MenuLayout::Floating,
            MenuLayout::Floating => MenuLayout::Left,
        }
    }

    fn from_key(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "left" | "drawer-left" => Some(MenuLayout::Left),
            "right" | "drawer-right" => Some(MenuLayout::Right),
            "floating" | "float" | "window" => Some(MenuLayout::Floating),
            _ => None,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => MenuLayout::Right,
            2 => MenuLayout::Floating,
            _ => MenuLayout::Left,
        }
    }
}

static MENU_LAYOUT_STATE: AtomicU8 = AtomicU8::new(HUD_UNINIT);

pub(crate) fn menu_layout() -> MenuLayout {
    let cur = MENU_LAYOUT_STATE.load(Relaxed);
    if cur != HUD_UNINIT {
        return MenuLayout::from_u8(cur);
    }
    let init = std::env::var("VICTORY_MENU_LAYOUT")
        .ok()
        .and_then(|v| MenuLayout::from_key(&v))
        .or_else(|| crate::overlay::saved("menu_layout").and_then(|v| MenuLayout::from_key(&v)))
        .unwrap_or(MenuLayout::Left);
    let _ = MENU_LAYOUT_STATE.compare_exchange(HUD_UNINIT, init as u8, Relaxed, Relaxed);
    MenuLayout::from_u8(MENU_LAYOUT_STATE.load(Relaxed))
}

pub(crate) fn set_menu_layout(layout: MenuLayout) {
    if menu_layout() != layout {
        MENU_LAYOUT_STATE.store(layout as u8, Relaxed);
        crate::overlay::save("menu_layout", layout.key());
        tracing::info!("menu: menu_layout = {}", layout.key());
    }
}

/// F1 Menu background opacity (`VICTORY_MENU_OPACITY` or saved `menu_opacity`, default 0.96).
pub(crate) static MENU_OPACITY: LiveF32 = LiveF32::new("VICTORY_MENU_OPACITY", || {
    env_f32("VICTORY_MENU_OPACITY")
        .or_else(|| crate::overlay::saved("menu_opacity")?.parse::<f32>().ok().filter(|v| v.is_finite()))
        .filter(|v| (0.50..=1.0).contains(v))
        .unwrap_or(0.96)
});

pub(crate) fn menu_opacity_changed() {
    crate::overlay::save("menu_opacity", &format!("{:.2}", MENU_OPACITY.get()));
}

/// F1 Menu logical width in points (`VICTORY_MENU_WIDTH` or saved `menu_width`, default 600).
pub(crate) static MENU_WIDTH: LiveF32 = LiveF32::new("VICTORY_MENU_WIDTH", || {
    env_f32("VICTORY_MENU_WIDTH")
        .or_else(|| crate::overlay::saved("menu_width")?.parse::<f32>().ok().filter(|v| v.is_finite()))
        .filter(|v| (440.0..=920.0).contains(v))
        .unwrap_or(600.0)
});

pub(crate) fn menu_width_changed() {
    crate::overlay::save("menu_width", &format!("{:.0}", MENU_WIDTH.get()));
}

/// F1 Floating Window logical height in points (`VICTORY_MENU_HEIGHT` or saved `menu_height`, default 640).
pub(crate) static MENU_HEIGHT: LiveF32 = LiveF32::new("VICTORY_MENU_HEIGHT", || {
    env_f32("VICTORY_MENU_HEIGHT")
        .or_else(|| crate::overlay::saved("menu_height")?.parse::<f32>().ok().filter(|v| v.is_finite()))
        .filter(|v| (380.0..=1000.0).contains(v))
        .unwrap_or(640.0)
});

pub(crate) fn menu_height_changed() {
    crate::overlay::save("menu_height", &format!("{:.0}", MENU_HEIGHT.get()));
}

/// Floating F1 window normalized position (`0.0..=1.0` across available screen travel; default centered `0.5, 0.5`).
pub(crate) static MENU_POS_X: LiveF32 = LiveF32::new("VICTORY_MENU_POS_X", || {
    crate::overlay::saved("menu_pos_x")
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .unwrap_or(0.5)
});

pub(crate) static MENU_POS_Y: LiveF32 = LiveF32::new("VICTORY_MENU_POS_Y", || {
    crate::overlay::saved("menu_pos_y")
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .unwrap_or(0.5)
});

pub(crate) fn save_menu_pos(nx: f32, ny: f32) {
    let nx = nx.clamp(0.0, 1.0);
    let ny = ny.clamp(0.0, 1.0);
    MENU_POS_X.store(nx);
    MENU_POS_Y.store(ny);
    crate::overlay::save("menu_pos_x", &format!("{nx:.4}"));
    crate::overlay::save("menu_pos_y", &format!("{ny:.4}"));
}

pub(crate) fn reset_menu_window() {
    MENU_WIDTH.set(600.0);
    menu_width_changed();
    MENU_HEIGHT.set(640.0);
    menu_height_changed();
    MENU_OPACITY.set(0.96);
    menu_opacity_changed();
    save_menu_pos(0.5, 0.5);
}

fn postfx_env_or_saved(env_name: &str, saved_key: &str) -> bool {
    match std::env::var(env_name) {
        Ok(v) => !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"),
        Err(_) => crate::overlay::saved(saved_key).is_none_or(|v| v != "0"),
    }
}

/// Screen-edge vignette (`VICTORY_VIGNETTE` if set; else what the menu saved
/// last; on by default). Switched live via `victory_loader::postfx`.
pub(crate) static VIGNETTE: LiveBool =
    LiveBool::new("VICTORY_VIGNETTE", || postfx_env_or_saved("VICTORY_VIGNETTE", "vignette"));

/// Depth of field (`VICTORY_DOF` if set; else what the menu saved last; on by
/// default). Switched live via `victory_loader::postfx`.
pub(crate) static DOF: LiveBool = LiveBool::new("VICTORY_DOF", || postfx_env_or_saved("VICTORY_DOF", "dof"));

fn vignette_changed() {
    let on = VIGNETTE.get();
    crate::overlay::save("vignette", if on { "1" } else { "0" });
    crate::overlay::feed::notify_postfx(on, DOF.get());
}

fn dof_changed() {
    let on = DOF.get();
    crate::overlay::save("dof", if on { "1" } else { "0" });
    crate::overlay::feed::notify_postfx(VIGNETTE.get(), on);
}

/// What kind of value an entry has.
pub(crate) enum Kind {
    Bool(&'static LiveBool),
    /// With its range, the decimals shown and its unit ("ms", "×", "m"; ""
    /// for none).
    Number { value: &'static LiveF32, min: f32, max: f32, decimals: usize, unit: &'static str },
}

/// A switch the menu can change.
pub(crate) struct Entry {
    pub(crate) group: &'static str,
    /// What the menu calls it.
    pub(crate) label: &'static str,
    /// One or two sentences, shown when the pointer rests on it.
    pub(crate) description: &'static str,
    pub(crate) kind: Kind,
    /// Run after a change (makes it take effect where a read alone does not).
    pub(crate) apply: Option<fn()>,
}

impl Entry {
    pub(crate) fn name(&self) -> &'static str {
        match self.kind {
            Kind::Bool(b) => b.name,
            Kind::Number { value, .. } => value.name,
        }
    }

    /// Back to what the run started with.
    pub(crate) fn reset(&self) {
        match self.kind {
            Kind::Bool(b) => b.set(b.start()),
            Kind::Number { value, .. } => value.set(value.start()),
        }
        if let Some(apply) = self.apply {
            apply();
        }
    }

    /// Whether it differs from what the run started with.
    pub(crate) fn changed(&self) -> bool {
        match self.kind {
            Kind::Bool(b) => b.get() != b.start(),
            Kind::Number { value, .. } => value.get() != value.start(),
        }
    }
}

fn frame_interval_changed() {
    crate::frame::interval_changed();
}

const fn number(value: &'static LiveF32, min: f32, max: f32, decimals: usize, unit: &'static str) -> Kind {
    Kind::Number { value, min, max, decimals, unit }
}

/// The switches the menu can change, in the order shown.
pub(crate) fn entries() -> &'static [Entry] {
    static ENTRIES: [Entry; 44] = [
        Entry {
            group: "Lighting",
            label: "间接光",
            description: "光追间接光的替代：取估计值的比例，或直接取常数。0 表示保留游戏原本的输出。F6 / F7 可步进调节。",
            kind: number(&AMBIENT_LEVEL, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "真实相机",
            description: "从游戏的视图常量里读取每个视图的近平面与垂直视场角。关闭则沿用固定的 0.1 m 与 0.45。",
            kind: Kind::Bool(&AMBIENT_CAMERA),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "折痕阴影",
            description: "按场景深度压暗角落与折痕处的替代光照（F8）。",
            kind: Kind::Bool(&AMBIENT_SHADED),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "折痕强度",
            description: "折痕能被压多暗。",
            kind: number(&AMBIENT_STRENGTH, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "折痕半径",
            description: "在一点周围多大范围内查找折痕。",
            kind: number(&AMBIENT_RADIUS, 0.05, 3.0, 2, "m"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "空气辉光上限",
            description: "空气散射的上限，以周围光量的倍数表示（日落时那层褐色薄雾）。0 表示保留游戏原本的。",
            kind: number(&AMBIENT_AIR, 0.0, 8.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "玻璃与烟雾上限",
            description: "把室内（玻璃、烟、粒子、雾）的 alpha 光 froxel 限制在周围光量的这个倍数内，室外、窗户与零值不动。0 表示保留游戏原本的。",
            kind: number(&AMBIENT_ALPHA, 0.0, 8.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "光照收敛时间",
            description: "走进/走出时周围光照跟随的速度。0 表示沿用每帧固定比例。",
            kind: number(&AMBIENT_SETTLE_MS, 0.0, 5000.0, 0, "ms"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "突变阈值",
            description: "周围光照变化超过这个倍数时立即采纳（当作进入新房间）。0 表示从不。",
            kind: number(&AMBIENT_JUMP, 0.0, 20.0, 1, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "反射替代",
            description: "没有光追时反射一律显示天空，室内也一样。大于 0 时，表面反射的内容会被拉近到该方向的光照估计值（该方向是天空时仍用游戏原本的）。0 保留游戏原本的反射。需要间接光估计。",
            kind: number(&REFLECT_LEVEL, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "玻璃反射",
            description: "用与不透明反射相同的估计与天空判定，限制室内玻璃（窗户、挡风玻璃、瓶子）的反射。0 保留游戏原本的。",
            kind: number(&REFLECT_GLASS, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "水面反射",
            description: "用相同的估计与天空判定，限制遮蔽处水面（桥下、码头下、室内泳池）的天空反射。0 保留游戏原本的。",
            kind: number(&REFLECT_WATER, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "降噪前光线未命中",
            description: "在 CS_RayMiss（1280×720）之后、时空降噪之前，用每条光线自身的打包方向来约束未命中的反射光线。曲面玻璃与水面的法线更正确。0 表示关闭。",
            kind: number(&REFLECT_RAYMISS, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "画面外局部光源",
            description: "把镜头后方附近的灯与招牌（来自游戏上传的光源列表）加入环境光估计，灯离开画面时房间仍保持暖调。0 表示关闭。",
            kind: number(&AMBIENT_LIGHTS, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "次级视图",
            description: "在屏幕探针不运行的视图（暂停菜单、衣橱、镜子）里填补探针未命中的黑块，并压制室内天空过曝。0 保留游戏原本的。",
            kind: number(&AMBIENT_SECONDARY, 0.0, 3.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "激光深度碰撞",
            description: "让武器激光对缓存场景深度做步进，使光束停在墙面与障碍上，而不是穿过几何体。",
            kind: Kind::Bool(&LASER_DEPTH),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "粒子深度碰撞",
            description: "让光追 GPU 粒子（火花、碎屑）与缓存场景深度碰撞反弹，而不是穿过地板与墙。",
            kind: Kind::Bool(&PARTICLE_DEPTH),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "反射上限",
            description: "表面反射的上限，以反射方向光量的倍数表示。越低，室内地板越暗哑。",
            kind: number(&REFLECT_MOST, 0.0, 10.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "反射下限",
            description: "比反射方向光量这个比例更暗的部分会被抬到该值（反射保持为黑）。0 表示不处理。",
            kind: number(&REFLECT_LEAST, 0.0, 2.0, 2, "×"),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "反射：天空光照判定",
            description: "只有当游戏自身的漫射光就是天空光时，视图的反射才保留游戏的天空（视作室外）。关闭时，被灯光照亮或带窗户的房间可能被算作室外，其中的光滑表面（眼睛、亮面地板）会反射天空。",
            kind: Kind::Bool(&REFLECT_SKYLIT),
            apply: None,
        },
        Entry {
            group: "Lighting",
            label: "局部室外判定",
            description: "按局部漫射光逐处判定室外与天空光照，而不是全视图取中位数；这样隧道口、敞开车库与桥下水面仍被约束，而室外日光不受影响。",
            kind: Kind::Bool(&AMBIENT_LOCAL_GATE),
            apply: None,
        },
        Entry {
            group: "Frame pacing",
            label: "帧率上限",
            description: "我们的帧时钟与游戏自带的限速器一起按下方的间隔走，立即生效并跨启动保留。启动时没设 VICTORY_FRAME_INTERVAL_MS 的话，游戏自带限速器保持原速率，因此只能往慢里调。",
            kind: Kind::Bool(&FRAME_INTERVAL_SET),
            apply: Some(frame_interval_changed),
        },
        Entry {
            group: "Frame pacing",
            label: "帧间隔",
            description: "我们帧时钟的间隔：16.667 ms 是 60 fps，33.333 是 30 fps，0 表示不等待。",
            kind: number(&FRAME_INTERVAL_MS, 0.0, 100.0, 2, "ms"),
            apply: Some(frame_interval_changed),
        },
        Entry {
            group: "Pipelines",
            label: "管线等待",
            description: "一帧最多等宿主管线生成多久（所有线程合计）；超过就跳过这一帧的绘制。",
            kind: number(&PIPELINE_WAIT_MS, 0.0, 10000.0, 0, "ms"),
            apply: None,
        },
        Entry {
            group: "Pipelines",
            label: "遮挡图回退",
            description: "修「物体闪一下就不见」（树木、建筑、车辆）：某一帧游戏的 CPU 遮挡图还没上传时，剔除读到的是「很远」而不是「就在镜头前」，因此那一帧不会误隐藏东西。",
            kind: Kind::Bool(&OCCLUSION_FAR),
            apply: None,
        },
        Entry {
            group: "Pipelines",
            label: "树木：复制剔除表",
            description: "在录制时复制剔除用的 UAV 表，避免游戏为下一帧改写槽位时把剔除结果写进错误的缓冲或空指针（树木、地形块与阴影闪一帧消失）。",
            kind: Kind::Bool(&SNAPSHOT_UAV_TABLES),
            apply: None,
        },
        Entry {
            group: "Pipelines",
            label: "精简：检查拆分点（不拆分）",
            description: "多线程拆分大列表的诊断：空闲线程跟随游戏在列表里设置的内容，并与翻译线程在每个片段上的状态比对。不实际拆分，只记录一致/不一致（STATS 日志）。",
            kind: Kind::Bool(&THIN_SPLIT_CHECK),
            apply: None,
        },
        Entry {
            group: "Pipelines",
            label: "精简：多线程拆分大列表",
            description: "实验性：当直接列表有 8 个以上片段堵在翻译线程后面时，另一个线程接管后半段（从游戏设定的状态开始），放进自己的宿主列表并在第一个之后紧接着执行；后续部分还能再拆，最多 4 份（VICTORY_THIN_SPLIT_PARTS）。可降低上千次绘制列表上的「thin」等待。注意观察闪烁或贴图错误。",
            kind: Kind::Bool(&THIN_SPLIT),
            apply: None,
        },
        Entry {
            group: "Textures",
            label: "不等待重映射",
            description: "纹理刷新遇到运行时正在重映射内存时，改走内核读取而不是等待；这类纹理可能晚一帧显示。",
            kind: Kind::Bool(&TEXTURE_NO_WAIT),
            apply: None,
        },
        Entry {
            group: "Textures",
            label: "热点纹理",
            description: "被其他视图写入的纹理（视频、加载画面）会在一段时间内逐帧检查，而不是每八帧一次。",
            kind: Kind::Bool(&TEXTURE_HOT),
            apply: None,
        },
        Entry {
            group: "Overlay",
            label: "覆盖层缩放",
            description: "同时缩放 F3 HUD 与 F1 抽屉（也会跟随显示高度）。跨启动保留。",
            kind: number(&OVERLAY_SCALE, 0.5, 2.5, 2, "×"),
            apply: Some(overlay_scale_changed),
        },
        Entry {
            group: "Overlay",
            label: "HUD 不透明度",
            description: "控制带框 F3 HUD 样式（滚动条、卡片、徽章）的背景不透明度，以及无边框样式的文字底衬对比度。",
            kind: number(&HUD_OPACITY, 0.35, 1.0, 2, ""),
            apply: Some(hud_opacity_changed),
        },
        Entry {
            group: "Overlay",
            label: "帧时间图表",
            description: "在 F3 HUD 上显示实时帧时间曲线。",
            kind: Kind::Bool(&HUD_SHOW_GRAPH),
            apply: Some(hud_graph_changed),
        },
        Entry {
            group: "Overlay",
            label: "CPU 与内存",
            description: "在 F3 HUD 上显示总体 CPU 负载与系统内存占用。",
            kind: Kind::Bool(&HUD_SHOW_CPU_RAM),
            apply: Some(hud_cpu_ram_changed),
        },
        Entry {
            group: "Overlay",
            label: "开发者 HUD 指标",
            description: "在 F3 HUD 上显示翻译线程耗时（提交毫秒与迟到命令列表）。默认关闭，保持游戏画面干净。",
            kind: Kind::Bool(&HUD_SHOW_DEV),
            apply: Some(hud_dev_changed),
        },
        Entry {
            group: "Overlay",
            label: "菜单不透明度",
            description: "控制 F1 菜单抽屉或浮动窗口的背景不透明度。数值越低越能看清菜单后面的游戏画面。跨启动保留。",
            kind: number(&MENU_OPACITY, 0.50, 1.0, 2, ""),
            apply: Some(menu_opacity_changed),
        },
        Entry {
            group: "Overlay",
            label: "菜单宽度",
            description: "调整 F1 菜单宽度（也可以拖边缘改变）。跨启动保留。",
            kind: number(&MENU_WIDTH, 440.0, 920.0, 0, "px"),
            apply: Some(menu_width_changed),
        },
        Entry {
            group: "Overlay",
            label: "浮窗高度",
            description: "浮动窗口模式下调整 F1 菜单高度（也可以拖底边或角改变）。跨启动保留。",
            kind: number(&MENU_HEIGHT, 380.0, 1000.0, 0, "px"),
            apply: Some(menu_height_changed),
        },
        Entry {
            group: "Overlay",
            label: "作弊页",
            description: "在 F1 抽屉里显示「作弊」页（剧情模式作弊、实时视场角与自由镜头）。默认关闭。",
            kind: Kind::Bool(&CHEATS),
            apply: Some(cheats_changed),
        },
        Entry {
            group: "Overlay",
            label: "菜单打开时仍可操作游戏",
            description: "F1 抽屉打开时，手柄与键盘仍可操作游戏（在搜索框里打字时会自动暂停）。跨启动保留。",
            kind: Kind::Bool(&MENU_PASSTHROUGH),
            apply: Some(menu_passthrough_changed),
        },
        Entry {
            group: "Overlay",
            label: "开发者模式页",
            description: "显示「开发」与「可调项」页：完整遥测、实时可调项管理器、翻译线程与管线统计、诊断导出、流送开关、21 个光照替代可调项，以及 VICTORY_* 启动变量。",
            kind: Kind::Bool(&DEV_MODE),
            apply: Some(dev_mode_changed),
        },
        Entry {
            group: "帧生成",
            label: "帧生成",
            description: "AMD FSR 或 NVIDIA DLSS 帧生成：用 PC 超分的深度与运动向量，在游戏每两帧之间插入生成帧。以帧生成启动的本轮（FFX 或 Streamline 交换链）可实时开关，否则下次启动生效。游戏 HUD 不参与插帧（VICTORY_FRAMEGEN_HUDLESS）。跨启动保留。",
            kind: Kind::Bool(&FRAMEGEN),
            apply: Some(framegen_changed),
        },
        Entry {
            group: "Post-processing",
            label: "暗角",
            description: "通过游戏的 PostFX 暗角图层（TimeCycle 与效果暗角）压暗屏幕四角与边缘。下一帧实时切换，并跨启动保留。",
            kind: Kind::Bool(&VIGNETTE),
            apply: Some(vignette_changed),
        },
        Entry {
            group: "Post-processing",
            label: "景深",
            description: "通过游戏的 DoF 通道把玩法与过场里失焦的前景/背景模糊掉。关闭会在下一帧干净地跳过 DoF 通道，并跨启动保留。",
            kind: Kind::Bool(&DOF),
            apply: Some(dof_changed),
        },
    ];
    &ENTRIES
}

/// The `VICTORY_*` variables of the environment, which the menu shows as
/// they were at the start (the ones read once).
pub(crate) fn environment() -> &'static [(String, String)] {
    static ENV: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    ENV.get_or_init(|| {
        let mut all: Vec<(String, String)> = std::env::vars_os()
            .filter_map(|(k, v)| Some((k.into_string().ok()?, v.to_string_lossy().into_owned())))
            .filter(|(k, _)| k.starts_with("VICTORY_"))
            .collect();
        all.sort();
        all
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_starts_from_its_variable_and_changes() {
        static B: LiveBool = LiveBool::new("TEST_B", || true);
        static F: LiveF32 = LiveF32::new("TEST_F", || 1.5);
        assert!(B.get());
        B.set(false);
        assert!(!B.get());
        assert!(B.start());
        assert_eq!(F.get(), 1.5);
        F.set(0.25);
        assert_eq!((F.get(), F.start()), (0.25, 1.5));
        F.set(F.start());
        assert_eq!(F.get(), 1.5);
    }

    #[test]
    fn entries_have_names() {
        for e in entries() {
            assert!(e.name().starts_with("VICTORY_"), "{}", e.name());
            assert!(!e.description.is_empty());
        }
    }
}
