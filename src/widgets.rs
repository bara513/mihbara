//! Ribbon icons drawn with shapes, so no third-party artwork is needed.
use crate::{document::Align, objects::is_arabic};
use cosmic_text::{Attrs, Buffer, Color, FontSystem, Metrics, Shaping, SwashCache};
use eframe::egui::{self, Color32, Response, Sense, Stroke, Ui, pos2, vec2};
use std::collections::HashMap;

fn tile(ui: &mut Ui, size: egui::Vec2, selected: bool) -> (egui::Rect, Response, Color32) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let v = ui.style().interact_selectable(&resp, selected);
    ui.painter().rect_filled(rect, 3.0, v.weak_bg_fill);
    (rect, resp, v.fg_stroke.color)
}

pub fn align_button(ui: &mut Ui, align: Align, selected: bool) -> Response {
    let (r, resp, ink) = tile(ui, vec2(26.0, 22.0), selected);
    for i in 0..4 {
        let w: f32 = if i % 2 == 0 || align == Align::Justify { 16.0 } else { 10.0 };
        let x = match align {
            Align::Right => r.right() - 5.0 - w,
            Align::Center => r.center().x - w / 2.0,
            _ => r.left() + 5.0,
        };
        let y = r.top() + 5.0 + i as f32 * 4.0;
        ui.painter().line_segment([pos2(x, y), pos2(x + w, y)], Stroke::new(1.5_f32, ink));
    }
    if align == Align::Auto {
        ui.painter().text(r.right_bottom(), egui::Align2::RIGHT_BOTTOM, "A", egui::FontId::proportional(9.0), ink);
    }
    resp.on_hover_text(match align {
        Align::Auto => "Automatic (follows the language)", Align::Left => "Left", Align::Center => "Center",
        Align::Right => "Right", Align::Justify => "Justify",
    })
}

/// Large clipboard button, icon above its label.
pub fn paste_button(ui: &mut Ui) -> Response {
    let (r, resp, ink) = tile(ui, vec2(46.0, 52.0), false);
    let p = ui.painter();
    let board = egui::Rect::from_center_size(r.center() - vec2(0.0, 8.0), vec2(22.0, 28.0));
    p.rect_filled(board, 2.0, Color32::from_rgb(222, 170, 80));
    p.rect_filled(board.shrink(4.0), 0.0, Color32::WHITE);
    p.rect_filled(egui::Rect::from_center_size(board.center_top(), vec2(10.0, 5.0)), 1.0, Color32::GRAY);
    p.text(r.center_bottom(), egui::Align2::CENTER_BOTTOM, "Paste", egui::FontId::proportional(11.0), ink);
    resp
}

/// Style gallery entry: a sample above the style name.
pub fn style_tile(ui: &mut Ui, name: &str, sample: f32, selected: bool) -> Response {
    let (r, resp, ink) = tile(ui, vec2(64.0, 46.0), selected);
    ui.painter().text(r.center() - vec2(0.0, 7.0), egui::Align2::CENTER_CENTER, "AaBb", egui::FontId::proportional(sample), ink);
    ui.painter().text(r.center_bottom(), egui::Align2::CENTER_BOTTOM, name, egui::FontId::proportional(10.0), ink);
    resp
}

pub type Previews = HashMap<String, egui::TextureHandle>;

/// egui cannot join Arabic letters, so show the shaped text under the input field.
pub fn arabic_preview(ui: &mut Ui, text: &str, fonts: &mut FontSystem, cache: &mut SwashCache, store: &mut Previews) {
    if !is_arabic(text) { return; }
    let texture = text_texture(ui, text, (220, 24), fonts, cache, store);
    ui.image((texture.id(), texture.size_vec2()));
}

/// Shaped, centred text as a texture; egui's own fonts have no Arabic.
pub fn text_texture(ui: &Ui, text: &str, (w, h): (usize, usize), fonts: &mut FontSystem, cache: &mut SwashCache,
                    store: &mut Previews) -> egui::TextureHandle {
    let ink = ui.visuals().text_color();
    let key = format!("{ink:?}{w}{text}");
    if store.len() > 200 { store.clear(); }
    store.entry(key).or_insert_with(|| {
        let mut b = Buffer::new(fonts, Metrics::new(16.0, 22.0));
        b.set_size(fonts, Some(w as f32), None);
        b.set_text(fonts, text, &Attrs::new(), Shaping::Advanced);
        b.shape_until_scroll(fonts, false);
        let line = b.layout_runs().next().map_or(0.0, |r| r.line_w);
        let rtl = b.layout_runs().next().is_some_and(|r| r.rtl);
        // narrow key caps are centred; input previews keep their natural side
        let shift = if w < 40 { ((w as f32 - line) / 2.0) as i32 * if rtl { -1 } else { 1 } } else { 0 };
        let mut px = vec![Color32::TRANSPARENT; w * h];
        b.draw(fonts, cache, Color::rgb(ink.r(), ink.g(), ink.b()), |x, y, _, _, c| {
            let x = x + shift;
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                let i = y as usize * w + x as usize;
                px[i] = px[i].blend(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), c.a()));
            }
        });
        ui.ctx().load_texture("text", egui::ColorImage::new([w, h], px), egui::TextureOptions::LINEAR)
    }).clone()
}
