fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let lib_path = std::path::Path::new(&out_dir).join("libpthread.a");
        // Empty GNU ar archive so -lpthread from unrar_sys resolves cleanly on Android (Bionic has pthread in libc).
        std::fs::write(&lib_path, b"!<arch>\n").unwrap();
        println!("cargo:rustc-link-search=native={out_dir}");
    }
}
