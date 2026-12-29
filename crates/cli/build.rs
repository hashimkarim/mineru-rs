fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The first thread of a Windows program has 1 MB of stack, and 8 MB on the
    // other systems, which documents that are nested deeply need.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
}
