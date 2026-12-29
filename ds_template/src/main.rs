//! `ds_template` —— Rust + 受限 C++11（cxx）的最小 HelloWorld 模板。
//!
//! 演示 Rust ↔ C++ 双向交互：
//!
//! 1. Rust 调用 C++ 的 `cpp_add` 并接收返回值；
//! 2. Rust 调用 C++ 的 `cpp_hello`，后者再回调 Rust 的 `rust_hello`。
//!
//! TODO: 替换为具体数据结构时，在此实现数据结构主体、所有权不变量、
//! 安全 API 与 Rust 单元测试，并保持中文注释齐全。

mod bridge;

/// 由 C++ 侧 `cpp_hello()` 回调的 Rust 问候函数。
///
/// 其声明位于 `src/bridge.rs` 的 `extern "Rust"` 块中，由 cxx 生成对应的
/// C++ 函数原型供 `cpp/source/hello.cpp` 调用。
fn rust_hello() {
    println!("[Rust] hello from Rust (called by C++)");
}

/// 程序入口：演示 Rust 调用 C++ 及 C++ 回调 Rust。
fn main() {
    println!("[Rust] cpp_add(2, 3) = {}", bridge::ffi::cpp_add(2, 3));
    bridge::ffi::cpp_hello();
}
