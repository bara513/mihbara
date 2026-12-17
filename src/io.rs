use crate::document::Document;
use std::{fs, path::{Path, PathBuf}};

pub fn load(path: &Path) -> Result<Document, String> {
    let s = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if path.extension().is_some_and(|e| e == "mhb") { Document::from_json(&s) } else { Ok(Document::from_text(&s)) }
}
/// `.txt` keeps plain text only; anything else keeps formatting.
pub fn save(path: &Path, doc: &Document) -> std::io::Result<()> {
    let plain = path.extension().is_some_and(|e| e == "txt");
    fs::write(path, if plain { doc.text.to_string() } else { doc.to_json() })
}

#[cfg(not(target_os = "android"))]
mod dialogs {
    use std::path::PathBuf;
    fn dialog() -> rfd::FileDialog {
        rfd::FileDialog::new().add_filter("Mihbara", &["mhb"]).add_filter("Text", &["txt"])
    }
    pub fn pick_open() -> Option<PathBuf> { dialog().pick_file() }
    pub fn pick_save() -> Option<PathBuf> { dialog().set_file_name("document.mhb").save_file() }
    pub fn pick_export(ext: &str) -> Option<PathBuf> {
        rfd::FileDialog::new().add_filter(ext, &[ext]).set_file_name(format!("document.{ext}")).save_file()
    }
    pub fn confirm_discard() -> bool {
        rfd::MessageDialog::new().set_title("Mihbara").set_description("Discard unsaved changes?")
            .set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes
    }
}
// Android has no rfd: a single file in app storage for now.
#[cfg(target_os = "android")]
pub static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
#[cfg(target_os = "android")]
mod dialogs {
    use std::path::PathBuf;
    pub fn pick_save() -> Option<PathBuf> { super::DATA_DIR.get().map(|d| d.join("document.mhb")) }
    pub fn pick_open() -> Option<PathBuf> { pick_save() }
    pub fn pick_export(ext: &str) -> Option<PathBuf> { super::DATA_DIR.get().map(|d| d.join(format!("document.{ext}"))) }
    pub fn confirm_discard() -> bool { false }
}
pub use dialogs::*;
