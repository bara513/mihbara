use crate::{document::{Align, Document, List, Object, Setup}, objects::is_arabic};
use docx_rs::*;
use eframe::egui::Color32;
use std::{io::Write, path::Path};

pub fn docx(doc: &Document, path: &Path) -> Result<(), String> {
    // Word measures in twips: 15 per pixel
    let (pw, ph) = doc.setup.size();
    let m = (doc.setup.margin * 15.0) as i32;
    let (text_w, text_h) = (pw - 2.0 * doc.setup.margin, ph - 2.0 * doc.setup.margin);
    let mut out = Docx::new()
        .page_size((pw * 15.0) as u32, (ph * 15.0) as u32)
        .page_margin(PageMargin::new().top(m).bottom(m).left(m).right(m));
    for (id, format, text) in [(1, "bullet", "•"), (2, "decimal", "%1.")] {
        let level = Level::new(0, Start::new(1), NumberFormat::new(format), LevelText::new(text), LevelJc::new("left"))
            .indent(Some(720), Some(SpecialIndentType::Hanging(360)), None, None);
        out = out.add_abstract_numbering(AbstractNumbering::new(id).add_level(level))
            .add_numbering(Numbering::new(id, id));
    }
    for (n, size) in [(1, 40), (2, 32), (3, 28)] {
        out = out.add_style(Style::new(format!("Heading{n}"), StyleType::Paragraph)
            .name(format!("heading {n}")).size(size).bold());
    }
    let mut at = 0;
    for (i, para) in doc.paras.iter().enumerate() {
        match para.object.and_then(|id| doc.objects.get(id)) {
            Some(Object::Table { cols, cells }) => {
                let rows = cells.chunks((*cols).max(1)).map(|row| {
                    let mut row: Vec<TableCell> = row.iter()
                        .map(|t| TableCell::new().add_paragraph(Paragraph::new().add_run(Run::new().add_text(t))))
                        .collect();
                    if cells.first().is_some_and(|c| is_arabic(c)) { row.reverse(); }
                    TableRow::new(row)
                }).collect();
                out = out.add_table(Table::new(rows));
                at += 1;
                continue;
            }
            Some(Object::Image(png)) => {
                let (w, h) = image::load_from_memory(png).map(|i| (i.width(), i.height())).map_err(|e| e.to_string())?;
                // EMU: 9525 per pixel, limited to the 602 px text width and 931 px height
                let k = (text_w / w as f32).min(text_h / h as f32).min(1.0) * 9525.0;
                let pic = Pic::new(png).size((w as f32 * k) as u32, (h as f32 * k) as u32);
                out = out.add_paragraph(Paragraph::new().add_run(Run::new().add_image(pic)));
                at += 1;
                continue;
            }
            None => {}
        }
        let mut p = Paragraph::new();
        if para.level > 0 { p = p.style(&format!("Heading{}", para.level)); }
        p = match para.align {
            Align::Auto => p,
            Align::Left => p.align(AlignmentType::Left),
            Align::Center => p.align(AlignmentType::Center),
            Align::Right => p.align(AlignmentType::Right),
            Align::Justify => p.align(AlignmentType::Both),
        };
        if para.list != List::None {
            let id = if para.list == List::Bullet { 1 } else { 2 };
            p = p.numbering(NumberingId::new(id), IndentLevel::new(0));
        }
        let chars: Vec<char> = doc.text.line(i).chars().filter(|&c| c != '\n').collect();
        let mut from = 0;
        while from < chars.len() {
            let s = &doc.styles[at + from];
            let to = (from + 1..chars.len()).find(|&n| doc.styles[at + n] != *s).unwrap_or(chars.len());
            let mut run = Run::new().add_text(chars[from..to].iter().collect::<String>())
                .size((s.size * 2.0) as usize);
            if let Some(f) = &s.font { run = run.fonts(RunFonts::new().ascii(&**f).hi_ansi(&**f).cs(&**f)); }
            if s.color != [20; 3] { run = run.color(format!("{:02X}{:02X}{:02X}", s.color[0], s.color[1], s.color[2])); }
            if s.bold { run = run.bold(); }
            if s.italic { run = run.italic(); }
            if s.underline { run = run.underline("single"); }
            p = p.add_run(run);
            from = to;
        }
        at += chars.len() + 1;
        out = out.add_paragraph(p);
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    out.build().pack(file).map_err(|e| e.to_string())
}

/// PDF with one image per page (the text area, `w`×`h` pixels).
pub fn pdf(pages: &[Vec<Color32>], w: usize, h: usize, setup: Setup, path: &Path) -> std::io::Result<()> {
    // PDF points are 0.75 of a 96 dpi pixel
    let (pw, ph, m) = (setup.size().0 * 0.75, setup.size().1 * 0.75, setup.margin * 0.75);
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![];
    let mut object = |out: &mut Vec<u8>, body: &[u8]| {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n", offsets.len());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    let stream = |dict: String, data: &[u8]| {
        let mut s = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
        s.extend_from_slice(data);
        s.extend_from_slice(b"\nendstream");
        s
    };
    object(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: String = (0..pages.len()).map(|i| format!("{} 0 R ", 3 + 3 * i)).collect();
    object(&mut out, format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", pages.len()).as_bytes());
    for (i, px) in pages.iter().enumerate() {
        object(&mut out, format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw} {ph}] /Contents {} 0 R /Resources << /XObject << /P {} 0 R >> >> >>", 4 + 3 * i, 5 + 3 * i).as_bytes());
        object(&mut out, &stream(String::new(), format!("q {} 0 0 {} {m} {m} cm /P Do Q", pw - 2.0 * m, ph - 2.0 * m).as_bytes()));
        // premultiplied pixels composited over white
        let rgb: Vec<u8> = px.iter().flat_map(|c| {
            let white = 255 - c.a();
            [c.r().saturating_add(white), c.g().saturating_add(white), c.b().saturating_add(white)]
        }).collect();
        let data = miniz_oxide::deflate::compress_to_vec_zlib(&rgb, 6);
        let dict = format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode");
        object(&mut out, &stream(dict, &data));
    }
    let xref = out.len();
    let n = offsets.len() + 1;
    write!(out, "xref\n0 {n}\n0000000000 65535 f \n")?;
    for o in &offsets { write!(out, "{o:010} 00000 n \n")?; }
    write!(out, "trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n")?;
    std::fs::write(path, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn files_have_the_right_signatures() {
        let dir = std::env::temp_dir();
        let (d, p) = (dir.join("mihbara.docx"), dir.join("mihbara.pdf"));
        docx(&Document::from_text("مرحبا\nworld"), &d).unwrap();
        pdf(&[vec![Color32::TRANSPARENT; 4]], 2, 2, Setup::default(), &p).unwrap();
        assert!(std::fs::read(d).unwrap().starts_with(b"PK"));
        assert!(std::fs::read(p).unwrap().starts_with(b"%PDF"));
    }
}
