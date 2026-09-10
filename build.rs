fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/app-icon.ico");
        println!("cargo:rerun-if-changed=assets/app.manifest");
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon_with_id("assets/app-icon.ico", "1");
        resource.set_manifest_file("assets/app.manifest");
        resource
            .compile()
            .expect("failed to compile Windows application resources");
    }
}
