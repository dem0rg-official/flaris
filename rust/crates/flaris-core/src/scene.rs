use serde::{Deserialize, Serialize};

use crate::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EffectMood {
    All,
    Motion,
    Rhythm,
    Nature,
    Calm,
    Vibrant,
    Cyber,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectDirection {
    Forward,
    Reverse,
    CenterOut,
    PingPong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuiltInEffectKind {
    // Motion & spatial patterns
    KnightRiderScanner,
    TheaterChase,
    BouncingBall,
    ConvergeMeet,
    DivergeSplit,
    SegmentTrain,
    MeteorShower,
    DualMeteor,
    RunningLights,
    HelixSpiral,
    // Rhythm, flashes & bursts
    TwinkleSparkle,
    ConfettiPop,
    FireworksBurst,
    LightningStorm,
    PoliceBeacon,
    StrobeFlash,
    HeartbeatPulse,
    SpectrumBars,
    CyberGlitch,
    // Nature & atmosphere
    CandleFlame,
    WarmFireplace,
    AuroraBorealis,
    OceanDrift,
    ForestFireflies,
    RainDrops,
    LavaLamp,
    SunsetGlow,
    // Gradients & smooth color flows
    RainbowFlow,
    GradientWave,
    BreathingPulse,
    ColorJump7,
    NeonCyberpunk,
    PlasmaField,
    PrismSparkle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuiltInEffectMeta {
    pub kind: BuiltInEffectKind,
    pub id: String,
    pub name: String,
    pub description: String,
    pub mood: EffectMood,
    pub preview_colors: Vec<Rgb>,
    pub default_speed: f32,
}

/// Protocol-native firmware scene / mode definition exposed uniformly across all LED drivers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirmwareSceneMeta {
    /// Hardware opcode or scene index understood by the device's driver.
    pub id: u8,
    /// Stable globally unique key (e.g. `"zg_game"`, `"elk_jump_rgb"`, `"tri_fade7"`).
    pub key: String,
    pub name_ru: String,
    pub name_en: String,
    /// Category slug (e.g. `"life"`, `"nature"`, `"jump"`, `"fade"`, `"breathe"`, `"strobe"`).
    pub category: String,
    pub default_speed: u8,
    /// Preview animation style (`"wave"`, `"jump"`, `"fade"`, `"breathe"`, `"strobe"`, `"chase"`).
    pub preview_style: String,
    pub preview_palette: Vec<Rgb>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneKeyframe {
    /// Position along the loop in `0.0..=1.0`.
    pub position: f32,
    /// Gradient stops across the strip for this keyframe.
    pub colors: Vec<Rgb>,
    /// Brightness multiplier `0.0..=1.0`.
    pub brightness: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomScene {
    pub id: String,
    pub name: String,
    pub mood: EffectMood,
    pub speed: f32,
    pub brightness: u8,
    pub direction: EffectDirection,
    pub keyframes: Vec<SceneKeyframe>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlaybackMode {
    Solid(Rgb),
    Cct { kelvin: u16 },
    Painted(Vec<Rgb>),
    BuiltIn {
        kind: BuiltInEffectKind,
        speed: f32,
        direction: EffectDirection,
        custom_palette: Vec<Rgb>,
    },
    CustomScene(CustomScene),
}
