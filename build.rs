use std::io::Write;
fn main() {
    // eigen icoon in de .exe (geen standaard Windows-icoon)
    embed_resource::compile("icoon.rc", embed_resource::NONE).manifest_optional().unwrap();
    // Leon-stukjes (stem\*.pcm, 16-bit mono 22050 Hz) in de .exe bakken
    let map = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("stem");
    println!("cargo:rerun-if-changed=stem");
    let mut namen: Vec<_> = std::fs::read_dir(&map).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |x| x == "pcm")).collect()).unwrap_or_default();
    namen.sort();
    let uit = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("stem_data.rs");
    let mut f = std::fs::File::create(uit).unwrap();
    writeln!(f, "static STEM: &[(&str, &[u8])] = &[").unwrap();
    for p in namen {
        let naam = p.file_stem().unwrap().to_string_lossy().to_string();
        writeln!(f, "    ({:?}, include_bytes!({:?})),", naam, p.to_string_lossy()).unwrap();
    }
    writeln!(f, "];").unwrap();
}
