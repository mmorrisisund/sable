use std::process::Command;

fn main() {
    if std::env::var_os("CARGO_FEATURE_TAILWIND").is_some() {
        Command::new("./ui/css/tailwindcss.exe")
            .args([
                // ./tailwindcss.exe -i ./examples/viewer/app.css -o ./examples/viewer/out.css
                "-i",
                "./ui/css/app.in.css",
                "-o",
                "./ui/css/app.out.css",
            ])
            .status()
            .unwrap();
    }
}
