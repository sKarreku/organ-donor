fn main() {
    println!("cargo:rerun-if-changed=art/icon.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("art/icon.ico").set("ProductName", "ORGAN DONOR").set("FileDescription", "ORGAN DONOR Setup").set("LegalCopyright", "sKarreku");
        if let Err(e) = r.compile() { println!("cargo:warning=no icon: {e}") }      // (needs the Windows SDK's rc.exe)
    }
}
