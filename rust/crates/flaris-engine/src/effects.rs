use std::f32::consts::TAU;

use flaris_core::{
    BuiltInEffectKind, BuiltInEffectMeta, EffectDirection, EffectMood, GammaTable, Hsv,
    PixelBuffer, Rgb,
};

/// Returns metadata for all 34 built-in dynamic effects across motion, rhythm, nature, and smooth categories.
pub fn built_in_catalog() -> Vec<BuiltInEffectMeta> {
    use BuiltInEffectKind::*;
    vec![
        // --- Motion & Spatial Patterns ---
        BuiltInEffectMeta {
            kind: KnightRiderScanner,
            id: "knight_rider".into(),
            name: "Сканер (Бегущая точка)".into(),
            description: "Яркий луч со шлейфом, скользящий туда-обратно по ленте".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0xFF1744), Rgb::from_hex(0xFF616F), Rgb::from_hex(0x2B040A)],
            default_speed: 1.1,
        },
        BuiltInEffectMeta {
            kind: TheaterChase,
            id: "theater_chase".into(),
            name: "Театральная погоня".into(),
            description: "Классический бегущий марш сегментов с контрастными паузами".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x161B2E), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.2,
        },
        BuiltInEffectMeta {
            kind: BouncingBall,
            id: "bouncing_ball".into(),
            name: "Прыгающий импульс".into(),
            description: "Световые мячики с гравитационным отскоком от краёв ленты".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0x00F5A0), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0x9D6BFF)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: ConvergeMeet,
            id: "converge_meet".into(),
            name: "Встречные лучи".into(),
            description: "Два световых потока летят с краёв и вспыхивают в центре".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFFFFF), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.1,
        },
        BuiltInEffectMeta {
            kind: DivergeSplit,
            id: "diverge_split".into(),
            name: "Волна из центра".into(),
            description: "Импульсы рождаются в центре и расходятся симметрично к краям".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0x9D6BFF), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0xFF4D79)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: SegmentTrain,
            id: "segment_train".into(),
            name: "Световой поезд".into(),
            description: "Чёткие цветные блоки-вагоны, движущиеся цепочкой".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: MeteorShower,
            id: "meteor_shower".into(),
            name: "Метеор".into(),
            description: "Яркая комета с плавно затухающим искрящимся хвостом".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0xFFFFFF), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0x1E2A78)],
            default_speed: 1.3,
        },
        BuiltInEffectMeta {
            kind: DualMeteor,
            id: "dual_meteor".into(),
            name: "Двойной метеор".into(),
            description: "Две кометы разных цветов на встречных курсах".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x00F0FF)],
            default_speed: 1.25,
        },
        BuiltInEffectMeta {
            kind: RunningLights,
            id: "running_lights".into(),
            name: "Бегущие огни".into(),
            description: "Плавные синусоидальные световые импульсы вдоль ленты".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0x38E8FF), Rgb::from_hex(0x7B61FF), Rgb::from_hex(0xFF4D79)],
            default_speed: 1.3,
        },
        BuiltInEffectMeta {
            kind: HelixSpiral,
            id: "helix_spiral".into(),
            name: "ДНК-спираль".into(),
            description: "Две переплетающиеся световые волны в противофазе".into(),
            mood: EffectMood::Motion,
            preview_colors: vec![Rgb::from_hex(0x00F5A0), Rgb::from_hex(0x7000FF), Rgb::from_hex(0xFF007F)],
            default_speed: 1.0,
        },

        // --- Rhythm, Flashes & Bursts ---
        BuiltInEffectMeta {
            kind: TwinkleSparkle,
            id: "twinkle_sparkle".into(),
            name: "Звёздные искры".into(),
            description: "Случайное мерцание кристаллов на мягком тёмном фоне".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0x121830), Rgb::from_hex(0xFFFFFF), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: ConfettiPop,
            id: "confetti_pop".into(),
            name: "Конфетти".into(),
            description: "Яркие вспыхивающие и затухающие цветные точки по всей ленте".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFD166), Rgb::from_hex(0x06D6A0)],
            default_speed: 1.1,
        },
        BuiltInEffectMeta {
            kind: FireworksBurst,
            id: "fireworks_burst".into(),
            name: "Фейерверк".into(),
            description: "Взрыв искр из случайной точки с разлётом и затуханием".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0xFFD54F), Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x9D6BFF)],
            default_speed: 1.15,
        },
        BuiltInEffectMeta {
            kind: LightningStorm,
            id: "lightning_storm".into(),
            name: "Гроза и молнии".into(),
            description: "Глубокое ночное небо с резкими двойными вспышками молний".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0x0B1026), Rgb::from_hex(0x70A1FF), Rgb::from_hex(0xFFFFFF)],
            default_speed: 1.2,
        },
        BuiltInEffectMeta {
            kind: PoliceBeacon,
            id: "police_beacon".into(),
            name: "Маяк (Двойной строб)".into(),
            description: "Чередование контрастных строб-вспышек левой и правой половин".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0xFF1744), Rgb::from_hex(0x0B0E18), Rgb::from_hex(0x2979FF)],
            default_speed: 1.5,
        },
        BuiltInEffectMeta {
            kind: StrobeFlash,
            id: "strobe_flash".into(),
            name: "Стробоскоп".into(),
            description: "Ритмичные импульсные вспышки для динамичной атмосферы".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0xFFFFFF), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.5,
        },
        BuiltInEffectMeta {
            kind: HeartbeatPulse,
            id: "heartbeat_pulse".into(),
            name: "Сердцебиение".into(),
            description: "Характерный двойной пульс «тук-тук» с мягким затуханием".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0xFF1744), Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x300612)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: SpectrumBars,
            id: "spectrum_bars".into(),
            name: "Эквалайзер".into(),
            description: "Живые столбики уровня, прыгающие от центра ленты".into(),
            mood: EffectMood::Rhythm,
            preview_colors: vec![Rgb::from_hex(0x00F5A0), Rgb::from_hex(0xFFD166), Rgb::from_hex(0xFF4D79)],
            default_speed: 1.3,
        },
        BuiltInEffectMeta {
            kind: CyberGlitch,
            id: "cyber_glitch".into(),
            name: "Кибер-глитч".into(),
            description: "Цифровые помехи и резкие сдвиги неоновых сегментов".into(),
            mood: EffectMood::Cyber,
            preview_colors: vec![Rgb::from_hex(0x00F0FF), Rgb::from_hex(0xFF007F), Rgb::from_hex(0xFFFFFF)],
            default_speed: 1.4,
        },

        // --- Nature & Atmosphere ---
        BuiltInEffectMeta {
            kind: CandleFlame,
            id: "candle_flame".into(),
            name: "Пламя свечи".into(),
            description: "Тёплое живое мерцание огня с янтарными искрами".into(),
            mood: EffectMood::Nature,
            preview_colors: vec![Rgb::from_hex(0xFF4500), Rgb::from_hex(0xFF9800), Rgb::from_hex(0xFFD54F)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: WarmFireplace,
            id: "warm_fireplace".into(),
            name: "Камин".into(),
            description: "Глубокое тлеющее свечение углей и мягкие языки пламени".into(),
            mood: EffectMood::Nature,
            preview_colors: vec![Rgb::from_hex(0x8E1600), Rgb::from_hex(0xFF5722), Rgb::from_hex(0xFFAB40)],
            default_speed: 0.85,
        },
        BuiltInEffectMeta {
            kind: AuroraBorealis,
            id: "aurora_borealis".into(),
            name: "Северное сияние".into(),
            description: "Изумрудные, бирюзовые и фиолетовые ленты полярного неба".into(),
            mood: EffectMood::Nature,
            preview_colors: vec![Rgb::from_hex(0x00F5A0), Rgb::from_hex(0x00D9F5), Rgb::from_hex(0x8E54E9)],
            default_speed: 0.65,
        },
        BuiltInEffectMeta {
            kind: OceanDrift,
            id: "ocean_drift".into(),
            name: "Океан".into(),
            description: "Глубокий сапфир, морская волна и бирюзовые блики".into(),
            mood: EffectMood::Nature,
            preview_colors: vec![Rgb::from_hex(0x003973), Rgb::from_hex(0x00B4DB), Rgb::from_hex(0xA8FFEB)],
            default_speed: 0.75,
        },
        BuiltInEffectMeta {
            kind: ForestFireflies,
            id: "forest_fireflies".into(),
            name: "Светлячки".into(),
            description: "Тёплые золотистые огоньки на фоне ночной листвы".into(),
            mood: EffectMood::Nature,
            preview_colors: vec![Rgb::from_hex(0x0F3D2E), Rgb::from_hex(0x32E875), Rgb::from_hex(0xFFE066)],
            default_speed: 0.9,
        },
        BuiltInEffectMeta {
            kind: RainDrops,
            id: "rain_drops".into(),
            name: "Ночной дождь".into(),
            description: "Падающие капли света с мягкими кругами затухания".into(),
            mood: EffectMood::Nature,
            preview_colors: vec![Rgb::from_hex(0x0A1931), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0xB3E5FC)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: LavaLamp,
            id: "lava_lamp".into(),
            name: "Лава-лампа".into(),
            description: "Медленные перетекающие капли расплавленного цвета".into(),
            mood: EffectMood::Calm,
            preview_colors: vec![Rgb::from_hex(0x6A0572), Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D)],
            default_speed: 0.6,
        },
        BuiltInEffectMeta {
            kind: SunsetGlow,
            id: "sunset_glow".into(),
            name: "Закат".into(),
            description: "Тёплый переход от багряного горизонта к золотому и лиловому".into(),
            mood: EffectMood::Calm,
            preview_colors: vec![Rgb::from_hex(0xFF512F), Rgb::from_hex(0xF09819), Rgb::from_hex(0xDD2476)],
            default_speed: 0.6,
        },

        // --- Gradients & Smooth Color Flows ---
        BuiltInEffectMeta {
            kind: RainbowFlow,
            id: "rainbow_flow".into(),
            name: "Радужный поток".into(),
            description: "Плавное перетекание спектра вдоль всей ленты".into(),
            mood: EffectMood::Vibrant,
            preview_colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x32E875), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: GradientWave,
            id: "gradient_wave".into(),
            name: "Градиентная волна".into(),
            description: "Мягкие синусоидальные волны выбранной палитры".into(),
            mood: EffectMood::Calm,
            preview_colors: vec![Rgb::from_hex(0xFF5C7C), Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x38E8FF)],
            default_speed: 0.8,
        },
        BuiltInEffectMeta {
            kind: BreathingPulse,
            id: "breathing_pulse".into(),
            name: "Дыхание".into(),
            description: "Медитативная пульсация яркости в ритме вдоха".into(),
            mood: EffectMood::Calm,
            preview_colors: vec![Rgb::from_hex(0x5E72EB), Rgb::from_hex(0xFF9190)],
            default_speed: 0.7,
        },
        BuiltInEffectMeta {
            kind: ColorJump7,
            id: "color_jump_7".into(),
            name: "Ступенчатая смена".into(),
            description: "Чёткое переключение цветов палитры по тактам".into(),
            mood: EffectMood::Vibrant,
            preview_colors: vec![Rgb::from_hex(0xFF1744), Rgb::from_hex(0xFFD600), Rgb::from_hex(0x00E676), Rgb::from_hex(0x2979FF)],
            default_speed: 1.0,
        },
        BuiltInEffectMeta {
            kind: NeonCyberpunk,
            id: "neon_cyberpunk".into(),
            name: "Неон Киберпанк".into(),
            description: "Электрический маджента-циан с импульсами мегаполиса".into(),
            mood: EffectMood::Cyber,
            preview_colors: vec![Rgb::from_hex(0xFF007F), Rgb::from_hex(0x7000FF), Rgb::from_hex(0x00F0FF)],
            default_speed: 1.2,
        },
        BuiltInEffectMeta {
            kind: PlasmaField,
            id: "plasma_field".into(),
            name: "Плазма".into(),
            description: "Интерференция цветных энергетических волн".into(),
            mood: EffectMood::Vibrant,
            preview_colors: vec![Rgb::from_hex(0xFF00CC), Rgb::from_hex(0x3333FF), Rgb::from_hex(0x00FFCC)],
            default_speed: 1.1,
        },
        BuiltInEffectMeta {
            kind: PrismSparkle,
            id: "prism_sparkle".into(),
            name: "Призма Flaris".into(),
            description: "Фирменное сияние с переливающимися кристальными искрами".into(),
            mood: EffectMood::Vibrant,
            preview_colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x38E8FF)],
            default_speed: 1.0,
        },
    ]
}

fn map_position(i: usize, count: usize, direction: EffectDirection, phase: f32) -> f32 {
    let u = if count <= 1 {
        0.0
    } else {
        i as f32 / (count - 1) as f32
    };
    match direction {
        EffectDirection::Forward => u,
        EffectDirection::Reverse => 1.0 - u,
        EffectDirection::CenterOut => (u - 0.5).abs() * 2.0,
        EffectDirection::PingPong => {
            let tri = (phase % 2.0 - 1.0).abs();
            (u - tri).abs()
        }
    }
}

fn sample_palette(palette: &[Rgb], t: f32) -> Rgb {
    if palette.is_empty() {
        return Rgb::BLACK;
    }
    if palette.len() == 1 {
        return palette[0];
    }
    let wrapped = t.rem_euclid(1.0);
    let scaled = wrapped * (palette.len() - 1) as f32;
    let idx = scaled.floor() as usize;
    let next = (idx + 1).min(palette.len() - 1);
    palette[idx].lerp(palette[next], scaled - idx as f32)
}

fn hash01(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737);
    x = (x >> 22) ^ x;
    (x as f32) / (u32::MAX as f32)
}

fn pick_palette<'a>(custom: &'a [Rgb], fallback: &'a [Rgb]) -> &'a [Rgb] {
    if custom.is_empty() {
        fallback
    } else {
        custom
    }
}

/// Renders a single animation frame for `count` pixels at `time_secs`.
/// When `custom_palette` is non-empty, the effect is dynamically colored using the user's chosen palette!
#[allow(clippy::too_many_arguments)]
pub fn render_built_in(
    kind: BuiltInEffectKind,
    count: usize,
    time_secs: f32,
    speed: f32,
    brightness: u8,
    direction: EffectDirection,
    custom_palette: &[Rgb],
    gamma: Option<&GammaTable>,
) -> PixelBuffer {
    let count = count.max(1);
    let t = time_secs * speed.clamp(0.1, 5.0);
    let mut pixels = Vec::with_capacity(count);

    for i in 0..count {
        let pos = map_position(i, count, direction, t * 0.5);
        let raw = match kind {
            BuiltInEffectKind::KnightRiderScanner => {
                let def = [Rgb::from_hex(0xFF1744), Rgb::from_hex(0xFF616F)];
                let pal = pick_palette(custom_palette, &def);
                let head = 0.5 + 0.5 * (t * 2.2).sin();
                let dist = (pos - head).abs();
                let intensity = (1.0 - (dist * 5.2).min(1.0)).powf(2.2);
                sample_palette(pal, (t * 0.15).fract()).scale((intensity * 255.0) as u8)
            }
            BuiltInEffectKind::TheaterChase => {
                let def = [Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x38E8FF)];
                let pal = pick_palette(custom_palette, &def);
                let step = (t * 8.0).floor() as usize;
                let idx_mod = (i + step) % 4;
                if idx_mod == 0 {
                    sample_palette(pal, ((i / 4) as f32 * 0.25 + t * 0.1).fract())
                } else if idx_mod == 1 {
                    sample_palette(pal, ((i / 4) as f32 * 0.25 + t * 0.1).fract()).scale(70)
                } else {
                    Rgb::new(4, 5, 10)
                }
            }
            BuiltInEffectKind::BouncingBall => {
                let def = [Rgb::from_hex(0x00F5A0), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0xFF4D79)];
                let pal = pick_palette(custom_palette, &def);
                let mut acc_r = 0u16;
                let mut acc_g = 0u16;
                let mut acc_b = 0u16;
                for ball in 0..3 {
                    let phase = (t * (0.75 + ball as f32 * 0.18) + ball as f32 * 0.33).fract();
                    // Parabolic bounce curve: 4*p*(1-p)
                    let height = 4.0 * phase * (1.0 - phase);
                    let dist = (pos - height).abs();
                    let glow = (1.0 - (dist * 9.0).min(1.0)).powf(2.0);
                    let c = pal[ball % pal.len()].scale((glow * 255.0) as u8);
                    acc_r = (acc_r + c.r as u16).min(255);
                    acc_g = (acc_g + c.g as u16).min(255);
                    acc_b = (acc_b + c.b as u16).min(255);
                }
                Rgb::new(acc_r as u8, acc_g as u8, acc_b as u8)
            }
            BuiltInEffectKind::ConvergeMeet => {
                let def = [Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x38E8FF)];
                let pal = pick_palette(custom_palette, &def);
                let p = (t * 0.9).fract();
                let mirror_pos = (pos - 0.5).abs() * 2.0; // 1 at edges, 0 at center
                let wave_pos = 1.0 - p;
                let dist = (mirror_pos - wave_pos).abs();
                let beam = (1.0 - (dist * 5.0).min(1.0)).powf(2.0);
                let flash = if p > 0.88 { (1.0 - mirror_pos * 2.5).max(0.0) } else { 0.0 };
                let base = sample_palette(pal, if pos < 0.5 { 0.0 } else { 1.0 });
                base.scale((beam * 255.0) as u8).lerp(Rgb::WHITE, flash * 0.8)
            }
            BuiltInEffectKind::DivergeSplit => {
                let def = [Rgb::from_hex(0x9D6BFF), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0xFF4D79)];
                let pal = pick_palette(custom_palette, &def);
                let center_dist = (pos - 0.5).abs() * 2.0;
                let ring = ((center_dist * 2.5 - t * 1.4).rem_euclid(1.0) * TAU).sin().max(0.0).powf(2.0);
                sample_palette(pal, center_dist + t * 0.25).scale((ring * 255.0) as u8)
            }
            BuiltInEffectKind::SegmentTrain => {
                let def = [Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0x9D6BFF)];
                let pal = pick_palette(custom_palette, &def);
                let u = (pos * 4.0 - t * 0.8).rem_euclid(4.0);
                let block = u.floor() as usize;
                let frac = u.fract();
                if frac < 0.72 {
                    pal[block % pal.len()]
                } else {
                    Rgb::new(6, 8, 14)
                }
            }
            BuiltInEffectKind::MeteorShower => {
                let def = [Rgb::from_hex(0x2B59FF), Rgb::from_hex(0xE0FCFF)];
                let pal = pick_palette(custom_palette, &def);
                let head = (t * 0.85).fract();
                let dist = (head - pos).rem_euclid(1.0);
                let tail = (1.0 - (dist * 3.8).min(1.0)).powf(2.4);
                let trail_color = pal[0];
                let head_color = if pal.len() > 1 { pal[pal.len() - 1] } else { Rgb::WHITE };
                trail_color.lerp(head_color, tail).scale((tail * 255.0) as u8)
            }
            BuiltInEffectKind::DualMeteor => {
                let def = [Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x00F0FF)];
                let pal = pick_palette(custom_palette, &def);
                let h1 = (t * 0.85).fract();
                let h2 = 1.0 - (t * 0.85).fract();
                let t1 = (1.0 - ((h1 - pos).rem_euclid(1.0) * 4.5).min(1.0)).powf(2.3);
                let t2 = (1.0 - ((pos - h2).rem_euclid(1.0) * 4.5).min(1.0)).powf(2.3);
                let c1 = pal[0].scale((t1 * 255.0) as u8);
                let c2 = pal[pal.len() - 1].scale((t2 * 255.0) as u8);
                Rgb::new(
                    c1.r.saturating_add(c2.r),
                    c1.g.saturating_add(c2.g),
                    c1.b.saturating_add(c2.b),
                )
            }
            BuiltInEffectKind::RunningLights => {
                let def = [Rgb::from_hex(0x38E8FF), Rgb::from_hex(0x7B61FF), Rgb::from_hex(0xFF4D79)];
                let pal = pick_palette(custom_palette, &def);
                let pulse = ((pos * 3.0 - t * 1.4).rem_euclid(1.0) * TAU).sin().max(0.0);
                sample_palette(pal, pos + t * 0.2).scale((35.0 + pulse * 220.0) as u8)
            }
            BuiltInEffectKind::HelixSpiral => {
                let def = [Rgb::from_hex(0x00F5A0), Rgb::from_hex(0xFF007F)];
                let pal = pick_palette(custom_palette, &def);
                let s1 = (0.5 + 0.5 * (pos * TAU * 2.0 - t * 2.6).sin()).powf(3.0);
                let s2 = (0.5 + 0.5 * (pos * TAU * 2.0 - t * 2.6 + std::f32::consts::PI).sin()).powf(3.0);
                let c1 = pal[0].scale((s1 * 255.0) as u8);
                let c2 = pal[pal.len() - 1].scale((s2 * 255.0) as u8);
                Rgb::new(
                    c1.r.saturating_add(c2.r),
                    c1.g.saturating_add(c2.g),
                    c1.b.saturating_add(c2.b),
                )
            }
            BuiltInEffectKind::TwinkleSparkle => {
                let def = [Rgb::from_hex(0x38E8FF), Rgb::from_hex(0xFFFFFF), Rgb::from_hex(0x9D6BFF)];
                let pal = pick_palette(custom_palette, &def);
                let bucket = (t * 2.5 + hash01(i as u32) * 10.0).floor() as u32;
                let frac = (t * 2.5 + hash01(i as u32) * 10.0).fract();
                let active = hash01(i as u32 * 31 + bucket * 17) > 0.72;
                if active {
                    let env = (frac * std::f32::consts::PI).sin().powf(2.0);
                    let c = pal[(i + bucket as usize) % pal.len()];
                    c.scale((env * 255.0) as u8)
                } else {
                    pal[0].scale(18)
                }
            }
            BuiltInEffectKind::ConfettiPop => {
                let def = [
                    Rgb::from_hex(0xFF4D79),
                    Rgb::from_hex(0xFFD166),
                    Rgb::from_hex(0x06D6A0),
                    Rgb::from_hex(0x38E8FF),
                    Rgb::from_hex(0x9D6BFF),
                ];
                let pal = pick_palette(custom_palette, &def);
                let cycle = t * 3.5 + hash01(i as u32 * 13) * 6.0;
                let idx = cycle.floor() as u32;
                let f = cycle.fract();
                let pop = (1.0 - f).powf(3.5);
                if hash01(i as u32 * 97 + idx * 29) > 0.55 {
                    pal[(idx as usize + i) % pal.len()].scale((pop * 255.0) as u8)
                } else {
                    Rgb::new(5, 6, 12)
                }
            }
            BuiltInEffectKind::FireworksBurst => {
                let def = [Rgb::from_hex(0xFFD54F), Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x38E8FF)];
                let pal = pick_palette(custom_palette, &def);
                let burst_idx = (t * 0.85).floor() as u32;
                let f = (t * 0.85).fract();
                let origin = 0.2 + hash01(burst_idx * 41) * 0.6;
                let radius = f * 0.55;
                let dist = (pos - origin).abs();
                let ring = (1.0 - ((dist - radius).abs() * 14.0).min(1.0)).max(0.0);
                let fade = (1.0 - f).powf(1.5);
                let sparkle = 0.65 + 0.35 * hash01(i as u32 * 19 + (t * 20.0) as u32);
                let c = pal[(burst_idx as usize) % pal.len()];
                c.lerp(Rgb::WHITE, (1.0 - f) * 0.5)
                    .scale(((ring * fade * sparkle) * 255.0) as u8)
            }
            BuiltInEffectKind::LightningStorm => {
                let def = [Rgb::from_hex(0x16224A), Rgb::from_hex(0xCFE8FF)];
                let pal = pick_palette(custom_palette, &def);
                let strike_slot = (t * 1.1).floor() as u32;
                let f = (t * 1.1).fract();
                let center = hash01(strike_slot * 73);
                let bolt = ((f < 0.06) || (f > 0.11 && f < 0.16)) && (pos - center).abs() < 0.35;
                if bolt {
                    Rgb::WHITE.lerp(pal[pal.len() - 1], 0.35)
                } else {
                    pal[0].scale(45)
                }
            }
            BuiltInEffectKind::PoliceBeacon => {
                let def = [Rgb::from_hex(0xFF1744), Rgb::from_hex(0x2979FF)];
                let pal = pick_palette(custom_palette, &def);
                let cycle = (t * 2.6).fract();
                let left_half = pos < 0.5;
                let left_flash = left_half && ((cycle < 0.12) || (cycle > 0.2 && cycle < 0.32));
                let right_flash = !left_half && ((cycle > 0.5 && cycle < 0.62) || (cycle > 0.7 && cycle < 0.82));
                if left_flash {
                    pal[0]
                } else if right_flash {
                    pal[pal.len() - 1]
                } else {
                    Rgb::new(4, 5, 10)
                }
            }
            BuiltInEffectKind::StrobeFlash => {
                let def = [Rgb::WHITE, Rgb::from_hex(0x38E8FF)];
                let pal = pick_palette(custom_palette, &def);
                let beat = (t * 6.0).fract();
                if beat < 0.18 {
                    let step = (t * 6.0).floor() as usize;
                    pal[step % pal.len()]
                } else {
                    Rgb::new(6, 7, 14)
                }
            }
            BuiltInEffectKind::HeartbeatPulse => {
                let def = [Rgb::from_hex(0xFF1744), Rgb::from_hex(0xFF4D79)];
                let pal = pick_palette(custom_palette, &def);
                let c = (t * 1.15).fract();
                // Double cardiac lub-dub peak
                let p1 = (-((c - 0.15) * 14.0).powi(2)).exp();
                let p2 = (-((c - 0.34) * 16.0).powi(2)).exp() * 0.78;
                let lvl = (0.12 + (p1 + p2).min(1.0) * 0.88).clamp(0.0, 1.0);
                sample_palette(pal, pos).scale((lvl * 255.0) as u8)
            }
            BuiltInEffectKind::SpectrumBars => {
                let def = [Rgb::from_hex(0x00F5A0), Rgb::from_hex(0xFFD166), Rgb::from_hex(0xFF4D79)];
                let pal = pick_palette(custom_palette, &def);
                let amp = (0.35
                    + 0.35 * (t * 5.2).sin().abs()
                    + 0.30 * (t * 9.7 + 1.1).cos().abs())
                .clamp(0.1, 1.0);
                let center_dist = (pos - 0.5).abs() * 2.0;
                if center_dist <= amp {
                    sample_palette(pal, center_dist)
                } else {
                    Rgb::new(6, 8, 16)
                }
            }
            BuiltInEffectKind::CyberGlitch => {
                let def = [Rgb::from_hex(0x00F0FF), Rgb::from_hex(0xFF007F), Rgb::from_hex(0x7000FF)];
                let pal = pick_palette(custom_palette, &def);
                let tick = (t * 14.0).floor() as u32;
                let seg = (pos * 8.0).floor() as u32;
                let r = hash01(seg * 53 + tick * 19);
                if r > 0.86 {
                    Rgb::WHITE
                } else if r > 0.35 {
                    pal[(seg as usize + tick as usize) % pal.len()]
                } else {
                    Rgb::new(8, 5, 18)
                }
            }
            BuiltInEffectKind::CandleFlame => {
                let def = [Rgb::from_hex(0xFF4500), Rgb::from_hex(0xFFD166)];
                let pal = pick_palette(custom_palette, &def);
                let flicker = (0.65
                    + 0.20 * (t * 7.3 + pos * 11.0).sin()
                    + 0.15 * (t * 13.7 + pos * 23.0).cos())
                .clamp(0.25, 1.0);
                sample_palette(pal, flicker).scale((flicker * 255.0) as u8)
            }
            BuiltInEffectKind::WarmFireplace => {
                let def = [Rgb::from_hex(0x6A0F00), Rgb::from_hex(0xFF7043), Rgb::from_hex(0xFFD54F)];
                let pal = pick_palette(custom_palette, &def);
                let ember = (0.5 + 0.3 * (t * 4.1 + pos * 7.0).sin() + 0.2 * (t * 9.3 - pos * 15.0).cos()).clamp(0.0, 1.0);
                sample_palette(pal, ember)
            }
            BuiltInEffectKind::AuroraBorealis => {
                let def = [
                    Rgb::from_hex(0x0B1D51),
                    Rgb::from_hex(0x00F5A0),
                    Rgb::from_hex(0x00D9F5),
                    Rgb::from_hex(0x8E54E9),
                    Rgb::from_hex(0x0B1D51),
                ];
                let pal = pick_palette(custom_palette, &def);
                let n = 0.5 + 0.3 * (pos * 4.5 - t * 0.9).sin() + 0.2 * (pos * 9.0 + t * 1.4).cos();
                sample_palette(pal, n)
            }
            BuiltInEffectKind::OceanDrift => {
                let def = [
                    Rgb::from_hex(0x031B4E),
                    Rgb::from_hex(0x0077B6),
                    Rgb::from_hex(0x00B4D8),
                    Rgb::from_hex(0x90E0EF),
                ];
                let pal = pick_palette(custom_palette, &def);
                let w = 0.5 + 0.35 * (pos * 5.0 - t * 1.2).sin() + 0.15 * (pos * 11.0 + t * 1.9).cos();
                sample_palette(pal, w)
            }
            BuiltInEffectKind::ForestFireflies => {
                let def = [Rgb::from_hex(0x0B2B1E), Rgb::from_hex(0xFFE066)];
                let pal = pick_palette(custom_palette, &def);
                let spark = ((pos * 17.0 + t * 2.1).sin() * (pos * 29.0 - t * 1.7).cos()).max(0.0).powf(4.0);
                pal[0].lerp(pal[pal.len() - 1], spark)
            }
            BuiltInEffectKind::RainDrops => {
                let def = [Rgb::from_hex(0x0A1931), Rgb::from_hex(0x38E8FF), Rgb::from_hex(0xE1F5FE)];
                let pal = pick_palette(custom_palette, &def);
                let drop = ((pos * 6.0 + t * 2.2).fract() - 0.15).abs();
                let ripple = (1.0 - (drop * 7.0).min(1.0)).powf(2.6);
                pal[0].lerp(pal[pal.len() - 1], ripple)
            }
            BuiltInEffectKind::LavaLamp => {
                let def = [Rgb::from_hex(0x4A0055), Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D)];
                let pal = pick_palette(custom_palette, &def);
                let blob = 0.5 + 0.35 * (pos * 3.0 + t * 0.55).sin() + 0.25 * (pos * 5.5 - t * 0.42).cos();
                sample_palette(pal, blob.clamp(0.0, 1.0))
            }
            BuiltInEffectKind::SunsetGlow => {
                let def = [
                    Rgb::from_hex(0x4A148C),
                    Rgb::from_hex(0xDD2476),
                    Rgb::from_hex(0xFF512F),
                    Rgb::from_hex(0xFFB347),
                ];
                let pal = pick_palette(custom_palette, &def);
                let drift = 0.5 + 0.5 * (pos * 2.2 + t * 0.6).sin();
                sample_palette(pal, drift)
            }
            BuiltInEffectKind::RainbowFlow => {
                if !custom_palette.is_empty() {
                    sample_palette(custom_palette, pos + t * 0.25)
                } else {
                    let hue = (pos * 360.0 + t * 90.0).rem_euclid(360.0);
                    Hsv::new(hue, 0.95, 1.0).to_rgb()
                }
            }
            BuiltInEffectKind::GradientWave => {
                let def = [
                    Rgb::from_hex(0xFF4D79),
                    Rgb::from_hex(0xFFB84D),
                    Rgb::from_hex(0x38E8FF),
                    Rgb::from_hex(0xFF4D79),
                ];
                let pal = pick_palette(custom_palette, &def);
                let wave = 0.5 + 0.5 * ((pos * TAU * 1.2) - t * 2.2).sin();
                sample_palette(pal, wave)
            }
            BuiltInEffectKind::BreathingPulse => {
                let breath = (0.5 - 0.5 * (t * 1.8).cos()).powf(1.4);
                let base = if !custom_palette.is_empty() {
                    sample_palette(custom_palette, (t * 0.12).fract())
                } else {
                    let hue = (220.0 + (t * 12.0).sin() * 40.0).rem_euclid(360.0);
                    Hsv::new(hue, 0.72, 1.0).to_rgb()
                };
                base.scale(((0.12 + 0.88 * breath) * 255.0) as u8)
            }
            BuiltInEffectKind::ColorJump7 => {
                let def = [
                    Rgb::from_hex(0xFF1744),
                    Rgb::from_hex(0xFF9100),
                    Rgb::from_hex(0xFFD600),
                    Rgb::from_hex(0x00E676),
                    Rgb::from_hex(0x00E5FF),
                    Rgb::from_hex(0x2979FF),
                    Rgb::from_hex(0xD500F9),
                ];
                let pal = pick_palette(custom_palette, &def);
                let step = (t * 1.6).floor() as usize;
                pal[step % pal.len()]
            }
            BuiltInEffectKind::NeonCyberpunk => {
                let def = [
                    Rgb::from_hex(0xFF007F),
                    Rgb::from_hex(0x7000FF),
                    Rgb::from_hex(0x00F0FF),
                    Rgb::from_hex(0xFF007F),
                ];
                let pal = pick_palette(custom_palette, &def);
                let scan = 0.5 + 0.5 * ((pos * 6.0 - t * 2.8).sin());
                sample_palette(pal, pos * 0.7 + t * 0.35).scale((120.0 + scan * 135.0) as u8)
            }
            BuiltInEffectKind::PlasmaField => {
                let v = (pos * 8.0 + t * 2.0).sin()
                    + (pos * 5.0 - t * 1.5).cos()
                    + ((pos * 12.0 + t * 3.0).sin()) * 0.5;
                if !custom_palette.is_empty() {
                    sample_palette(custom_palette, (v * 0.25 + 0.5).rem_euclid(1.0))
                } else {
                    let hue = ((v * 65.0) + 210.0).rem_euclid(360.0);
                    Hsv::new(hue, 0.9, 1.0).to_rgb()
                }
            }
            BuiltInEffectKind::PrismSparkle => {
                let def = [
                    Rgb::from_hex(0xFF4D79),
                    Rgb::from_hex(0xFFB84D),
                    Rgb::from_hex(0x38E8FF),
                    Rgb::from_hex(0xFF4D79),
                ];
                let pal = pick_palette(custom_palette, &def);
                let base = sample_palette(pal, pos * 0.9 + t * 0.28);
                let glint = ((pos * 23.0 - t * 5.2).sin()).max(0.0).powf(8.0);
                base.lerp(Rgb::WHITE, glint * 0.75)
            }
        };

        let scaled = raw.scale(brightness);
        let final_px = match gamma {
            Some(g) => g.apply(scaled),
            None => scaled,
        };
        pixels.push(final_px);
    }

    PixelBuffer { pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_34_effects_with_unique_ids() {
        let catalog = built_in_catalog();
        assert_eq!(catalog.len(), 34);
        let mut ids: Vec<_> = catalog.iter().map(|e| e.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 34);
    }

    #[test]
    fn custom_palette_recolors_any_effect() {
        let green = Rgb::new(0, 255, 0);
        let frame = render_built_in(
            BuiltInEffectKind::ColorJump7,
            10,
            0.0,
            1.0,
            255,
            EffectDirection::Forward,
            &[green],
            None,
        );
        assert_eq!(frame.pixels[0], green);
    }

    #[test]
    fn rainbow_flow_animates_smoothly_over_time() {
        let f1 = render_built_in(
            BuiltInEffectKind::RainbowFlow,
            30,
            0.0,
            1.0,
            255,
            EffectDirection::Forward,
            &[],
            None,
        );
        let f2 = render_built_in(
            BuiltInEffectKind::RainbowFlow,
            30,
            0.5,
            1.0,
            255,
            EffectDirection::Forward,
            &[],
            None,
        );
        assert_eq!(f1.len(), 30);
        assert_ne!(f1.pixels, f2.pixels);
    }

    #[test]
    fn gamma_correction_preserves_black_and_dims_midtones() {
        let gamma = GammaTable::new(2.2);
        let linear = render_built_in(
            BuiltInEffectKind::BreathingPulse,
            10,
            0.5,
            1.0,
            128,
            EffectDirection::Forward,
            &[Rgb::new(200, 100, 100)],
            None,
        );
        let corrected = render_built_in(
            BuiltInEffectKind::BreathingPulse,
            10,
            0.5,
            1.0,
            128,
            EffectDirection::Forward,
            &[Rgb::new(200, 100, 100)],
            Some(&gamma),
        );
        assert!(corrected.pixels[0].r <= linear.pixels[0].r);
        assert_eq!(gamma.apply(Rgb::BLACK), Rgb::BLACK);
    }
}
