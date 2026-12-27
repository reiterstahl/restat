fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/restat.ico");
        r.set("ProductName", "restat");
        r.set("FileDescription", "restat");
        r.set("CompanyName", "Reiterstahl");
        r.compile().expect("recursos del ejecutable");
    }
    println!("cargo:rerun-if-changed=assets/restat.ico");
}
