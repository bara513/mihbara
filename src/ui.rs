use crate::{osk, widgets, export, io, objects, document::Object, commands::{Command, Session}, document::{self, Align, List, Style}, theme::{self, Theme, ink, rgb}};
use cosmic_text::{Attrs, Buffer, Color, Cursor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight};
use eframe::egui::{self, Color32, Event, Key, Pos2, Rect, Vec2, pos2, vec2};

const PT: f32 = 96.0 / 72.0;
const INDENT: f32 = 32.0;

/// One laid-out paragraph, in texture pixels.
struct Block { buffer: Buffer, start: usize, len: usize, first: usize, count: usize, left: f32, rtl: bool }
#[derive(Clone, Copy)]
struct Line { block: usize, top: f32, height: f32, page: usize, y: f32 }
const GAP: f32 = 24.0;
impl Block {
    fn byte(&self, text: &ropey::Rope, pos: usize) -> usize {
        text.slice(self.start..pos.clamp(self.start, self.start + self.len)).len_bytes()
    }
}
const TABS: [&str; 6] = ["Home", "Insert", "Page Layout", "References", "Review", "View"];

pub struct App {
    s: Session,
    fonts: FontSystem,
    cache: SwashCache,
    blocks: Vec<Block>,
    families: Vec<String>,
    pages: Vec<egui::TextureHandle>,
    lines: Vec<Line>,
    drawn: (u64, f32, [u8; 3]),
    theme: Theme,
    find: Option<(String, String)>,
    editor: Option<egui::Id>,
    seen: usize,
    export: Option<bool>,
    images: objects::Images,
    previews: widgets::Previews,
    /// On-screen keyboard: None when hidden, otherwise true for Arabic.
    osk: Option<bool>,
    table_size: (usize, usize),
    table: Option<(usize, Vec<String>)>,
    capture: Option<(usize, usize, Vec<Vec<Color32>>)>,
    tab: usize,
    zoom: f32,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let theme = cc.storage.and_then(|s| eframe::get_value(s, "theme")).unwrap_or_default();
        #[allow(unused_mut)]
        let mut fonts = FontSystem::new();
        #[cfg(target_os = "android")]
        fonts.db_mut().load_fonts_dir("/system/fonts");
        let mut families: Vec<String> = fonts.db().faces()
            .filter_map(|f| f.families.first().map(|n| n.0.clone())).collect();
        families.sort();
        families.dedup();
        // unsaved work from the last run
        let mut s = Session::default();
        let recovery = cc.storage.and_then(|st| st.get_string("recovery"));
        if let Some(mut doc) = recovery.and_then(|json| document::Document::from_json(&json).ok()) {
            doc.modified = true;
            s.doc = doc;
            s.error = Some("Recovered unsaved work. Use Save to keep it.".into());
        }
        Self { s, fonts, families, cache: SwashCache::new(), blocks: vec![],
               pages: vec![], lines: vec![], drawn: (u64::MAX, 0.0, [0; 3]), theme, find: None, editor: None, seen: 0, export: None, capture: None, images: Default::default(), previews: Default::default(), osk: cfg!(target_os = "android").then_some(true), table_size: (2, 3), table: None, tab: 0, zoom: 1.0 }
    }

    fn layout(&mut self, ctx: &egui::Context) {
        let (paper, margin) = (vec2(self.s.doc.setup.size().0, self.s.doc.setup.size().1), self.s.doc.setup.margin);
        let scale = self.zoom * ctx.pixels_per_point();
        let key = (self.s.doc.revision, scale, self.theme.paper);
        if self.drawn == key { return; }
        self.drawn = key;
        let auto = ink(self.theme.paper);
        let doc = &self.s.doc;
        let full = (paper.x - 2.0 * margin) * scale;
        self.blocks.clear();
        let (mut start, mut number) = (0, 0);
        for (i, para) in doc.paras.iter().enumerate() {
            let line = doc.text.line(i).to_string();
            let line = line.strip_suffix('\n').unwrap_or(&line);
            let len = line.chars().count();
            let indent = if para.list == List::None { 0.0 } else { INDENT * scale };
            number = if para.list == List::Number { number + 1 } else { 0 };
            let attrs = |s: &'_ Style| {
                let size = s.size * PT * scale;
                let mut a = Attrs::new()
                    .metrics(Metrics::new(size, size * 1.25 * para.spacing))
                    .color({ let c = if s.color == [20; 3] { auto } else { s.color }; Color::rgb(c[0], c[1], c[2]) })
                    .weight(if s.bold { Weight::BOLD } else { Weight::NORMAL })
                    .style(if s.italic { cosmic_text::Style::Italic } else { cosmic_text::Style::Normal });
                if let Some(f) = &s.font {
                    // borrow the name from the document, not the temporary argument
                    if let Some(name) = self.families.iter().find(|n| n.as_str() == &**f) {
                        a = a.family(Family::Name(name));
                    }
                }
                a
            };
            // one span per run of equal style; a zero-width space gives empty lines a caret
            let mut spans = vec![];
            let (mut from, mut chars) = (0, 0);
            for (byte, _) in line.char_indices() {
                if chars > 0 && doc.styles[start + chars] != doc.styles[start + chars - 1] {
                    spans.push((&line[from..byte], attrs(&doc.styles[start + chars - 1])));
                    from = byte;
                }
                chars += 1;
            }
            let last = if len > 0 { &doc.styles[start + len - 1] } else { &doc.typing };
            spans.push((&line[from..], attrs(last)));
            spans.push(("\u{200B}", attrs(last)));
            let align = match para.align {
                Align::Auto => None,
                Align::Left => Some(cosmic_text::Align::Left),
                Align::Center => Some(cosmic_text::Align::Center),
                Align::Right => Some(cosmic_text::Align::Right),
                Align::Justify => Some(cosmic_text::Align::Justified),
            };
            let base = attrs(last);
            let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(16.0 * scale, 20.0 * scale));
            buffer.set_size(&mut self.fonts, Some(full - indent), None);
            buffer.set_rich_text(&mut self.fonts, spans, &base, Shaping::Advanced, align);
            buffer.shape_until_scroll(&mut self.fonts, false);
            let rtl = buffer.layout_runs().next().is_some_and(|r| r.rtl);
            let left = if rtl { 0.0 } else { indent };
            self.blocks.push(Block { buffer, start, len, first: 0, count: 0, left, rtl });
            start += len + 1;
        }

        let full = full.ceil() as usize;
        let page_h = (paper.y - 2.0 * margin) * scale;
        let mut raw = vec![];
        let mut rasters = vec![];
        for (i, b) in self.blocks.iter_mut().enumerate() {
            b.first = raw.len();
            let object = self.s.doc.paras[i].object.and_then(|id| self.s.doc.objects.get(id));
            if let Some(o) = object {
                let r = objects::render(o, &mut self.fonts, &mut self.cache, &mut self.images,
                                        full, page_h as usize, auto, scale);
                raw.push((i, 0.0, r.1 as f32 + 8.0 * scale));
                rasters.push((i, r));
            } else {
                raw.extend(b.buffer.layout_runs().map(|r| (i, r.line_top, r.line_height)));
            }
            b.count = raw.len() - b.first;
        }
        let places = document::paginate(raw.iter().map(|r| r.2), page_h);
        self.lines = raw.into_iter().zip(places)
            .map(|((block, top, height), (page, y))| Line { block, top, height, page, y }).collect();

        let max = ctx.input(|i| i.max_texture_side);
        let (w, h) = (full.min(max), (page_h.ceil() as usize).min(max));
        let count = self.lines.last().map_or(1, |l| l.page + 1);
        let mut px = vec![vec![Color32::TRANSPARENT; w * h]; count];
        for block in &mut self.blocks {
            let lines = &self.lines[block.first..block.first + block.count];
            let ox = block.left as i32;
            block.buffer.draw(&mut self.fonts, &mut self.cache, Color::rgb(auto[0], auto[1], auto[2]), |x, y, rw, rh, c| {
                for yy in y..y + rh as i32 {
                    let n = lines.partition_point(|l| l.top <= yy as f32).saturating_sub(1);
                    let Some(l) = lines.get(n) else { return };
                    let py = (l.y + yy as f32 - l.top) as i32;
                    for xx in x + ox..x + ox + rw as i32 {
                        if xx >= 0 && py >= 0 && (xx as usize) < w && (py as usize) < h {
                            let i = py as usize * w + xx as usize;
                            px[l.page][i] = px[l.page][i].blend(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), c.a()));
                        }
                    }
                }
            });
        }
        for (i, (ow, oh, data)) in rasters {
            let block = &self.blocks[i];
            let l = self.lines[block.first];
            let align = self.s.doc.paras[i].align;
            let free = w.saturating_sub(ow);
            let left = match align { Align::Left => 0, Align::Right => free, _ => free / 2 };
            for y in 0..oh.min(h.saturating_sub(l.y as usize)) {
                for x in 0..ow.min(w) {
                    let at = (l.y as usize + y) * w + left + x;
                    px[l.page][at] = px[l.page][at].blend(data[y * ow + x]);
                }
            }
        }
        let mut number = 0;
        for (block, para) in self.blocks.iter().zip(&self.s.doc.paras) {
            number = if para.list == List::Number { number + 1 } else { 0 };
            for (k, run) in block.buffer.layout_runs().enumerate() {
                let l = self.lines[block.first + k];
                for i in block.start..block.start + block.len {
                    let style = &self.s.doc.styles[i];
                    if !style.underline { continue; }
                    let from = Cursor::new(0, block.byte(&self.s.doc.text, i));
                    let to = Cursor::new(0, block.byte(&self.s.doc.text, i + 1));
                    let Some((x, len)) = run.highlight(from, to) else { continue };
                    let c = if style.color == [20; 3] { auto } else { style.color };
                    let (x, y) = ((x + block.left) as usize, (l.y + run.line_y - run.line_top + 2.0 * scale) as usize);
                    for yy in y..(y + scale.ceil() as usize).min(h) {
                        for xx in x..(x + len.ceil() as usize).min(w) { px[l.page][yy * w + xx] = rgb(c); }
                    }
                }
                if k == 0 && para.list != List::None {
                    let marker = if para.list == List::Bullet { "•".to_string() } else { format!("{number}.") };
                    let mut b = Buffer::new(&mut self.fonts, Metrics::new(12.0 * PT * scale, l.height));
                    b.set_text(&mut self.fonts, &marker, &Attrs::new(), Shaping::Advanced);
                    b.shape_until_scroll(&mut self.fonts, false);
                    let x = if block.rtl { full as f32 - INDENT * 0.75 * scale } else { INDENT * 0.25 * scale };
                    let (ox, oy) = (x as i32, l.y as i32);
                    b.draw(&mut self.fonts, &mut self.cache, Color::rgb(auto[0], auto[1], auto[2]), |x, y, _, _, c| {
                        let (x, y) = (x + ox, y + oy);
                        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                            let i = y as usize * w + x as usize;
                            px[l.page][i] = px[l.page][i].blend(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), c.a()));
                        }
                    });
                }
            }
        }
        if self.capture.is_some() { self.capture = Some((w, h, px.clone())); }
        self.pages = px.into_iter().enumerate().map(|(n, p)| {
            ctx.load_texture(format!("page{n}"), egui::ColorImage::new([w, h], p), egui::TextureOptions::LINEAR)
        }).collect();
    }

    /// Caret as (x in text area, line index, paragraph is rtl).
    fn caret(&self) -> (f32, usize, bool) {
        let block = &self.blocks[self.s.doc.para_of(self.s.doc.cursor)];
        let byte = block.byte(&self.s.doc.text, self.s.doc.cursor);
        let mut found = (block.left, block.first, block.rtl);
        for (k, run) in block.buffer.layout_runs().enumerate() {
            for g in run.glyphs {
                let (a, b) = if g.level.is_rtl() { (g.x + g.w, g.x) } else { (g.x, g.x + g.w) };
                if byte >= g.start && byte < g.end { return (a + block.left, block.first + k, run.rtl); }
                if byte == g.end { found = (b + block.left, block.first + k, run.rtl); }
            }
        }
        found
    }

    fn hit(&mut self, line: usize, x: f32, extend: bool) {
        let Some(l) = self.lines.get(line).copied() else { return };
        let block = &self.blocks[l.block];
        if self.s.doc.paras[l.block].object.is_some() {
            let start = block.start;
            self.s.doc.move_to(start, extend);
            return;
        }
        if let Some(c) = block.buffer.hit(x - block.left, l.top + l.height / 2.0) {
            let text = self.s.doc.text.slice(block.start..block.start + block.len).to_string();
            let pos = block.start + text.char_indices().take_while(|(i, _)| *i < c.index).count();
            self.s.doc.move_to(pos, extend);
        }
    }

    fn keyboard(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.focused()) != self.editor { return; }
        for event in ctx.input(|i| i.events.clone()) {
            self.layout(ctx);
            match event {
                Event::Text(t) | Event::Paste(t) => self.s.doc.insert(&t),
                Event::Ime(egui::ImeEvent::Commit(t)) => self.s.doc.insert(&t),
                Event::Copy => self.s.run(Command::Copy, ctx),
                Event::Cut => self.s.run(Command::Cut, ctx),
                Event::Key { key, pressed: true, modifiers: m, .. } => {
                    let (x, line, rtl) = self.caret();
                    let c = self.s.doc.cursor;
                    let (prev, next) = (c.saturating_sub(1), c + 1);
                    match key {
                        Key::Enter => self.s.doc.insert("\n"),
                        Key::Backspace => self.s.doc.delete(false),
                        Key::Delete => self.s.doc.delete(true),
                        Key::ArrowLeft => self.s.doc.move_to(if rtl { next } else { prev }, m.shift),
                        Key::ArrowRight => self.s.doc.move_to(if rtl { prev } else { next }, m.shift),
                        Key::ArrowUp => self.hit(line.saturating_sub(1), x, m.shift),
                        Key::ArrowDown => self.hit(line + 1, x, m.shift),
                        Key::Home => self.hit(line, if rtl { f32::MAX } else { 0.0 }, m.shift),
                        Key::End => self.hit(line, if rtl { 0.0 } else { f32::MAX }, m.shift),
                        Key::F if m.command => { self.find.get_or_insert_default(); }
                        Key::Z if m.command => self.s.run(Command::Undo, ctx),
                        Key::Y if m.command => self.s.run(Command::Redo, ctx),
                        Key::A if m.command => self.s.run(Command::SelectAll, ctx),
                        Key::B if m.command => { let v = !self.s.doc.typing.bold; self.s.doc.format(|s| s.bold = v) }
                        Key::I if m.command => { let v = !self.s.doc.typing.italic; self.s.doc.format(|s| s.italic = v) }
                        Key::U if m.command => { let v = !self.s.doc.typing.underline; self.s.doc.format(|s| s.underline = v) }
                        Key::N if m.command => self.s.run(Command::New, ctx),
                        Key::O if m.command => self.s.run(Command::Open, ctx),
                        Key::S if m.command => self.s.run(Command::Save, ctx),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn ribbon(&mut self, ctx: &egui::Context) {
        let mut cmd = None;
        egui::TopBottomPanel::top("ribbon").show(ctx, |ui| {
            if cfg!(target_os = "android") { ui.add_space(32.0); }
            ui.horizontal(|ui| {
                let orb = egui::Button::new(egui::RichText::new("M").size(22.0).strong()).corner_radius(19).min_size(vec2(38.0, 38.0));
                egui::containers::menu::MenuButton::from_button(orb).ui(ui, |ui| {
                    for (label, c) in [("New", Command::New), ("Open", Command::Open), ("Save", Command::Save),
                                       ("Save As", Command::SaveAs), ("Exit", Command::Exit)] {
                        if ui.button(label).clicked() { cmd = Some(c); ui.close(); }
                    }
                    if ui.button("Print to PDF").clicked() { self.export = Some(true); ui.close(); }
                    if ui.button("Export Word").clicked() { self.export = Some(false); ui.close(); }
                });
                for (label, c) in [("Save", Command::Save), ("Undo", Command::Undo), ("Redo", Command::Redo)] {
                    if ui.small_button(label).clicked() { cmd = Some(c); }
                }
            });
            ui.horizontal(|ui| {
                for (i, t) in TABS.iter().enumerate() { ui.selectable_value(&mut self.tab, i, *t); }
            });
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_size(vec2(ui.available_width(), 48.0));
                ui.horizontal_wrapped(|ui| {
                    if self.tab == 5 { self.view_group(ui); return; }
                    if self.tab == 1 { self.insert_group(ui); return; }
                    if self.tab == 2 { self.layout_group(ui); return; }
                    if self.tab == 3 { self.references_group(ui); return; }
                    if self.tab == 4 { self.review_group(ui); return; }
                    if self.tab != 0 { ui.label("Coming in a later stage"); return; }
                    if ui.button("Find / Replace").clicked() { self.find.get_or_insert_default(); }
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if widgets::paste_button(ui).clicked() { cmd = Some(Command::Paste); }
                            ui.vertical(|ui| {
                                for (label, c) in [("Cut", Command::Cut), ("Copy", Command::Copy), ("Select All", Command::SelectAll)] {
                                    if ui.small_button(label).clicked() { cmd = Some(c); }
                                }
                            });
                        });
                        ui.small("Clipboard");
                    });
                    ui.separator();
                    self.font_group(ui);
                    ui.separator();
                    self.para_group(ui);
                    ui.separator();
                    let level = self.s.doc.paras[self.s.doc.para_of(self.s.doc.cursor)].level;
                    for (name, l, sample) in [("Normal", 0, 12.0), ("Heading 1", 1, 20.0), ("Heading 2", 2, 17.0), ("Heading 3", 3, 15.0)] {
                        if widgets::style_tile(ui, name, sample, level == l).clicked() { self.s.doc.set_heading(l); }
                    }
                });
            });
        });
        if let Some(c) = cmd { self.s.run(c, ctx); }
    }

    fn font_group(&mut self, ui: &mut egui::Ui) {
        let doc = &mut self.s.doc;
        let now = doc.typing.clone();
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("font").width(150.0)
                    .selected_text(now.font.as_deref().unwrap_or("Default"))
                    .show_ui(ui, |ui| {
                        for f in &self.families {
                            if ui.selectable_label(now.font.as_deref() == Some(f), f).clicked() {
                                doc.format(|s| s.font = Some(f.as_str().into()));
                            }
                        }
                    });
                egui::ComboBox::from_id_salt("size").width(50.0).selected_text(format!("{}", now.size))
                    .show_ui(ui, |ui| {
                        for v in [8.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 24.0, 36.0, 48.0, 72.0] {
                            if ui.selectable_label(now.size == v, format!("{v}")).clicked() { doc.format(|s| s.size = v); }
                        }
                    });
            });
            ui.horizontal(|ui| {
                if ui.selectable_label(now.bold, egui::RichText::new("B").strong()).clicked() { doc.format(|s| s.bold = !now.bold); }
                if ui.selectable_label(now.italic, egui::RichText::new("I").italics()).clicked() { doc.format(|s| s.italic = !now.italic); }
                if ui.selectable_label(now.underline, egui::RichText::new("U").underline()).clicked() { doc.format(|s| s.underline = !now.underline); }
                let mut color = now.color;
                if ui.color_edit_button_srgb(&mut color).changed() { doc.format(|s| s.color = color); }
            });
            ui.small("Font");
        });
    }

    fn para_group(&mut self, ui: &mut egui::Ui) {
        let doc = &mut self.s.doc;
        let now = doc.paras[doc.para_of(doc.cursor)];
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for a in [Align::Auto, Align::Left, Align::Center, Align::Right, Align::Justify] {
                    if widgets::align_button(ui, a, now.align == a).clicked() { doc.format_paras(|p| p.align = a); }
                }
            });
            ui.horizontal(|ui| {
                for (label, l) in [("• Bullets", List::Bullet), ("1. Numbers", List::Number)] {
                    if ui.selectable_label(now.list == l, label).clicked() {
                        let new = if now.list == l { List::None } else { l };
                        doc.format_paras(|p| p.list = new);
                    }
                }
                egui::ComboBox::from_id_salt("spacing").width(50.0).selected_text(format!("{}", now.spacing))
                    .show_ui(ui, |ui| {
                        for v in [1.0, 1.15, 1.5, 2.0] {
                            if ui.selectable_label(now.spacing == v, format!("{v}")).clicked() { doc.format_paras(|p| p.spacing = v); }
                        }
                    });
            });
            ui.small("Paragraph");
        });
    }

    fn run_export(&mut self, ctx: &egui::Context, is_pdf: bool) {
        let Some(path) = io::pick_export(if is_pdf { "pdf" } else { "docx" }) else { return };
        let result = if is_pdf {
            // render at 192 dpi on white paper, then restore the screen view
            let (zoom, paper) = (self.zoom, self.theme.paper);
            (self.zoom, self.theme.paper) = (2.0 / ctx.pixels_per_point(), [255; 3]);
            self.capture = Some((0, 0, vec![]));
            self.drawn.0 = u64::MAX;
            self.layout(ctx);
            (self.zoom, self.theme.paper) = (zoom, paper);
            let (w, h, pages) = self.capture.take().unwrap_or_default();
            self.layout(ctx);
            export::pdf(&pages, w, h, self.s.doc.setup, &path).map_err(|e| e.to_string())
        } else {
            export::docx(&self.s.doc, &path)
        };
        self.s.error = result.err();
    }

    fn insert_group(&mut self, ui: &mut egui::Ui) {
        #[cfg(not(target_os = "android"))]
        if ui.button("Picture").clicked()
            && let Some(path) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file()
        {
            match objects::load_png(&path) {
                Ok(o) => self.s.doc.insert_object(o),
                Err(e) => self.s.error = Some(e),
            }
        }
        ui.separator();
        let (rows, cols) = &mut self.table_size;
        ui.add(egui::DragValue::new(rows).range(1..=30).prefix("Rows: "));
        ui.add(egui::DragValue::new(cols).range(1..=8).prefix("Columns: "));
        if ui.button("Insert table").clicked() {
            let (rows, cols) = self.table_size;
            let cells = vec![String::new(); rows * cols];
            self.s.doc.insert_object(Object::Table { cols, cells: cells.clone() });
            self.table = Some((cols, cells));
        }
        if let Some(Object::Table { cols, cells }) = self.s.doc.current_object()
            && ui.button("Edit table").clicked()
        {
            self.table = Some((*cols, cells.clone()));
        }
    }

    fn table_window(&mut self, ctx: &egui::Context) {
        let Some((cols, cells)) = &mut self.table else { return };
        let (mut open, mut done) = (true, false);
        egui::Window::new("Table").open(&mut open).vscroll(true).show(ctx, |ui| {
            egui::Grid::new("cells").show(ui, |ui| {
                for row in cells.chunks_mut(*cols) {
                    for cell in row {
                        ui.vertical(|ui| {
                            ui.add(egui::TextEdit::singleline(cell).desired_width(220.0));
                            widgets::arabic_preview(ui, cell, &mut self.fonts, &mut self.cache, &mut self.previews);
                        });
                    }
                    ui.end_row();
                }
            });
            done = ui.button("Apply").clicked();
        });
        if done && let Some((cols, cells)) = self.table.take() {
            self.s.doc.replace_object(Object::Table { cols, cells });
        } else if !open {
            self.table = None;
        }
    }

    fn layout_group(&mut self, ui: &mut egui::Ui) {
        let mut setup = self.s.doc.setup;
        ui.label("Size:");
        for (name, paper) in document::PAPERS {
            ui.selectable_value(&mut setup.paper, paper, name);
        }
        ui.separator();
        ui.selectable_value(&mut setup.landscape, false, "Portrait");
        ui.selectable_value(&mut setup.landscape, true, "Landscape");
        ui.separator();
        ui.label("Margins:");
        for (name, margin) in [("Narrow", 48.0), ("Normal", 96.0), ("Wide", 144.0)] {
            ui.selectable_value(&mut setup.margin, margin, name);
        }
        self.s.doc.set_setup(setup);
    }

    fn toc_text(&self) -> String {
        self.s.doc.headings().iter().map(|(i, level, title)| {
            let page = self.lines.get(self.blocks[*i].first).map_or(1, |l| l.page + 1);
            format!("{}{title} ........ {page}\n", "    ".repeat(*level as usize - 1))
        }).collect()
    }

    fn references_group(&mut self, ui: &mut egui::Ui) {
        let headings = self.s.doc.headings();
        if ui.add_enabled(!headings.is_empty(), egui::Button::new("Insert table of contents")).clicked() {
            let ctx = ui.ctx().clone();
            self.layout(&ctx);
            let start = self.s.doc.selection().start;
            self.s.doc.insert(&self.toc_text());
            let end = self.s.doc.cursor;
            // the contents push headings down, so number the pages again
            self.layout(&ctx);
            let text = self.toc_text();
            self.s.doc.anchor = start;
            self.s.doc.cursor = end;
            self.s.doc.insert(&text);
            self.s.doc.join_undo();
        }
        ui.menu_button("Go to heading", |ui| {
            for (i, level, title) in headings {
                let t = widgets::text_texture(ui, &title, (220, 24), &mut self.fonts, &mut self.cache, &mut self.previews);
                ui.label(format!("Heading {level}"));
                if ui.add(egui::Button::image((t.id(), t.size_vec2()))).clicked() {
                    let pos = self.s.doc.text.line_to_char(i);
                    self.s.doc.move_to(pos, false);
                    ui.close();
                }
            }
        });
    }

    fn review_group(&mut self, ui: &mut egui::Ui) {
        let (all, solid, paragraphs) = self.s.doc.stats();
        ui.label(format!("Words: {}", self.s.doc.word_count()));
        ui.separator();
        ui.label(format!("Characters: {all} (without spaces: {solid})"));
        ui.separator();
        ui.label(format!("Paragraphs: {paragraphs}   Pages: {}", self.pages.len()));
    }

    fn keyboard_panel(&mut self, ctx: &egui::Context) {
        let Some(arabic) = self.osk else { return };
        let key = egui::TopBottomPanel::bottom("osk").show(ctx, |ui| {
            osk::show(ui, arabic, &mut self.fonts, &mut self.cache, &mut self.previews)
        }).inner;
        match key {
            Some(osk::Key::Text(t)) => self.s.doc.insert(t),
            Some(osk::Key::Backspace) => self.s.doc.delete(false),
            Some(osk::Key::Enter) => self.s.doc.insert("\n"),
            Some(osk::Key::Language) => self.osk = Some(!arabic),
            None => {}
        }
    }

    fn view_group(&mut self, ui: &mut egui::Ui) {
        for (name, preset) in theme::PRESETS {
            if ui.selectable_label(self.theme == preset, name).clicked() { self.theme = preset; }
        }
        ui.separator();
        if ui.selectable_label(self.osk.is_some(), "Screen keyboard").clicked() {
            self.osk = if self.osk.is_some() { None } else { Some(true) };
        }
        let t = &mut self.theme;
        for (label, c) in [("Ribbon", &mut t.ribbon), ("Accent", &mut t.accent),
                           ("Desk", &mut t.workspace), ("Paper", &mut t.paper)] {
            ui.label(label);
            ui.color_edit_button_srgb(c);
        }
    }

    fn find_window(&mut self, ctx: &egui::Context) {
        let Some((q, with)) = &mut self.find else { return };
        let mut open = true;
        egui::Window::new("Find / Replace").open(&mut open).resizable(false).show(ctx, |ui| {
            ui.add(egui::TextEdit::singleline(q).hint_text("Find"));
            widgets::arabic_preview(ui, q, &mut self.fonts, &mut self.cache, &mut self.previews);
            ui.add(egui::TextEdit::singleline(with).hint_text("Replace with"));
            widgets::arabic_preview(ui, with, &mut self.fonts, &mut self.cache, &mut self.previews);
            ui.horizontal(|ui| {
                if ui.button("Next").clicked() { self.s.doc.find_next(q); }
                if ui.button("Replace").clicked() {
                    if self.s.doc.selected_text() == *q { self.s.doc.insert(with); }
                    self.s.doc.find_next(q);
                }
                if ui.button("All").clicked() { self.s.doc.replace_all(q, with); }
            });
        });
        if !open { self.find = None; }
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        let (paper, margin) = (vec2(self.s.doc.setup.size().0, self.s.doc.setup.size().1), self.s.doc.setup.margin);
        let (z, ppp) = (self.zoom, ui.ctx().pixels_per_point());
        let size = paper * z;
        let step = size.y + GAP;
        let area = vec2(ui.available_width().max(size.x + 40.0), step * self.pages.len() as f32 + 40.0);
        let (rect, resp) = ui.allocate_exact_size(area, egui::Sense::click_and_drag());
        self.editor = Some(resp.id);
        if resp.is_pointer_button_down_on() || ui.memory(|m| m.focused().is_none()) { resp.request_focus(); }
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, egui::EventFilter {
            tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }));
        let first = pos2(rect.center().x - size.x / 2.0, rect.top() + 30.0);
        let origin = |page: usize| first + vec2(margin * z, step * page as f32 + margin * z);
        let at = |page: usize, x: f32, y: f32| -> Pos2 { origin(page) + vec2(x, y) / ppp };

        if resp.is_pointer_button_down_on() && let Some(p) = resp.interact_pointer_pos() {
            let n = (((p.y - first.y) / step).max(0.0) as usize).min(self.pages.len().saturating_sub(1));
            let q = (p - origin(n)) * ppp;
            let dist = |l: &Line| (l.y - q.y).max(q.y - l.y - l.height).max(0.0);
            let best = (0..self.lines.len()).filter(|&i| self.lines[i].page == n)
                .min_by(|&a, &b| dist(&self.lines[a]).total_cmp(&dist(&self.lines[b])));
            let extend = !ui.input(|i| i.pointer.primary_pressed()) || ui.input(|i| i.modifiers.shift);
            if let Some(i) = best { self.hit(i, q.x, extend); }
        }

        let painter = ui.painter().clone();
        // ruler: centimetres, with the margins shaded
        for cm in 0..=(paper.x / 37.8) as u32 {
            painter.text(pos2(first.x + cm as f32 * 37.8 * z, rect.top() + 14.0), egui::Align2::CENTER_CENTER, cm,
                         egui::FontId::proportional(10.0), rgb(ink(self.theme.workspace)));
        }
        for x in [margin, paper.x - margin] {
            painter.vline(first.x + x * z, rect.top() + 4.0..=first.y, egui::Stroke::new(2.0_f32, rgb(self.theme.accent)));
        }
        for n in 0..self.pages.len() {
            let r = Rect::from_min_size(first + vec2(0.0, step * n as f32), size);
            painter.rect_filled(r, 0.0, rgb(self.theme.paper));
        }

        let doc = &self.s.doc;
        let sel = doc.selection();
        for block in &self.blocks {
            for (k, run) in block.buffer.layout_runs().enumerate() {
                let l = self.lines[block.first + k];
                let (from, to) = (Cursor::new(0, block.byte(&doc.text, sel.start)), Cursor::new(0, block.byte(&doc.text, sel.end)));
                if !sel.is_empty() && let Some((x, w)) = run.highlight(from, to) {
                    let x = x + block.left;
                    let r = Rect::from_min_max(at(l.page, x, l.y), at(l.page, x + w, l.y + l.height));
                    painter.rect_filled(r, 0.0, rgb(self.theme.accent).gamma_multiply(0.4));
                }
            }
        }
        for (n, t) in self.pages.iter().enumerate() {
            let r = Rect::from_min_size(origin(n), t.size_vec2() / ppp);
            painter.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        }
        let (x, line, _) = self.caret();
        let l = self.lines[line];
        let caret = [at(l.page, x, l.y), at(l.page, x, l.y + l.height)];
        painter.line_segment(caret, egui::Stroke::new(1.5_f32, rgb(ink(self.theme.paper))));
        if self.seen != self.s.doc.cursor {
            self.seen = self.s.doc.cursor;
            ui.scroll_to_rect(Rect::from_two_pos(caret[0], caret[1]).expand(30.0), None);
        }
    }
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "theme", &self.theme);
        // eframe calls this about every 30 seconds and on exit
        let recovery = if self.s.doc.modified { self.s.doc.to_json() } else { String::new() };
        storage.set_string("recovery", recovery);
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.s.can_discard() { self.s.doc.modified = false; }
            else { ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose); }
        }
        self.theme.apply(ctx);
        self.layout(ctx);
        self.keyboard(ctx);
        self.ribbon(ctx);
        self.find_window(ctx);
        self.table_window(ctx);
        if let Some(pdf) = self.export.take() { self.run_export(ctx, pdf); }
        self.layout(ctx);
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let page = self.lines.get(self.caret().1).map_or(1, |l| l.page + 1);
                ui.label(format!("Page {page} of {}   |   Words: {}", self.pages.len(), self.s.doc.word_count()));
                if let Some(e) = &self.s.error { ui.colored_label(Color32::RED, e); }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::Slider::new(&mut self.zoom, 0.5..=2.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
                });
            });
        });
        self.keyboard_panel(ctx);
        self.layout(ctx);
        let bg = egui::Frame::new().fill(rgb(self.theme.workspace));
        egui::CentralPanel::default().frame(bg).show(ctx, |ui| {
            egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| self.page(ui));
        });
    }
}
