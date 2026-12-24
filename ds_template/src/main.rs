//! `ds_template` —— Rust + 受限 C++11（cxx）的最小 HelloWorld 模板。
//!
//! 演示 Rust ↔ C++ 双向交互：
//! 1. Rust 调用 C++ 的 `cpp_add` 并接收返回值；
//! 2. Rust 调用 C++ 的 `cpp_hello`，后者再回调 Rust 的 `rust_hello`。
//!
//! TODO: 替换为具体数据结构时，在此实现数据结构主体、所有权不变量、
//!       安全 API 与 Rust 单元测试，并保持中文注释齐全。

mod bridge;

// extern "Rust" 的实现由 bridge.rs 通过 use crate::rust_hello 引入。
fn rust_hello() {
    println!("[Rust] hello from Rust (called by C++)");
}

fn main() {
    println!("[Rust] cpp_add(2, 3) = {}", bridge::ffi::cpp_add(2, 3));
    bridge::ffi::cpp_hello();
}
