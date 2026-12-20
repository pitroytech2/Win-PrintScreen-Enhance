fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winres::WindowsResource::new();
        if std::path::Path::new("assets/app_icon.ico").exists() {
            res.set_icon("assets/app_icon.ico");
        }
        res.set("CompanyName", "PitroyTech");
        res.set("FileDescription", "Win PrintScreen Enhance");
        res.set("ProductName", "Win PrintScreen Enhance");
        res.set("OriginalFilename", "WinPrintScreenEnhance.exe");
        res.set("LegalCopyright", "Copyright (c) 2026 PitroyTech");
        res.set("Comments", "PaddleOCR PP-OCRv6 Tiny and dekthedev PP-OCRv5 VI Synth (compressed), Apache 2.0.");
        res.compile().expect("Windows icon and version resources");
    }
}
