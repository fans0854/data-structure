//! `ds_template` —— Rust + 受限 C++（cxx）的数据结构工程模板。
//!
//! 分工约定：
//!
//! - `cpp/`：受限 C++，仅负责节点分配与原始指针读写（unsafe 边界），
//!   命名与规范向 Rust 看齐（类型 UpperCamelCase，函数/字段 snake_case）。
//! - `src/bridge.rs`：用 `#[cxx::bridge]` 声明 FFI 契约，不写业务逻辑。
//! - `src/lib.rs`：数据结构主体、所有权不变量、安全 API 与 Rust 单元测试。
//!
//! 本模板以最小链表栈 [`Stack`] 演示上述边界；后续实现链表、队列、树、图、
//! 排序等时，复制本工程并替换 `RawNode` 与数据结构主体即可。

pub mod bridge;

use bridge::ffi;
use cxx::UniquePtr;

/// 以 C++ `RawNode` 为存储节点的栈（演示模板）。
///
/// # 所有权不变量
///
/// `head` 持有的 `UniquePtr<RawNode>` 代表整条链：链上后续节点由前一个节点的
/// `next` 原始指针指向，所有权随链隐式传递；出栈时用 `UniquePtr::from_raw`
/// 将 `next` 重新纳入 Rust 的 RAII 管理，因此节点最终都会被 `delete`。
pub struct Stack {
    head: Option<UniquePtr<ffi::RawNode>>,
    len: usize,
}

impl std::fmt::Debug for Stack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stack").field("len", &self.len).finish()
    }
}

impl Stack {
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }

    pub fn push(&mut self, value: i32) {
        let mut node = ffi::raw_node_new(value);
        if let Some(old_head) = self.head.take() {
            // 交出旧头节点的所有权，交给新节点的 next 指针持有。
            let old_head_ptr = old_head.into_raw();
            // SAFETY: old_head_ptr 由刚刚的 into_raw 得到，是指向有效 RawNode 的指针。
            unsafe { ffi::raw_node_link(node.pin_mut(), old_head_ptr) };
        }
        self.head = Some(node);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<i32> {
        let mut head = self.head.take()?;
        let node = head.as_ref()?;
        let value = ffi::raw_node_value(node);
        let next = ffi::raw_node_next(node);
        ffi::raw_node_unlink(head.pin_mut());
        if !next.is_null() {
            // SAFETY: next 由链表所有权不变量保证是堆上有效的 RawNode，且此处接管其所有权。
            self.head = Some(unsafe { UniquePtr::from_raw(next) });
        }
        self.len -= 1;
        Some(value)
    }

    pub fn peek(&self) -> Option<i32> {
        let head = self.head.as_ref()?.as_ref()?;
        Some(ffi::raw_node_value(head))
    }

    pub fn replace_top(&mut self, value: i32) -> Option<i32> {
        let old = ffi::raw_node_value(self.head.as_ref()?.as_ref()?);
        let head = self.head.as_mut()?.pin_mut();
        ffi::raw_node_set_value(head, value);
        Some(old)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let mut stack = Stack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.peek(), None);
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn push_and_pop_are_lifo() {
        let mut stack = Stack::new();
        stack.push(10);
        stack.push(20);
        stack.push(30);
        assert_eq!(stack.len(), 3);
        assert_eq!(stack.peek(), Some(30));
        assert_eq!(stack.pop(), Some(30));
        assert_eq!(stack.pop(), Some(20));
        assert_eq!(stack.pop(), Some(10));
        assert_eq!(stack.pop(), None);
        assert!(stack.is_empty());
    }

    #[test]
    fn replace_top_updates_head_only() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.replace_top(99), Some(2));
        assert_eq!(stack.pop(), Some(99));
        assert_eq!(stack.pop(), Some(1));
    }

    #[test]
    fn interleaved_push_pop_keeps_invariants() {
        let mut stack = Stack::new();
        for value in 0..128 {
            stack.push(value);
        }
        for expected in (64..128).rev() {
            assert_eq!(stack.pop(), Some(expected));
        }
        assert_eq!(stack.len(), 64);
        for value in 128..192 {
            stack.push(value);
        }
        let mut expected: Vec<i32> = (128..192).rev().collect();
        expected.extend((0..64).rev());
        for value in expected {
            assert_eq!(stack.pop(), Some(value));
        }
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn drop_releases_remaining_chain() {
        {
            let mut stack = Stack::new();
            for value in 0..64 {
                stack.push(value);
            }
            assert_eq!(stack.pop(), Some(63));
            // 离场时 Drop 应释放剩余 63 个节点。
        }
        let fresh = Stack::new();
        assert!(fresh.is_empty());
    }
}
