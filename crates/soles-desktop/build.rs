fn main() {
    println!("cargo:rerun-if-changed=assets/soles_icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/soles_icon.ico");
        resource.set("ProductName", "SOLES");
        resource.set("FileDescription", "SOLES · Tu dinero, sin vueltas");
        resource.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        resource.set("CompanyName", "eddydktslorp");
        resource.set("LegalCopyright", "Copyright (c) 2026 eddydktslorp");
        resource
            .compile()
            .expect("no se pudo incrustar el icono y los metadatos de Windows");
    }
}
