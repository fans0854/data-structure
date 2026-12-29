# ds_template

Rust + 受限 C++11（通过 [cxx](https://cxx.rs) 桥接）的数据结构工程模板。模板本身就是一个可运行的**最小 HelloWorld**：演示 Rust ↔ C++ 的双向调用，复制后按 TODO 替换为具体数据结构即可。

项目仓库：<https://github.com/fans0854/data-structure>；本模板：<https://github.com/fans0854/data-structure/tree/main/ds_template>。

## 分工与目录

C++ 内容统一放在 `cpp/` 下：`cpp/include/` 放头文件（`.h`），`cpp/source/` 放实现（`.cpp`）；`build.rs` 通过 `.include("cpp/include")` 把头文件目录加入搜索路径。

| 位置 | 职责 |
| --- | --- |
| `cpp/include/hello.h` | 受限 C++11 头文件：声明暴露给 Rust 的函数 |
| `cpp/source/hello.cpp` | 受限 C++11 实现：打印问候并回调 Rust；不使用异常、RTTI、模板、继承、运算符重载与 STL 容器 |
| `src/bridge.rs` | `#[cxx::bridge]` 契约：登记 `extern "Rust"` 与 `unsafe extern "C++"` |
| `src/main.rs` | Rust 入口：实现 `rust_hello` 并发起双向调用 |
| `build.rs` | 用 `cxx_build::bridge` 生成胶水、编译 C++11 源码并监听变更 |

## 最小 HelloWorld：Rust ↔ C++ 双向交互

```rust
// src/bridge.rs
use crate::rust_hello; // extern "Rust" 按 cxx 规则解析为 ffi 的父模块 bridge

#[cxx::bridge]
pub mod ffi {
    extern "Rust" {
        fn rust_hello();
    }
    unsafe extern "C++" {
        include!("hello.h");
        fn cpp_hello();
        fn cpp_add(a: i32, b: i32) -> i32;
    }
}
```

```cpp
// cpp/include/hello.h
#pragma once
#include <cstdint>

void cpp_hello();
int32_t cpp_add(int32_t a, int32_t b);
```

```cpp
// cpp/source/hello.cpp
#include "hello.h"
#include "ds_template/src/bridge.rs.h" // cxx 生成，含 extern "Rust" 的 C++ 声明
#include <iostream>

void cpp_hello() {
    std::cout << "[C++] hello from C++" << std::endl;
    rust_hello(); // C++ 回调 Rust
}

int32_t cpp_add(int32_t a, int32_t b) {
    return a + b;
}
```

```rust
// src/main.rs
mod bridge;

fn rust_hello() {
    println!("[Rust] hello from Rust (called by C++)");
}

fn main() {
    println!("[Rust] cpp_add(2, 3) = {}", bridge::ffi::cpp_add(2, 3));
    bridge::ffi::cpp_hello();
}
```

运行：

```bash
cargo run
```

输出：

```text
[Rust] cpp_add(2, 3) = 5
[C++] hello from C++
[Rust] hello from Rust (called by C++)
```

注意 `#include "ds_template/src/bridge.rs.h"` 的前缀取 `Cargo.toml` 中的包名，复制模板改名时需同步修改这一行。

## 受限 C++ 与 cxx 边界

参考 [cxx Core concepts](https://cxx.rs/concepts.html) 与 [Built-in bindings](https://cxx.rs/bindings.html)：cxx 是 "intentionally restrictive and opinionated"，目标不是支持任意签名，而是圈出能给出强安全保证的子集。三条不过界：**templates、exceptions、arbitrary class hierarchies**。生成器不解析头文件，签名必须手写在桥里，`include!` 的头文件只用于生成代码的 `static_assert` 校验（宏、`#ifdef`、模板展开出的声明桥「看不见」）。

| 约束 | 要点 |
| --- | --- |
| 语言构造 | 禁模板、重载、运算符重载、继承/虚函数/RTTI、`T&&`、默认参数、变参、宏、`constexpr`/`volatile`、全局变量；构造用工厂函数返回 `UniquePtr<T>`，析构交给 `UniquePtr`；`#[cxx::bridge(namespace = "...")]` 支持 |
| 类型白名单 | 仅 primitive、`String`/`&str`、slice、`CxxString`、`Box`/`UniquePtr`/`SharedPtr`、`[T; N]`、`Vec`/`CxxVector`、裸指针、`fn` 指针、`Result`、shared struct/enum；`std::map`/`unordered_map`/`optional`/`variant`/`tuple`/`function` 等需摊平为 `Vec` 或做 opaque；`CxxString`/`CxxVector` 不可按值传；容器不能装 opaque；opaque 类型不能按值过界；shared enum 是 `#[repr(transparent)]` 结构，match 需 `_` 兜底 |
| 裸指针与回调 | 可用但带裸指针参数必须 `unsafe fn`（只返回裸指针不受限），须显式写 `const`/`mut`；`*mut &C`、`UniquePtr<*mut C>` 被拒；`fn(T) -> U` 仅 Rust→C++ 单向，`std::function`/lambda/闭包/trait object 用 opaque handle + 自由函数 |
| 异常与失败 | `Result` 仅可作返回类型且依赖 C++ 异常；未声明 `Result` 却抛异常 → `std::terminate`（需在 C++ 侧 catch 后映射成 `Result`）；`extern "Rust"` 返回 `Result` 在 C++ 侧抛 `rust::Error`，Rust panic 跨进 C++ 直接 abort；opaque C++ 类型不自动 `Send`/`Sync` |

C++ 标准固定为 **C++11**（`build.rs` 中 `-std=c++11`），与 cxx 生成的 C++11 风格胶水一致。

标准绕法：C++ 侧写薄 shim——非模板、函数名唯一、try/catch 收口、把 STL 与类体系摊平成白名单类型、工厂函数返回 `UniquePtr`，桥里只登记这一层「报关单」。本模板的 `cpp/include/` + `cpp/source/` 就是这层 shim 的位置；从不受控的第三方头文件自动摊出海量声明是 bindgen 的活，不是 cxx 的活。

## 注释与交接约定

所有源码均要求中文注释齐全，并按语言采用各自生态的标准注释格式：

| 语言 | 注释方式 | 约定 |
| --- | --- | --- |
| C++（`cpp/include/*.h`、`cpp/source/*.cpp`） | [Doxygen](https://www.doxygen.nl/manual/docblocks.html) | `/** @file ... @brief ... */` 文件头；函数用 `@brief` / `@param` / `@return` / `@note`；结构体成员用 `/**< ... */` 行尾注释 |
| Rust（`src/*.rs`、`build.rs`） | [rustdoc 官方推荐](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html) | `//!` 模块级文档、`///` 条目文档、`# Errors` / `# Safety` / `# Panics` 章节、文档内链接用 `[`Type`]`；函数内部实现说明用普通 `//` |

## 使用

```bash
cargo run
cargo test
cargo clippy --all-targets
cargo fmt --check
```

## 作为新数据结构工程的模板

1. 复制本目录（不含 `target/`），修改 `Cargo.toml` 中的 `name`，并同步修改 C++ 里的 `#include "<新包名>/src/bridge.rs.h"`（若仍保留 C++ 回调 Rust）。
2. 用具体头文件/实现替换 `cpp/include/hello.h`、`cpp/source/hello.cpp`，在 `build.rs` 更新 `.file(...)` 与 `rerun-if-changed`；头文件放 `cpp/include/`、实现放 `cpp/source/`，桥里直接写 `include!("xxx.h")`。
3. 在 `src/bridge.rs` 登记不透明类型与指针原语；在 `src/main.rs` 或改为 `src/lib.rs` 实现数据结构主体、所有权不变量、安全 API 与 Rust 单元测试，保持 `unsafe` 只出现在所有权交接处。
