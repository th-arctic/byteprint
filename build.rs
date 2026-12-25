fn main() {
    cc::Build::new()
        .file("c_core/analyzer.c")
        .compile("analyzer");

    // Link libm (for log2f) on Unix platforms where it isn't linked by default
    #[cfg(unix)]
    println!("cargo:rustc-link-lib=m");

    println!("cargo:rerun-if-changed=c_core/analyzer.c");
    println!("cargo:rerun-if-changed=c_core/analyzer.h");
}