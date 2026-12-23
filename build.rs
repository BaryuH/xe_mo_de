use std::{collections::BTreeMap, env, fs, path::PathBuf};

// Each plugin exports Scene, NAME and PALETTE. File names are the public CLI IDs.
fn main() {
    println!("cargo:rerun-if-changed=src/themes");
    // Keep CLI numbers, cycle order and the PowerShell picker in the same order.
    println!("cargo:rerun-if-changed=THEMES.md");
    let mut plugins: BTreeMap<_, _> = fs::read_dir("src/themes")
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .map(|p| (p.file_stem().unwrap().to_str().unwrap().to_owned(), p))
        .collect();
    let guide = fs::read_to_string("THEMES.md").unwrap();
    let mut modules = String::new();
    let mut entries = String::new();
    for id in guide.lines().filter_map(|line| {
        line.strip_prefix("| `")?
            .split_once("` | ")
            .map(|(id, _)| id)
    }) {
        let file = plugins
            .remove(id)
            .unwrap_or_else(|| panic!("Unknown or duplicate scene in THEMES.md: {id}"));
        let src = env::current_dir().unwrap().join(file);
        modules.push_str(&format!("#[path={src:?}] mod {id};\n"));
        entries.push_str(&format!("Spec {{id:{id:?}, name:{id}::NAME, palette:{id}::PALETTE, init:|w,h| Box::new({id}::Scene::init(w,h))}},\n"));
    }
    assert!(
        plugins.is_empty(),
        "Scenes missing from THEMES.md: {:?}",
        plugins.keys()
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        format!("{modules}\npub static THEMES: &[Spec] = &[{entries}];"),
    )
    .unwrap();
}
