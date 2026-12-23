use flaris_core::{
    Cct, CustomScene, EffectDirection, GammaTable, PixelBuffer, PlaybackMode, Rgb, SceneKeyframe,
};

use crate::render_built_in;

fn sample_keyframe(kf: &SceneKeyframe, u: f32) -> Rgb {
    if kf.colors.is_empty() {
        return Rgb::BLACK;
    }
    if kf.colors.len() == 1 {
        return kf.colors[0];
    }
    let scaled = u.clamp(0.0, 1.0) * (kf.colors.len() - 1) as f32;
    let idx = scaled.floor() as usize;
    let next = (idx + 1).min(kf.colors.len() - 1);
    kf.colors[idx].lerp(kf.colors[next], scaled - idx as f32)
}

/// Renders a user-authored keyframe scene smoothly at `time_secs`.
pub fn render_custom_scene(
    scene: &CustomScene,
    count: usize,
    time_secs: f32,
    gamma: Option<&GammaTable>,
) -> PixelBuffer {
    let count = count.max(1);
    if scene.keyframes.is_empty() {
        return PixelBuffer::new(count, Rgb::BLACK);
    }

    let mut sorted = scene.keyframes.clone();
    sorted.sort_by(|a, b| a.position.total_cmp(&b.position));

    let phase = (time_secs * scene.speed.clamp(0.05, 5.0) * 0.25).rem_euclid(1.0);

    // Find surrounding keyframes (wrap-around for seamless looping)
    let (kf_a, kf_b, local_t) = if sorted.len() == 1 {
        (&sorted[0], &sorted[0], 0.0)
    } else {
        let mut pair = (0usize, 0usize, 0.0f32);
        let mut found = false;
        for w in 0..sorted.len() {
            let next = (w + 1) % sorted.len();
            let p0 = sorted[w].position;
            let p1 = if next == 0 {
                sorted[0].position + 1.0
            } else {
                sorted[next].position
            };
            let adj_phase = if phase < sorted[0].position {
                phase + 1.0
            } else {
                phase
            };
            if adj_phase >= p0 && adj_phase <= p1 {
                let span = (p1 - p0).max(1e-4);
                pair = (w, next, ((adj_phase - p0) / span).clamp(0.0, 1.0));
                found = true;
                break;
            }
        }
        if !found {
            pair = (sorted.len() - 1, 0, 0.0);
        }
        (&sorted[pair.0], &sorted[pair.1], pair.2)
    };

    let mut pixels = Vec::with_capacity(count);
    for i in 0..count {
        let raw_u = if count <= 1 {
            0.0
        } else {
            i as f32 / (count - 1) as f32
        };
        let u = match scene.direction {
            EffectDirection::Forward => raw_u,
            EffectDirection::Reverse => 1.0 - raw_u,
            EffectDirection::CenterOut => (raw_u - 0.5).abs() * 2.0,
            EffectDirection::PingPong => (raw_u - (phase * 2.0 - 1.0).abs()).abs(),
        };
        let c0 = sample_keyframe(kf_a, u);
        let c1 = sample_keyframe(kf_b, u);
        let blended = c0.lerp(c1, local_t);
        let kf_bright = kf_a.brightness + (kf_b.brightness - kf_a.brightness) * local_t;
        let combined_bright = ((scene.brightness as f32) * kf_bright.clamp(0.0, 1.0)).round() as u8;
        let scaled = blended.scale(combined_bright);
        pixels.push(match gamma {
            Some(g) => g.apply(scaled),
            None => scaled,
        });
    }

    PixelBuffer { pixels }
}

/// Unified frame evaluator for any `PlaybackMode`.
pub fn render_playback_mode(
    mode: &PlaybackMode,
    count: usize,
    time_secs: f32,
    brightness: u8,
    gamma: Option<&GammaTable>,
) -> PixelBuffer {
    let count = count.max(1);
    match mode {
        PlaybackMode::Solid(rgb) => {
            let c = rgb.scale(brightness);
            let final_c = gamma.map_or(c, |g| g.apply(c));
            PixelBuffer::new(count, final_c)
        }
        PlaybackMode::Cct { kelvin } => {
            let c = Cct::new(*kelvin, brightness).to_rgb();
            let final_c = gamma.map_or(c, |g| g.apply(c));
            PixelBuffer::new(count, final_c)
        }
        PlaybackMode::Painted(raw) => {
            let resampled = PixelBuffer {
                pixels: raw.clone(),
            }
            .resample(count);
            let pixels = resampled
                .pixels
                .into_iter()
                .map(|p| {
                    let s = p.scale(brightness);
                    gamma.map_or(s, |g| g.apply(s))
                })
                .collect();
            PixelBuffer { pixels }
        }
        PlaybackMode::BuiltIn {
            kind,
            speed,
            direction,
            custom_palette,
        } => render_built_in(
            *kind,
            count,
            time_secs,
            *speed,
            brightness,
            *direction,
            custom_palette,
            gamma,
        ),
        PlaybackMode::CustomScene(scene) => render_custom_scene(scene, count, time_secs, gamma),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flaris_core::EffectMood;

    #[test]
    fn custom_scene_interpolates_between_keyframes() {
        let scene = CustomScene {
            id: "s1".into(),
            name: "Dawn".into(),
            mood: EffectMood::Calm,
            speed: 1.0,
            brightness: 255,
            direction: EffectDirection::Forward,
            keyframes: vec![
                SceneKeyframe {
                    position: 0.0,
                    colors: vec![Rgb::new(0, 0, 0)],
                    brightness: 1.0,
                },
                SceneKeyframe {
                    position: 0.5,
                    colors: vec![Rgb::new(200, 100, 50)],
                    brightness: 1.0,
                },
            ],
        };
        // At time = 1.0, phase = 0.25 -> halfway between 0.0 and 0.5
        let mid = render_custom_scene(&scene, 5, 1.0, None);
        assert_eq!(mid.pixels[0], Rgb::new(100, 50, 25));
    }
}
