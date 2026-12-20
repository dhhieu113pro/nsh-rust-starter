fn main() {
    // NSH handles packaged apps. Direct Cargo builds need a Windows icon resource.
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var_os("CARGO_FEATURE_DESKTOP").is_some()
    {
        println!("cargo:rerun-if-changed=assets/icons/vie-pos.ico");
        println!("cargo:rerun-if-changed=app.rc");
        embed_resource::compile_for("app.rc", ["vie-pos"], embed_resource::NONE)
            .manifest_required()
            .expect("failed to embed the Vie POS icon");
    }
}
