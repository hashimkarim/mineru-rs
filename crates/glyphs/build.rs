fn main() {
    let folder = "../../vendor/freetype";
    println!("cargo:rerun-if-changed={folder}");
    println!("cargo:rerun-if-changed=src/face.c");
    let parts = [
        "autofit/autofit",
        "base/ftbase",
        "base/ftbbox",
        "base/ftbitmap",
        "base/ftdebug",
        "base/ftglyph",
        "base/ftinit",
        "base/ftmm",
        "base/ftsystem",
        "cff/cff",
        "psaux/psaux",
        "pshinter/pshinter",
        "psnames/psnames",
        "sfnt/sfnt",
        "smooth/smooth",
        "truetype/truetype",
        "type1/type1",
    ];
    cc::Build::new()
        .opt_level(3)
        .warnings(false)
        .include(folder)
        .include(format!("{folder}/include"))
        .define("FT2_BUILD_LIBRARY", None)
        .define("FT_CONFIG_MODULES_H", "\"modules.h\"")
        .define("FT_CONFIG_OPTIONS_H", "\"options.h\"")
        .files(parts.map(|part| format!("{folder}/src/{part}.c")))
        .file("src/face.c")
        .compile("glyphs");
}
