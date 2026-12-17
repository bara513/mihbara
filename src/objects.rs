//! Pictures and tables: each one occupies a paragraph of its own.
use crate::document::Object;
use cosmic_text::{Attrs, Buffer, Color, FontSystem, Metrics, Shaping, SwashCache};
use eframe::egui::Color32;
use std::{collections::HashMap, sync::Arc};

pub type Raster = (usize, usize, Vec<Color32>);
pub type Images = HashMap<(usize, usize, usize), (Arc<Vec<u8>>, Raster)>;

pub fn render(obj: &Object, fonts: &mut FontSystem, cache: &mut SwashCache, images: &mut Images,
              width: usize, max_h: usize, ink: [u8; 3], scale: f32) -> Raster {
    match obj {
        Object::Image(png) => images.entry((Arc::as_ptr(png) as usize, width, max_h)).or_insert_with(|| {
            let raster = image::load_from_memory(png).map(|img| {
                let img = img.to_rgba8();
                let k = (width as f32 / img.width() as f32).min(max_h as f32 / img.height() as f32).min(scale);
                let (w, h) = (((img.width() as f32 * k) as u32).max(1), ((img.height() as f32 * k) as u32).max(1));
                let small = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
                let px = small.pixels().map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3])).collect();
                (w as usize, h as usize, px)
            }).unwrap_or((1, 1, vec![Color32::RED]));
            (png.clone(), raster)
        }).1.clone(),
        Object::Table { cols, cells } => table(*cols, cells, fonts, cache, width, max_h, ink, scale),
    }
}

fn table(cols: usize, cells: &[String], fonts: &mut FontSystem, cache: &mut SwashCache,
         width: usize, max_h: usize, ink: [u8; 3], scale: f32) -> Raster {
    let cols = cols.clamp(1, 20);
    let (col_w, pad) = (width / cols, (4.0 * scale) as usize);
    let rtl = is_arabic(cells.first().map_or("", String::as_str));
    let color = Color32::from_rgb(ink[0], ink[1], ink[2]);
    let mut px: Vec<Color32> = vec![];
    let mut top = 0;
    for row in cells.chunks(cols) {
        let mut buffers: Vec<Buffer> = row.iter().map(|text| {
            let mut b = Buffer::new(fonts, Metrics::new(15.0 * scale, 20.0 * scale));
            b.set_size(fonts, Some(col_w.saturating_sub(2 * pad) as f32), None);
            b.set_text(fonts, text, &Attrs::new(), Shaping::Advanced);
            b.shape_until_scroll(fonts, false);
            b
        }).collect();
        let text_h = buffers.iter().flat_map(|b| b.layout_runs().map(|r| r.line_top + r.line_height))
            .fold(20.0 * scale, f32::max);
        let row_h = text_h.ceil() as usize + 2 * pad;
        if top + row_h + 1 > max_h { break; }
        px.resize(width * (top + row_h + 1), Color32::TRANSPARENT);
        for x in 0..col_w * cols {
            px[top * width + x] = color;
            px[(top + row_h) * width + x] = color;
        }
        for y in top..top + row_h {
            for c in 0..=cols { px[y * width + (c * col_w).min(width - 1)] = color; }
        }
        for (i, b) in buffers.iter_mut().enumerate() {
            let col = if rtl { cols - 1 - i } else { i };
            let (ox, oy) = ((col * col_w + pad) as i32, (top + pad) as i32);
            let h = px.len() / width;
            b.draw(fonts, cache, Color::rgb(ink[0], ink[1], ink[2]), |x, y, _, _, c| {
                let (x, y) = (x + ox, y + oy);
                if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < h {
                    let i = y as usize * width + x as usize;
                    px[i] = px[i].blend(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), c.a()));
                }
            });
        }
        top += row_h;
    }
    (width, px.len() / width, px)
}

pub fn is_arabic(s: &str) -> bool { s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) }

pub fn load_png(path: &std::path::Path) -> Result<Object, String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    let mut png = std::io::Cursor::new(vec![]);
    img.write_to(&mut png, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(Object::Image(Arc::new(png.into_inner())))
}
