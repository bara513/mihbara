use eframe::egui::{self, Color32};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Theme { pub ribbon: [u8; 3], pub accent: [u8; 3], pub workspace: [u8; 3], pub paper: [u8; 3] }

pub const PRESETS: [(&str, Theme); 3] = [
    ("Light", Theme { ribbon: [240, 242, 245], accent: [30, 90, 180], workspace: [200, 205, 214], paper: [255; 3] }),
    ("Dark", Theme { ribbon: [32, 33, 36], accent: [138, 180, 248], workspace: [18, 18, 20], paper: [44, 45, 49] }),
    ("Classic", Theme { ribbon: [191, 219, 255], accent: [255, 200, 90], workspace: [141, 168, 207], paper: [255; 3] }),
];
impl Default for Theme { fn default() -> Self { PRESETS[0].1 } }

fn luminance(c: [u8; 3]) -> f32 {
    let f = |v: u8| { let v = v as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
/// Black or white, whichever reads better on `bg` (always at least 4.5:1).
pub fn ink(bg: [u8; 3]) -> [u8; 3] { if luminance(bg) > 0.179 { [0; 3] } else { [255; 3] } }
pub fn rgb(c: [u8; 3]) -> Color32 { Color32::from_rgb(c[0], c[1], c[2]) }

impl Theme {
    pub fn apply(&self, ctx: &egui::Context) {
        let text = ink(self.ribbon);
        let mut v = if text == [0; 3] { egui::Visuals::light() } else { egui::Visuals::dark() };
        // buttons move away from the text color, so contrast only goes up
        let shade = |k: f32| rgb(self.ribbon.map(|c| (c as f32 + ((255 - text[0]) as f32 - c as f32) * k) as u8));
        v.panel_fill = rgb(self.ribbon);
        v.window_fill = rgb(self.ribbon);
        v.extreme_bg_color = shade(0.8);
        for (w, k) in [(&mut v.widgets.noninteractive, 0.0), (&mut v.widgets.inactive, 0.5),
                       (&mut v.widgets.hovered, 0.8), (&mut v.widgets.active, 1.0), (&mut v.widgets.open, 0.8)] {
            w.bg_fill = shade(k);
            w.weak_bg_fill = shade(k);
            w.fg_stroke.color = rgb(text);
        }
        v.selection.bg_fill = rgb(self.accent);
        v.selection.stroke.color = rgb(ink(self.accent));
        ctx.set_visuals(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ink_is_always_readable() {
        for v in 0..=255u8 {
            let bg = [v, v, v];
            let (a, b) = (luminance(bg), luminance(ink(bg)));
            assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
        }
    }
}
