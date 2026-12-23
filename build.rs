use std::{env, fs, path::PathBuf};

// Each plugin exports Scene, NAME and PALETTE. File names are the public CLI IDs.
fn main() {
    println!("cargo:rerun-if-changed=src/themes");
    let mut paths: Vec<_> = fs::read_dir("src/themes")
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    paths.sort();
    let mut modules = String::new();
    let mut entries = String::new();
    for file in paths {
        let id = file.file_stem().unwrap().to_str().unwrap();
        let src = env::current_dir().unwrap().join(&file);
        modules.push_str(&format!("#[path={src:?}] mod {id};\n"));
        entries.push_str(&format!("Spec {{id:{id:?}, name:{id}::NAME, palette:{id}::PALETTE, init:|w,h| Box::new({id}::Scene::init(w,h))}},\n"));
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        format!("{modules}\npub static THEMES: &[Spec] = &[{entries}];"),
    )
    .unwrap();
}
