//! Rust 与受限 C++ 之间的 FFI 契约（最小 HelloWorld 示例）。
//!
//! - `extern "Rust"`：实现在 `ffi` 的父模块（即本文件所在的 `bridge`），
//!   通过 `use crate::rust_hello;` 把 `main.rs` 的实现引入该模块；
//! - `unsafe extern "C++"`：`include!` 的头文件只用于生成代码的 static_assert 校验。
//!
//! TODO: 替换为具体数据结构时，在此登记不透明类型（type Xxx;）、
//!       工厂函数（fn xxx_new(...) -> UniquePtr<Xxx>）及带 # Safety 的指针函数。

use crate::rust_hello;

#[cxx::bridge]
pub mod ffi {
    extern "Rust" {
        /// 由 Rust 实现、C++ 调用的最小回调。
        fn rust_hello();
    }

    unsafe extern "C++" {
        include!("hello.h");

        /// 由 C++ 实现、Rust 调用：打印问候语并回调 rust_hello()。
        fn cpp_hello();
        /// 最小数据交互：传入两个整数，返回其和。
        fn cpp_add(a: i32, b: i32) -> i32;
    }
}
