//! Built-in keyboard: works on Android, where the system keyboard cannot type into the page.
use crate::widgets::{Previews, text_texture};
use cosmic_text::{FontSystem, SwashCache};
use eframe::egui::{self, Ui, vec2};

pub enum Key { Text(&'static str), Backspace, Enter, Language }

const ARABIC: [&str; 4] = ["١ ٢ ٣ ٤ ٥ ٦ ٧ ٨ ٩ ٠", "ض ص ث ق ف غ ع ه خ ح ج د", "ش س ي ب ل ا ت ن م ك ط ذ", "ئ ء ؤ ر ى ة و ز ظ أ إ آ ، ؟ ."];
const ENGLISH: [&str; 4] = ["1 2 3 4 5 6 7 8 9 0", "q w e r t y u i o p", "a s d f g h j k l", "z x c v b n m , . ?"];

pub fn show(ui: &mut Ui, arabic: bool, fonts: &mut FontSystem, cache: &mut SwashCache, store: &mut Previews) -> Option<Key> {
    let mut pressed = None;
    let width = ui.available_width();
    for row in if arabic { ARABIC } else { ENGLISH } {
        let keys: Vec<&'static str> = row.split(' ').collect();
        let w = (width / keys.len() as f32 - 6.0).clamp(16.0, 56.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.spacing_mut().button_padding = vec2(1.0, 1.0);
            for k in keys {
                let t = text_texture(ui, k, (24, 24), fonts, cache, store);
                let button = egui::Button::image((t.id(), t.size_vec2())).min_size(vec2(w, 34.0));
                if ui.add(button).clicked() { pressed = Some(Key::Text(k)); }
            }
        });
    }
    ui.horizontal(|ui| {
        let size = vec2(width / 5.0, 34.0);
        if ui.add_sized(size, egui::Button::new(if arabic { "English" } else { "Arabic" })).clicked() { pressed = Some(Key::Language); }
        if ui.add_sized(vec2(width / 3.0, 34.0), egui::Button::new("Space")).clicked() { pressed = Some(Key::Text(" ")); }
        if ui.add_sized(size, egui::Button::new("Delete")).clicked() { pressed = Some(Key::Backspace); }
        if ui.add_sized(size, egui::Button::new("Enter")).clicked() { pressed = Some(Key::Enter); }
    });
    pressed
}
