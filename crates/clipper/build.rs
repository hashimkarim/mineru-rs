fn main() {
    let folder = "../../vendor/clipper";
    println!("cargo:rerun-if-changed={folder}");
    cc::Build::new()
        .cpp(true)
        .opt_level(3)
        .files([format!("{folder}/clipper.cpp"), format!("{folder}/offset.cpp")])
        .flag_if_supported("-std=c++14")
        .compile("clipper");
}
