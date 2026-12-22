fn main() {
    cxx_build::bridge("src/bridge.rs")
        .file("cpp/raw_node.cc")
        .flag_if_supported("-std=c++11")
        .compile("ds_template");

    println!("cargo:rerun-if-changed=src/bridge.rs");
    println!("cargo:rerun-if-changed=cpp/raw_node.h");
    println!("cargo:rerun-if-changed=cpp/raw_node.cc");
}
