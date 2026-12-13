use std::{fmt::Write as _, path::PathBuf, process::Command};

fn main() {
    if std::env::var_os("CARGO_FEATURE_TAILWIND").is_some() {
        Command::new("./src/ui/css/tailwindcss.exe")
            .args([
                "-i",
                "./src/ui/css/app.in.css",
                "-o",
                "./src/ui/css/app.out.css",
            ])
            .status()
            .unwrap();
    }

    let dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/icons/lucide");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("the icons file exists")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "svg").then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .collect();
    names.sort();

    let mut consts = String::new();

    for name in &names {
        let mut ident = name.replace("-", "_").to_ascii_uppercase();
        if ident.starts_with(|c: char| c.is_ascii_digit()) {
            ident.insert_str(0, "I_");
        }
        let svg = dir.join(format!("{name}.svg"));
        let path = svg.display().to_string();
        writeln!(consts, "pub const {ident}: &str = include_str!({path:?});").unwrap();
    }

    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("lucide.rs");
    std::fs::write(target, consts).unwrap();
}
