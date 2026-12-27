fn main() {
    println!("cargo:rerun-if-changed=src/native/window.cpp");
    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").file("src/native/window.cpp");
    match std::env::var("CARGO_CFG_TARGET_OS").unwrap().as_str() {
        "windows" => {
            println!("cargo:rustc-link-lib=user32");
            println!("cargo:rustc-link-lib=shell32");
        }
        "macos" => {
            build.flag("-xobjective-c++");
            println!("cargo:rustc-link-lib=framework=AppKit");
        }
        "linux" => println!("cargo:rustc-link-lib=dl"),
        _ => return,
    }
    build.compile("kaon_desktop");
}
