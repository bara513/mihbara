use crate::{document::Document, io};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum Command { New, Open, Save, SaveAs, Exit, Undo, Redo, Cut, Copy, Paste, SelectAll }

#[derive(Default)]
pub struct Session {
    pub doc: Document,
    pub path: Option<PathBuf>,
    pub error: Option<String>,
}

impl Session {
    pub fn can_discard(&self) -> bool {
        !self.doc.modified || io::confirm_discard()
    }
    fn save(&mut self, ask: bool) {
        let path = if ask { None } else { self.path.clone() };
        let Some(path) = path.or_else(io::pick_save) else { return };
        match io::save(&path, &self.doc) {
            Ok(()) => { self.path = Some(path); self.doc.modified = false; self.error = None; }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    fn replace_doc(&mut self, mut doc: Document) {
        // keep revision moving so the page is redrawn
        doc.revision = self.doc.revision + 1;
        self.doc = doc;
    }
    pub fn run(&mut self, cmd: Command, ctx: &egui::Context) {
        match cmd {
            Command::New if self.can_discard() => { self.replace_doc(Document::default()); self.path = None; }
            Command::Open if self.can_discard() => {
                if let Some(p) = io::pick_open() {
                    match io::load(&p) {
                        Ok(d) => { self.replace_doc(d); self.path = Some(p); }
                        Err(e) => self.error = Some(e),
                    }
                }
            }
            Command::New | Command::Open => self.error = Some("Unsaved changes: save first".into()),
            Command::Save => self.save(false),
            Command::SaveAs => self.save(true),
            Command::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Command::Undo => self.doc.undo(),
            Command::Redo => self.doc.redo(),
            Command::Copy | Command::Cut => {
                if !self.doc.selection().is_empty() {
                    ctx.copy_text(self.doc.selected_text());
                    if matches!(cmd, Command::Cut) { self.doc.insert(""); }
                }
            }
            Command::Paste => ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste),
            Command::SelectAll => { self.doc.move_to(0, false); self.doc.move_to(usize::MAX, true); }
        }
    }
}
