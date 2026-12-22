//! Rust 与受限 C++ 之间的 FFI 契约。
//!
//! 这里只声明类型与函数，不写实现；具体实现在 `cpp/raw_node.{h,cc}`。
//! 带原始指针参数的函数必须声明为 `unsafe fn`，由 `lib.rs` 中的安全封装
//! 负责保证调用前提。

#[cxx::bridge]
#[allow(clippy::missing_safety_doc)]
pub mod ffi {
    unsafe extern "C++" {
        include!("ds_template/cpp/raw_node.h");

        /// 不透明 C++ 类型：Rust 不能直接访问字段，只能通过下列函数操作。
        type RawNode;

        fn raw_node_new(value: i32) -> UniquePtr<RawNode>;
        fn raw_node_value(node: &RawNode) -> i32;
        fn raw_node_set_value(node: Pin<&mut RawNode>, value: i32);
        fn raw_node_next(node: &RawNode) -> *mut RawNode;
        /// # Safety
        ///
        /// `next` 必须是空指针或指向有效 `RawNode` 的指针，且其所有权可被链表接管。
        unsafe fn raw_node_link(node: Pin<&mut RawNode>, next: *mut RawNode);
        fn raw_node_unlink(node: Pin<&mut RawNode>);
    }
}
