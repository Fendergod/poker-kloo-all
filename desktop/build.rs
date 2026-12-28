use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn copy_web_files(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destination)?;

    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_text = name.to_string_lossy();

        if matches!(
            name_text.as_ref(),
            ".git" | ".github" | "desktop" | "poker-kloo-all-mario" | "SuperMario-backup" | "target"
        ) {
            continue;
        }

        let from = entry.path();
        let to = destination.join(&name);

        if entry.file_type()?.is_dir() {
            copy_web_files(&from, &to)?;
        } else if entry.file_type()?.is_file() {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(from, to)?;
        }
    }

    Ok(())
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repository_root = manifest_dir.parent().expect("desktop folder must be inside repository");
    let output = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("webroot");

    println!("cargo:rerun-if-changed=../");

    copy_web_files(repository_root, &output)
        .expect("Failed to copy Poker KLOO web assets into the executable");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = repository_root.join("3D").join("dice.ico");
        if icon.is_file() {
            let mut resource = winres::WindowsResource::new();
            resource.set_icon(icon.to_str().expect("icon path must be valid UTF-8"));
            resource.compile().expect("Failed to add Poker KLOO application icon");
        }
    }
}
