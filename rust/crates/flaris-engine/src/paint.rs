use flaris_core::{PixelBuffer, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaintTool {
    Brush,
    Eraser,
}

/// Interactive Pixel / Segment Paint canvas with brush, eraser, gradient fill, mirror symmetry, and undo.
#[derive(Debug, Clone)]
pub struct PaintCanvas {
    buffer: PixelBuffer,
    history: Vec<PixelBuffer>,
    pub mirror: bool,
    pub brush_radius: usize,
}

impl PaintCanvas {
    pub fn new(pixel_count: usize) -> Self {
        let mut buffer = PixelBuffer::new(pixel_count, Rgb::BLACK);
        buffer.fill_gradient(Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x38E8FF));
        Self {
            buffer,
            history: Vec::new(),
            mirror: false,
            brush_radius: 1,
        }
    }

    pub fn pixels(&self) -> &[Rgb] {
        &self.buffer.pixels
    }

    pub fn buffer(&self) -> &PixelBuffer {
        &self.buffer
    }

    fn push_undo(&mut self) {
        if self.history.len() >= 32 {
            self.history.remove(0);
        }
        self.history.push(self.buffer.clone());
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.buffer = prev;
            true
        } else {
            false
        }
    }

    pub fn apply_stroke(&mut self, index: usize, color: Rgb, tool: PaintTool) {
        let len = self.buffer.len();
        if index >= len {
            return;
        }
        self.push_undo();
        let target_color = match tool {
            PaintTool::Brush => color,
            PaintTool::Eraser => Rgb::BLACK,
        };
        let radius = self.brush_radius.saturating_sub(1);
        let start = index.saturating_sub(radius);
        let end = (index + radius).min(len - 1);
        for i in start..=end {
            self.buffer.pixels[i] = target_color;
            if self.mirror {
                let mirrored = len - 1 - i;
                self.buffer.pixels[mirrored] = target_color;
            }
        }
    }

    pub fn fill_solid(&mut self, color: Rgb) {
        self.push_undo();
        self.buffer.fill(color);
    }

    pub fn fill_gradient(&mut self, start: Rgb, end: Rgb) {
        self.push_undo();
        self.buffer.fill_gradient(start, end);
    }

    pub fn clear(&mut self) {
        self.fill_solid(Rgb::BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_brush_paints_both_ends_and_undo_restores() {
        let mut canvas = PaintCanvas::new(10);
        canvas.clear();
        canvas.mirror = true;
        canvas.brush_radius = 1;
        canvas.apply_stroke(1, Rgb::new(255, 0, 128), PaintTool::Brush);
        assert_eq!(canvas.pixels()[1], Rgb::new(255, 0, 128));
        assert_eq!(canvas.pixels()[8], Rgb::new(255, 0, 128));
        assert!(canvas.undo());
        assert_eq!(canvas.pixels()[1], Rgb::BLACK);
    }
}
