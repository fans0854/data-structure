// 最小示例实现：演示 Rust -> C++ -> Rust 的双向调用。
#include "hello.h"

// 由 cxx 生成，内含 bridge.rs 中 extern "Rust" 声明对应的 C++ 函数原型。
#include "ds_template/src/bridge.rs.h"

#include <iostream>

void cpp_hello() {
    std::cout << "[C++] hello from C++" << std::endl;
    // 回调 Rust 侧实现的 rust_hello()，完成一次最小双向交互。
    rust_hello();
}

int32_t cpp_add(int32_t a, int32_t b) {
    return a + b;
}
