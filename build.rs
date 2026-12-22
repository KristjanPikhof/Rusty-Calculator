fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/rusty-calculator.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/rusty-calculator.ico")
            .set("ProductName", "Rusty Calculator")
            .set("FileDescription", "Rusty Calculator")
            .compile_for(env!("CARGO_PKG_NAME"))?;
    }
    Ok(())
}
