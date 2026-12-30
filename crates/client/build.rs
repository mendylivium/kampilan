//! Icon ng laro sa Windows.
fn main() {
    println!("cargo:rerun-if-changed=../../packaging/kampilan.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../../packaging/kampilan.ico").set("ProductName", "Kampilan").set("FileDescription", "Kampilan");
        r.compile().expect("icon");
    }
}
