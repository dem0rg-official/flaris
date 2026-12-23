use serde::{Deserialize, Serialize};

/// 8-bit sRGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255 };

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        }
    }

    pub fn to_hex(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Linear interpolation between two colors (`t` clamped to `0.0..=1.0`).
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let lerp_u8 = |a: u8, b: u8| -> u8 {
            (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
        };
        Self {
            r: lerp_u8(self.r, other.r),
            g: lerp_u8(self.g, other.g),
            b: lerp_u8(self.b, other.b),
        }
    }

    /// Scale color by brightness `0..=255`.
    pub fn scale(self, factor: u8) -> Self {
        let f = factor as u16;
        Self {
            r: ((self.r as u16 * f) / 255) as u8,
            g: ((self.g as u16 * f) / 255) as u8,
            b: ((self.b as u16 * f) / 255) as u8,
        }
    }

    pub fn to_hsv(self) -> Hsv {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let h = if delta < 1e-6 {
            0.0
        } else if (max - r).abs() < 1e-6 {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if (max - g).abs() < 1e-6 {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };

        let s = if max < 1e-6 { 0.0 } else { delta / max };
        Hsv { h, s, v: max }
    }
}

/// HSV color (`h`: 0..360, `s`: 0..=1, `v`: 0..=1).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Hsv {
    pub fn new(h: f32, s: f32, v: f32) -> Self {
        Self {
            h: h.rem_euclid(360.0),
            s: s.clamp(0.0, 1.0),
            v: v.clamp(0.0, 1.0),
        }
    }

    pub fn to_rgb(self) -> Rgb {
        let h = self.h.rem_euclid(360.0);
        let s = self.s.clamp(0.0, 1.0);
        let v = self.v.clamp(0.0, 1.0);

        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r1, g1, b1) = match h {
            h if h < 60.0 => (c, x, 0.0),
            h if h < 120.0 => (x, c, 0.0),
            h if h < 180.0 => (0.0, c, x),
            h if h < 240.0 => (0.0, x, c),
            h if h < 300.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };

        Rgb {
            r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }
}

/// Correlated Color Temperature in Kelvin (typically 2700K..6500K).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cct {
    pub kelvin: u16,
    pub brightness: u8,
}

impl Cct {
    pub const MIN_KELVIN: u16 = 2700;
    pub const MAX_KELVIN: u16 = 6500;

    pub fn new(kelvin: u16, brightness: u8) -> Self {
        Self {
            kelvin: kelvin.clamp(Self::MIN_KELVIN, Self::MAX_KELVIN),
            brightness,
        }
    }

    /// Converts CCT into warm/cool white channel levels `(warm, cool)` in `0..=255`.
    pub fn to_warm_cool(self) -> (u8, u8) {
        let ratio = (self.kelvin - Self::MIN_KELVIN) as f32
            / (Self::MAX_KELVIN - Self::MIN_KELVIN) as f32;
        let scale = self.brightness as f32 / 255.0;
        let cool = (ratio * 255.0 * scale).round().clamp(0.0, 255.0) as u8;
        let warm = ((1.0 - ratio) * 255.0 * scale).round().clamp(0.0, 255.0) as u8;
        (warm, cool)
    }

    /// Approximate RGB representation for visualizers and RGB-only strips.
    pub fn to_rgb(self) -> Rgb {
        let ratio = (self.kelvin - Self::MIN_KELVIN) as f32
            / (Self::MAX_KELVIN - Self::MIN_KELVIN) as f32;
        let warm_rgb = Rgb::new(255, 174, 102);
        let cool_rgb = Rgb::new(214, 236, 255);
        warm_rgb.lerp(cool_rgb, ratio).scale(self.brightness)
    }
}

/// Precomputed perceptual gamma lookup table for smooth low-end LED dimming.
#[derive(Debug, Clone)]
pub struct GammaTable {
    gamma: f32,
    lut: [u8; 256],
}

impl GammaTable {
    pub fn new(gamma: f32) -> Self {
        let gamma = gamma.clamp(1.0, 3.5);
        let mut lut = [0u8; 256];
        for (i, slot) in lut.iter_mut().enumerate() {
            if i == 0 {
                *slot = 0;
            } else {
                let normalized = i as f32 / 255.0;
                let corrected = (normalized.powf(gamma) * 255.0).round() as u8;
                // Keep non-zero inputs at least 1 so dim colors don't abruptly snap off.
                *slot = corrected.max(1);
            }
        }
        Self { gamma, lut }
    }

    pub fn gamma(&self) -> f32 {
        self.gamma
    }

    #[inline]
    pub fn map_u8(&self, v: u8) -> u8 {
        self.lut[v as usize]
    }

    #[inline]
    pub fn apply(&self, color: Rgb) -> Rgb {
        Rgb {
            r: self.lut[color.r as usize],
            g: self.lut[color.g as usize],
            b: self.lut[color.b as usize],
        }
    }
}

impl Default for GammaTable {
    fn default() -> Self {
        Self::new(2.2)
    }
}

/// Addressable pixel buffer representing a physical or virtual LED strip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelBuffer {
    pub pixels: Vec<Rgb>,
}

impl PixelBuffer {
    pub fn new(len: usize, fill: Rgb) -> Self {
        Self {
            pixels: vec![fill; len.max(1)],
        }
    }

    pub fn len(&self) -> usize {
        self.pixels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    pub fn fill(&mut self, color: Rgb) {
        self.pixels.fill(color);
    }

    pub fn fill_gradient(&mut self, start: Rgb, end: Rgb) {
        let n = self.pixels.len();
        if n <= 1 {
            if let Some(p) = self.pixels.first_mut() {
                *p = start;
            }
            return;
        }
        for (i, px) in self.pixels.iter_mut().enumerate() {
            let t = i as f32 / (n - 1) as f32;
            *px = start.lerp(end, t);
        }
    }

    /// Computes average RGB for single-zone strips (e.g., ELK-BLEDOM).
    pub fn average_color(&self) -> Rgb {
        if self.pixels.is_empty() {
            return Rgb::BLACK;
        }
        let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
        for p in &self.pixels {
            r += p.r as u32;
            g += p.g as u32;
            b += p.b as u32;
        }
        let n = self.pixels.len() as u32;
        Rgb::new((r / n) as u8, (g / n) as u8, (b / n) as u8)
    }

    /// Resamples the buffer to a target LED count using linear interpolation.
    pub fn resample(&self, target_len: usize) -> PixelBuffer {
        let target_len = target_len.max(1);
        if self.pixels.len() == target_len {
            return self.clone();
        }
        if self.pixels.len() <= 1 {
            return PixelBuffer::new(
                target_len,
                self.pixels.first().copied().unwrap_or(Rgb::BLACK),
            );
        }
        let mut out = Vec::with_capacity(target_len);
        let src_last = (self.pixels.len() - 1) as f32;
        let dst_last = (target_len - 1).max(1) as f32;
        for i in 0..target_len {
            let pos = (i as f32 / dst_last) * src_last;
            let idx = pos.floor() as usize;
            let next = (idx + 1).min(self.pixels.len() - 1);
            let frac = pos - idx as f32;
            out.push(self.pixels[idx].lerp(self.pixels[next], frac));
        }
        PixelBuffer { pixels: out }
    }
}
