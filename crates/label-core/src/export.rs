//! Exports : PDF multi-pages à taille réelle, SVG, et bitmaps pour l'aperçu.

use anyhow::{anyhow, Result};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;

/// 1 mm en points PDF.
const MM_TO_PT: f32 = 72.0 / 25.4;

fn parse(svg: &str) -> Result<usvg::Tree> {
    let opt = usvg::Options::default();
    usvg::Tree::from_str(svg, &opt).map_err(|e| anyhow!("SVG invalide : {e}"))
}

/// Assemble des pages SVG (A4) en un seul PDF, à l'échelle 1:1.
pub fn pages_to_pdf(pages: &[String], page_w_mm: f32, page_h_mm: f32) -> Result<Vec<u8>> {
    let mut alloc = Ref::new(1);
    let catalog_id = alloc.bump();
    let tree_id = alloc.bump();
    let (w, h) = (page_w_mm * MM_TO_PT, page_h_mm * MM_TO_PT);
    let mut pdf = Pdf::new();
    let mut page_ids = Vec::new();
    let mut chunks = Vec::new();
    let mut bodies = Vec::new();
    for svg in pages {
        let tree = parse(svg)?;
        let (chunk, svg_ref) = svg2pdf::to_chunk(&tree, svg2pdf::ConversionOptions::default())
            .map_err(|e| anyhow!("conversion PDF : {e}"))?;
        let mut map = HashMap::new();
        let chunk = chunk.renumber(|old| *map.entry(old).or_insert_with(|| alloc.bump()));
        let svg_ref = *map
            .get(&svg_ref)
            .ok_or_else(|| anyhow!("référence SVG perdue"))?;
        let page_id = alloc.bump();
        let content_id = alloc.bump();
        page_ids.push(page_id);
        chunks.push(chunk);
        bodies.push((page_id, content_id, svg_ref));
    }
    pdf.catalog(catalog_id).pages(tree_id);
    pdf.pages(tree_id)
        .kids(page_ids.iter().copied())
        .count(page_ids.len() as i32);
    let name = Name(b"S1");
    for (page_id, content_id, svg_ref) in &bodies {
        let mut page = pdf.page(*page_id);
        page.media_box(Rect::new(0.0, 0.0, w, h));
        page.parent(tree_id);
        page.contents(*content_id);
        page.resources().x_objects().pair(name, *svg_ref);
        page.finish();
        let mut c = Content::new();
        c.transform([w, 0.0, 0.0, h, 0.0, 0.0]).x_object(name);
        pdf.stream(*content_id, &c.finish());
    }
    for c in &chunks {
        pdf.extend(c);
    }
    Ok(pdf.finish())
}

/// Image RGBA (non prémultipliée) d'un SVG, à `px_per_mm` pixels par millimètre.
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn rasterize(svg: &str, px_per_mm: f32) -> Result<Bitmap> {
    let tree = parse(svg)?;
    // usvg convertit les unités « mm » en px à 96 dpi
    let scale = px_per_mm * 25.4 / 96.0;
    let size = tree.size();
    let (wpx, hpx) = (
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    );
    let mut pix = tiny_skia::Pixmap::new(wpx.max(1), hpx.max(1))
        .ok_or_else(|| anyhow!("taille d'image invalide"))?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pix.as_mut(),
    );
    let mut rgba = pix.take();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Ok(Bitmap {
        width: wpx.max(1),
        height: hpx.max(1),
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout, render, LabelData};
    #[test]
    fn pdf_two_pages() {
        let d = LabelData::default();
        let labels = vec![&d];
        let pages: Vec<String> = layout::paginate(&[20], 0)
            .iter()
            .map(|p| {
                render::page_svg(
                    p,
                    &labels,
                    &Default::default(),
                    render::PageMode::Print,
                    false,
                )
            })
            .collect();
        assert_eq!(pages.len(), 2);
        let pdf = pages_to_pdf(&pages, 210.0, 297.0).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        let bmp = rasterize(&pages[0], 2.0).unwrap();
        assert_eq!(bmp.width, 420);
    }
}
