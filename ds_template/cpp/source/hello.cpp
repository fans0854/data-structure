/**
 * @file hello.cpp
 * @brief 最小 cxx 示例的 C++ 侧实现，演示 Rust -> C++ -> Rust 双向调用。
 *
 * 遵循 C++11 与受限 C++ 约定，不含任何数据结构逻辑。
 */
#include "hello.h"

/** @brief 由 cxx 构建期生成，内含 bridge.rs 中 extern "Rust" 对应的 C++ 函数原型。 */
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
