use std::fs;

fn main() {
    let mut build = cc::Build::new();

    let dir = "src/aes_core";

    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) == Some("c") {
            build.file(path);
        }
    }

    build.compile("aes_core")
}