# ds_template

Rust + 受限 C++（通过 [cxx](https://cxx.rs) 桥接）的数据结构工程模板。

## 分工

| 位置 | 职责 |
| --- | --- |
| `cpp/raw_node.{h,cc}` | 受限 C++（C++11，`-std=c++11`）：节点分配与原始指针操作；不使用异常、RTTI、模板、继承、运算符重载和 STL 容器；命名遵循 Rust 风格 |
| `src/bridge.rs` | `#[cxx::bridge]` 声明 FFI 契约，只列类型与函数 |
| `src/lib.rs` | 数据结构主体、所有权不变量、安全 API 与 Rust 单元测试 |
| `build.rs` | 用 `cxx_build::bridge` 编译 C++ 源码并监听文件变更 |

模板自带的 `Stack` 是一个最小演示：Rust 用 `UniquePtr<RawNode>` 持有整条链的所有权，C++ 只负责 `new`/`delete` 和 `next` 指针的连接与断开。

## 受限 C++ 与 cxx 边界

参考 [cxx Core concepts](https://cxx.rs/concepts.html) 与 [Built-in bindings](https://cxx.rs/bindings.html)：cxx 是 "intentionally restrictive and opinionated"，目标不是支持任意签名，而是圈出能给出强安全保证的子集。三条不过界：**templates、exceptions、arbitrary class hierarchies**。生成器不解析头文件，签名必须手写在桥里，`include!` 的头文件只用于生成代码的 `static_assert` 校验（宏、`#ifdef`、模板展开出的声明桥「看不见」）。

| 约束 | 要点 |
| --- | --- |
| 语言构造 | 禁模板、重载、运算符重载、继承/虚函数/RTTI、`T&&`、默认参数、变参、宏、`constexpr`/`volatile`、全局变量；构造用工厂函数返回 `UniquePtr<T>`，析构交给 `UniquePtr`；`#[cxx::bridge(namespace = "...")]` 支持 |
| 类型白名单 | 仅 primitive、`String`/`&str`、slice、`CxxString`、`Box`/`UniquePtr`/`SharedPtr`、`[T; N]`、`Vec`/`CxxVector`、裸指针、`fn` 指针、`Result`、shared struct/enum；`std::map`/`unordered_map`/`optional`/`variant`/`tuple`/`function` 等需摊平为 `Vec` 或做 opaque；`CxxString`/`CxxVector` 不可按值传；容器不能装 opaque；opaque 类型不能按值过界；shared enum 是 `#[repr(transparent)]` 结构，match 需 `_` 兜底 |
| 裸指针与回调 | 可用但带裸指针参数必须 `unsafe fn`（只返回裸指针不受限），须显式写 `const`/`mut`；`*mut &C`、`UniquePtr<*mut C>` 被拒；`fn(T) -> U` 仅 Rust→C++ 单向，`std::function`/lambda/闭包/trait object 用 opaque handle + 自由函数 |
| 异常与失败 | `Result` 仅可作返回类型且依赖 C++ 异常；未声明 `Result` 却抛异常 → `std::terminate`（需在 C++ 侧 catch 后映射成 `Result`）；`extern "Rust"` 返回 `Result` 在 C++ 侧抛 `rust::Error`，Rust panic 跨进 C++ 直接 abort；opaque C++ 类型不自动 `Send`/`Sync` |

C++ 标准固定为 **C++11**（`build.rs` 中 `-std=c++11`），与 cxx 生成的 C++11 风格胶水一致；模板代码只使用 `nullptr`、`std::unique_ptr` 与聚合初始化等 C++11 特性，不引入更高标准。

标准绕法：C++ 侧写薄 shim——非模板、函数名唯一、try/catch 收口、把 STL 与类体系摊平成白名单类型、工厂函数返回 `UniquePtr`，桥里只登记这一层「报关单」。本模板的 `cpp/` 就是这样的 shim；从不受控的第三方头文件自动摊出海量声明是 bindgen 的活，不是 cxx 的活。

## 使用

```bash
cargo test
cargo clippy --all-targets
```

## 作为新数据结构工程的模板

1. 复制本目录（不含 `target/`），修改 `Cargo.toml` 中的 `name`。
2. 在 `cpp/` 中增删受限 C++ 原语，同步更新 `src/bridge.rs` 的 `include!` 路径与函数声明。
3. 在 `src/lib.rs` 中实现数据结构主体与 Rust 测试用例，保持 `unsafe` 只出现在所有权交接处。
