use ropey::Rope;
use serde::{Deserialize, Serialize};
use std::{ops::Range, sync::Arc};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub font: Option<Arc<str>>,
    pub size: f32,
    pub color: [u8; 3],
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self { font: None, size: 12.0, color: [20; 3], bold: false, italic: false, underline: false }
    }
}
#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Align { #[default] Auto, Left, Center, Right, Justify }
#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum List { #[default] None, Bullet, Number }
#[derive(Clone, Serialize, Deserialize)]
pub enum Object { Image(Arc<Vec<u8>>), Table { cols: usize, cells: Vec<String> } }
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Para { pub align: Align, pub list: List, pub spacing: f32, #[serde(default)] pub object: Option<usize>, #[serde(default)] pub level: u8 }
impl Default for Para {
    fn default() -> Self { Self { align: Align::Auto, list: List::None, spacing: 1.15, object: None, level: 0 } }
}

/// Page size and margins, in pixels at 96 dpi.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Setup { pub paper: (f32, f32), pub landscape: bool, pub margin: f32 }
pub const PAPERS: [(&str, (f32, f32)); 3] = [("A4", (794.0, 1123.0)), ("A5", (559.0, 794.0)), ("Letter", (816.0, 1056.0))];
impl Default for Setup {
    fn default() -> Self { Self { paper: PAPERS[0].1, landscape: false, margin: 96.0 } }
}
impl Setup {
    pub fn size(&self) -> (f32, f32) {
        if self.landscape { (self.paper.1, self.paper.0) } else { self.paper }
    }
    /// Keeps values from a damaged file usable.
    fn sane(self) -> Self {
        if PAPERS.iter().any(|p| p.1 == self.paper) && (0.0..=144.0).contains(&self.margin) { self } else { Self::default() }
    }
}

#[derive(Clone)]
struct Snapshot { text: Rope, styles: Vec<Style>, paras: Vec<Para>, cursor: usize, anchor: usize }

#[derive(Serialize, Deserialize)]
struct File { text: String, runs: Vec<(usize, Style)>, paras: Vec<Para>, #[serde(default)] objects: Vec<Object>, #[serde(default)] setup: Setup }

/// Positions are char indices. `styles` has one entry per char, `paras` one per paragraph.
pub struct Document {
    pub text: Rope,
    pub styles: Vec<Style>,
    pub paras: Vec<Para>,
    pub typing: Style,
    pub setup: Setup,
    /// Append-only, so undo only has to restore the paragraph that points here.
    pub objects: Vec<Object>,
    pub cursor: usize,
    pub anchor: usize,
    pub revision: u64,
    pub modified: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}
impl Default for Document {
    fn default() -> Self { Self::from_text("") }
}

impl Document {
    pub fn from_text(s: &str) -> Self {
        let s = s.replace("\r\n", "\n").replace('\r', "\n");
        Self {
            styles: vec![Style::default(); s.chars().count()],
            paras: vec![Para::default(); s.matches('\n').count() + 1],
            text: Rope::from_str(&s), typing: Style::default(), objects: vec![], setup: Setup::default(),
            cursor: 0, anchor: 0, revision: 0, modified: false, undo: vec![], redo: vec![],
        }
    }
    pub fn to_json(&self) -> String {
        let mut runs: Vec<(usize, Style)> = vec![];
        for s in &self.styles {
            match runs.last_mut() {
                Some((n, last)) if last == s => *n += 1,
                _ => runs.push((1, s.clone())),
            }
        }
        let file = File { text: self.text.to_string(), runs, paras: self.paras.clone(), objects: self.objects.clone(), setup: self.setup };
        serde_json::to_string(&file).unwrap_or_default()
    }
    pub fn from_json(json: &str) -> Result<Self, String> {
        let f: File = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let mut d = Self::from_text(&f.text);
        let total = f.runs.iter().try_fold(0usize, |a, r| a.checked_add(r.0));
        if total != Some(d.styles.len()) || f.paras.len() != d.paras.len() {
            return Err("damaged file".into());
        }
        d.styles = f.runs.into_iter().flat_map(|(n, s)| std::iter::repeat_n(s, n)).collect();
        d.paras = f.paras;
        d.objects = f.objects;
        d.setup = f.setup.sane();
        Ok(d)
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot { text: self.text.clone(), styles: self.styles.clone(), paras: self.paras.clone(),
                   cursor: self.cursor, anchor: self.anchor }
    }
    fn restore(&mut self, s: Snapshot) {
        (self.text, self.styles, self.paras) = (s.text, s.styles, s.paras);
        (self.cursor, self.anchor) = (s.cursor, s.anchor);
        self.touch();
    }
    fn checkpoint(&mut self) {
        if self.undo.len() >= 200 { self.undo.remove(0); }
        self.undo.push(self.snapshot());
        self.redo.clear();
    }
    fn touch(&mut self) { self.revision += 1; self.modified = true; }
    pub fn set_setup(&mut self, setup: Setup) {
        if self.setup != setup {
            self.setup = setup;
            self.touch();
        }
    }
    pub fn undo(&mut self) {
        if let Some(s) = self.undo.pop() { self.redo.push(self.snapshot()); self.restore(s); }
    }
    pub fn redo(&mut self) {
        if let Some(s) = self.redo.pop() { self.undo.push(self.snapshot()); self.restore(s); }
    }
    pub fn selection(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }
    pub fn selected_text(&self) -> String { self.text.slice(self.selection()).to_string() }
    pub fn move_to(&mut self, pos: usize, extend: bool) {
        self.cursor = pos.min(self.text.len_chars());
        if !extend { self.anchor = self.cursor; }
        let at = self.selection().start;
        if let Some(s) = self.styles.get(at.saturating_sub(1)) { self.typing = s.clone(); }
    }
    pub fn para_of(&self, pos: usize) -> usize {
        self.text.slice(..pos).chars().filter(|&c| c == '\n').count()
    }
    pub fn insert(&mut self, s: &str) {
        let r = self.selection();
        if r.is_empty() && s.is_empty() { return; }
        self.checkpoint();
        let mut s = s.replace("\r\n", "\n").replace('\r', "\n");
        // typing on a picture or table continues on a new line below it
        if r.is_empty() && !s.is_empty() && self.paras[self.para_of(r.start)].object.is_some() && !s.starts_with('\n') {
            s.insert(0, '\n');
        }
        let (p, gone) = (self.para_of(r.start), self.selected_text().matches('\n').count());
        self.paras.drain(p + 1..p + 1 + gone);
        let style = Para { object: None, level: 0, ..self.paras[p] };
        let added = std::iter::repeat_n(style, s.matches('\n').count());
        self.paras.splice(p + 1..p + 1, added);
        let typing = self.typing.clone();
        self.styles.splice(r.clone(), std::iter::repeat_n(typing.clone(), s.chars().count()));
        self.text.remove(r.clone());
        self.text.insert(r.start, &s);
        for (i, para) in self.paras.iter_mut().enumerate() {
            if para.object.is_some() && self.text.line(i).chars().any(|c| c != '\n') { para.object = None; }
        }
        self.cursor = r.start + s.chars().count();
        self.anchor = self.cursor;
        self.typing = typing;
        self.touch();
    }
    pub fn insert_object(&mut self, object: Object) {
        self.insert("\n\n");
        let p = self.para_of(self.cursor) - 1;
        self.objects.push(object);
        self.paras[p] = Para { object: Some(self.objects.len() - 1), ..Para::default() };
        self.cursor -= 1;
        self.anchor = self.cursor;
    }
    pub fn current_object(&self) -> Option<&Object> {
        self.paras[self.para_of(self.cursor)].object.and_then(|i| self.objects.get(i))
    }
    pub fn replace_object(&mut self, object: Object) {
        let p = self.para_of(self.cursor);
        if self.paras[p].object.is_none() { return; }
        self.checkpoint();
        self.objects.push(object);
        self.paras[p].object = Some(self.objects.len() - 1);
        self.touch();
    }
    pub fn delete(&mut self, forward: bool) {
        if self.selection().is_empty() {
            let to = if forward { self.cursor + 1 } else { self.cursor.saturating_sub(1) };
            self.anchor = to.min(self.text.len_chars());
        }
        self.insert("");
    }
    /// Character formatting: applies to the selection, or to what is typed next.
    pub fn format(&mut self, f: impl Fn(&mut Style)) {
        f(&mut self.typing);
        let r = self.selection();
        if r.is_empty() { return; }
        self.checkpoint();
        self.styles[r].iter_mut().for_each(f);
        self.touch();
    }
    pub fn format_paras(&mut self, f: impl Fn(&mut Para)) {
        self.checkpoint();
        let r = self.selection();
        let (a, b) = (self.para_of(r.start), self.para_of(r.end));
        self.paras[a..=b].iter_mut().for_each(f);
        self.touch();
    }
    /// Selects the next match, wrapping around.
    pub fn find_next(&mut self, q: &str) -> bool {
        if q.is_empty() { return false; }
        let s = self.text.to_string();
        let from = self.text.char_to_byte(self.selection().end);
        let Some(b) = s[from..].find(q).map(|i| i + from).or_else(|| s.find(q)) else { return false };
        self.anchor = self.text.byte_to_char(b);
        self.cursor = self.text.byte_to_char(b + q.len());
        true
    }
    /// Replaces every match as a single undo step.
    pub fn replace_all(&mut self, q: &str, with: &str) -> usize {
        if q.is_empty() { return 0; }
        let s = self.text.to_string();
        let hits: Vec<usize> = s.match_indices(q).map(|(b, _)| self.text.byte_to_char(b)).collect();
        if hits.is_empty() { return 0; }
        let before = self.snapshot();
        let mut stack = std::mem::take(&mut self.undo);
        stack.push(before);
        for &at in hits.iter().rev() {
            (self.anchor, self.cursor) = (at, at + q.chars().count());
            self.typing = self.styles[at].clone();
            self.insert(with);
        }
        self.undo = stack;
        hits.len()
    }
    /// Level 1-3 makes the selected paragraphs headings, 0 turns them back into body text.
    pub fn set_heading(&mut self, level: u8) {
        self.checkpoint();
        let r = self.selection();
        let (a, b) = (self.para_of(r.start), self.para_of(r.end));
        let (size, bold) = match level { 1 => (20.0, true), 2 => (16.0, true), 3 => (14.0, true), _ => (12.0, false) };
        for i in a..=b {
            self.paras[i].level = level;
            let from = self.text.line_to_char(i);
            let to = from + self.text.line(i).chars().filter(|&c| c != '\n').count();
            for s in &mut self.styles[from..to] { (s.size, s.bold) = (size, bold); }
        }
        (self.typing.size, self.typing.bold) = (size, bold);
        self.touch();
    }
    /// (paragraph, level, title) of every non-empty heading.
    pub fn headings(&self) -> Vec<(usize, u8, String)> {
        self.paras.iter().enumerate().filter(|(_, p)| p.level > 0)
            .map(|(i, p)| (i, p.level, self.text.line(i).to_string().trim().to_string()))
            .filter(|h| !h.2.is_empty()).collect()
    }
    /// Merges the latest edit into the one before it.
    pub fn join_undo(&mut self) { self.undo.pop(); }
    /// (characters with spaces, without spaces, non-empty paragraphs)
    pub fn stats(&self) -> (usize, usize, usize) {
        let all = self.text.chars().filter(|&c| c != '\n').count();
        let solid = self.text.chars().filter(|c| !c.is_whitespace()).count();
        let paragraphs = self.text.lines().filter(|l| l.chars().any(|c| !c.is_whitespace())).count();
        (all, solid, paragraphs)
    }
    pub fn word_count(&self) -> usize { self.text.to_string().split_whitespace().count() }
}

/// Places lines of the given heights on pages: (page, y) for each.
pub fn paginate(heights: impl Iterator<Item = f32>, page: f32) -> Vec<(usize, f32)> {
    let (mut n, mut y) = (0, 0.0);
    heights.map(|h| {
        if y > 0.0 && y + h > page { n += 1; y = 0.0; }
        let at = (n, y);
        y += h;
        at
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn format_save_load_undo() {
        let mut d = Document::default();
        d.insert("مرحبا\nworld");
        d.move_to(0, false);
        d.move_to(5, true);
        d.format(|s| s.bold = true);
        let e = Document::from_json(&d.to_json()).unwrap();
        assert!(e.styles[0].bold && !e.styles[6].bold);
        d.undo();
        assert!(!d.styles[0].bold);
    }
    #[test]
    fn paragraphs_follow_newlines() {
        let mut d = Document::from_text("a\nb\nc");
        d.move_to(0, false);
        d.move_to(4, true);
        d.insert("x");
        assert_eq!((d.text.to_string().as_str(), d.paras.len()), ("xc", 1));
        d.insert("\n");
        assert_eq!(d.paras.len(), 2);
    }
    #[test]
    fn objects_insert_and_delete() {
        let mut d = Document::from_text("ab");
        d.move_to(1, false);
        d.insert_object(Object::Table { cols: 1, cells: vec!["x".into()] });
        assert!(d.current_object().is_some());
        assert!(Document::from_json(&d.to_json()).unwrap().paras[1].object.is_some());
        d.move_to(d.cursor + 1, false);
        d.delete(false);
        assert!(d.paras.iter().all(|p| p.object.is_none()));
    }
    #[test]
    fn page_setup_is_saved() {
        let mut d = Document::default();
        d.set_setup(Setup { paper: PAPERS[1].1, landscape: true, margin: 48.0 });
        let e = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(e.setup.size(), (794.0, 559.0));
    }
    #[test]
    fn headings_are_listed() {
        let mut d = Document::from_text("مقدمة\nbody");
        d.set_heading(1);
        assert_eq!(d.headings(), vec![(0, 1, "مقدمة".to_string())]);
        assert!(d.styles[0].bold && !d.styles[6].bold);
    }
    #[test]
    fn counts() {
        assert_eq!(Document::from_text("أب جد\n\nx").stats(), (6, 5, 2));
    }
    #[test]
    fn pages_and_replace() {
        assert_eq!(paginate([40.0; 3].into_iter(), 100.0), vec![(0, 0.0), (0, 40.0), (1, 0.0)]);
        let mut d = Document::from_text("قط و قط");
        assert_eq!(d.replace_all("قط", "أسد"), 2);
        assert_eq!(d.text.to_string(), "أسد و أسد");
        d.undo();
        assert_eq!(d.text.to_string(), "قط و قط");
    }
}
