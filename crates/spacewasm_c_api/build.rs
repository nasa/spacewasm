//! Regenerates `include/spacewasm.h` from the Rust source with cbindgen when
//! the `codegen` feature is on. Without it this is a no-op, so ordinary builds
//! need no cbindgen and use the committed header.

fn main() {
    #[cfg(feature = "codegen")]
    generate_header();
}

#[cfg(feature = "codegen")]
fn generate_header() {
    use std::env;
    use std::path::Path;

    let crate_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let crate_dir = Path::new(&crate_dir);
    let header = crate_dir.join("include").join("spacewasm.h");

    // Rerun when the header inputs change. cbindgen reads the whole crate, but
    // these are the files that shape the public surface + rendering.
    println!("cargo:rerun-if-changed=cbindgen.toml");
    println!("cargo:rerun-if-changed=src");

    let config = cbindgen::Config::from_file(crate_dir.join("cbindgen.toml"))
        .expect("failed to read cbindgen.toml");

    cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_config(config)
        .generate()
        .expect("cbindgen failed to generate the C header")
        // `write_to_file` is content-aware: it leaves the file untouched (and
        // its mtime unchanged) when the output is identical, so regenerating
        // does not trigger a rebuild loop.
        .write_to_file(&header);
}
