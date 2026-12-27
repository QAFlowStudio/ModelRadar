use std::{env, fs, path::PathBuf};

fn main() {
    // Tauri's Windows resource generation expects this icon even when
    // installer bundling is disabled. Generate a tiny valid ICO so a
    // separate binary asset is not required in the source tree.
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icons_dir = manifest_dir.join("icons");
    fs::create_dir_all(&icons_dir).expect("failed to create Tauri icons directory");

    let icon_path = icons_dir.join("icon.ico");
    if !icon_path.exists() {
        // ICO header + one 1x1, 32-bit BGRA image + AND mask.
        const ICON: [u8; 70] = [
            0, 0, 1, 0, 1, 0, // ICONDIR
            1, 1, 0, 0, 1, 0, 32, 0, 48, 0, 0, 0, 22, 0, 0, 0, // ICONDIRENTRY
            40, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 32, 0, // BITMAPINFOHEADER
            0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x35, 0x65,
            0xd8, 0xff, // BGRA pixel
            0, 0, 0, 0, // AND mask row
        ];
        fs::write(&icon_path, ICON).expect("failed to generate Windows icon");
    }

    println!("cargo:rerun-if-changed=build.rs");
    tauri_build::build()
}
