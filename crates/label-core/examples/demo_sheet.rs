//! Génère une planche de démonstration : `cargo run -p label-core --example demo_sheet -- sortie`
use label_core::{export, layout, render::PageMode, Catalog, LabelData, Project};

fn main() -> anyhow::Result<()> {
    let out = std::env::args().nth(1).unwrap_or_else(|| "demo".into());
    std::fs::create_dir_all(&out)?;
    let cat = Catalog::embedded();
    let mut p = Project::default();
    for (code, n) in [
        ("10200", 1),
        ("10100", 2),
        ("13108", 1),
        ("10902", 1),
        ("13912", 1),
        ("40101", 1),
        ("56100", 1),
        ("11600", 3),
        ("10301", 2),
        ("11300", 2),
        ("10201", 3),
    ] {
        let (b, m, c) = cat.find_code(code, None).expect("code inconnu");
        p.add(LabelData::from_catalog(b, m, c), n);
    }
    let mut custom = LabelData::default();
    custom.brand = "Sunlu".into();
    custom.title = "PLA+ 2.0".into();
    custom.family = "PLA+".into();
    custom.code = "SL-04".into();
    custom.color_name = "Bleu ciel".into();
    custom.hex = vec!["#7EC8E3".into()];
    p.add(custom, 1);
    p.save(std::path::Path::new(&format!("{out}/projet.json")))?;
    let pages = p.pages_svg(PageMode::Print, false);
    for (i, s) in pages.iter().enumerate() {
        std::fs::write(format!("{out}/page-{}.svg", i + 1), s)?;
        let bmp = export::rasterize(&p.pages_svg(PageMode::Print, true)[i], 6.0)?;
        let f = std::fs::File::create(format!("{out}/page-{}.rgba", i + 1))?;
        use std::io::Write;
        let mut w = std::io::BufWriter::new(f);
        w.write_all(&bmp.rgba)?;
        println!("page {} : {}x{}", i + 1, bmp.width, bmp.height);
    }
    std::fs::write(
        format!("{out}/planches.pdf"),
        export::pages_to_pdf(&pages, layout::PAGE_W, layout::PAGE_H)?,
    )?;
    Ok(())
}
