// build.rs
fn main() {
    let manifest_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by Cargo"),
    );
    let material_library = manifest_dir.join("material-1.1.0/material.slint");
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("material-1.1.0").display()
    );

    let config = slint_build::CompilerConfiguration::new().with_library_paths(
        std::collections::HashMap::from([("material".to_string(), material_library)]),
    );
    slint_build::compile_with_config("ui/dashboard.slint", config)
        .expect("Slint UI compilation failed");
}
