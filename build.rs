use std::process::Command;

fn main() {
    if std::env::var_os("CARGO_FEATURE_TAILWIND").is_some() {
        Command::new("./tailwindcss.exe")
            .args([
                // ./tailwindcss.exe -i ./examples/viewer/app.css -o ./examples/viewer/out.css
                "-i",
                "./examples/viewer/app.css",
                "-o",
                "./examples/viewer/out.css",
            ])
            .status()
            .unwrap();
    }
}
