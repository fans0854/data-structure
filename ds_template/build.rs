//! 构建脚本：用 cxx_build 生成 FFI 胶水并编译受限 C++11 源码。
//!
//! 目录约定：C++ 内容统一放在 `cpp/` 下，`cpp/include/` 放头文件（`.h`），
//! `cpp/source/` 放实现（`.cpp`）。
//!
//! TODO: 替换为具体数据结构工程时，修改 `.file(...)` 与 `rerun-if-changed`
//! 指向新的 C++ 源码。
fn main() {
    cxx_build::bridge("src/bridge.rs")
        .include("cpp/include")
        .file("cpp/source/hello.cpp")
        // 项目统一使用 C++11，与 cxx 生成的 C++11 风格胶水保持一致。
        .flag_if_supported("-std=c++11")
        .compile("ds_template");

    println!("cargo:rerun-if-changed=src/bridge.rs");
    println!("cargo:rerun-if-changed=cpp/include/hello.h");
    println!("cargo:rerun-if-changed=cpp/source/hello.cpp");
}
