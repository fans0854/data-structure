// 最小示例头文件：C++ 暴露给 Rust 的两个函数。
// 命名遵循 Rust 风格；不使用异常、RTTI、模板、继承与 STL 容器。
#pragma once

#include <cstdint>

// 打印问候语，并通过 cxx 生成的桥接头回调 Rust 侧的 rust_hello()。
void cpp_hello();

// 最小数据交互：传入两个整数，返回其和。
int32_t cpp_add(int32_t a, int32_t b);
