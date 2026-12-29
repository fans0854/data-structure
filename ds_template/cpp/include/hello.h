/**
 * @file hello.h
 * @brief 最小 cxx 示例的 C++ 侧接口：暴露给 Rust 的函数声明。
 *
 * 分层约定：
 * - 本目录（cpp/include/）只放受限 C++11 头文件，cpp/source/ 放实现；
 * - 不使用异常、RTTI、模板、继承、运算符重载与 STL 容器；
 * - 命名向 Rust 看齐：类型 UpperCamelCase，函数与字段 snake_case；
 * - 声明需与 src/bridge.rs 中 unsafe extern "C++" 的签名一致，
 *   cxx 生成器不解析本头文件，只将其 #include 进胶水代码做 static_assert 校验。
 */
#pragma once

#include <cstdint>

/**
 * @brief 打印 C++ 侧问候语，并通过 cxx 生成的桥接头回调 Rust 的 rust_hello()。
 * @note C++ 回调 Rust 的实现见 cpp/source/hello.cpp。
 */
void cpp_hello();

/**
 * @brief 计算两个 32 位有符号整数之和（最小数据交互示例）。
 * @param a 第一个加数（对应 Rust 的 i32）。
 * @param b 第二个加数（对应 Rust 的 i32）。
 * @return a 与 b 的和；溢出行为与 C++ int32_t 加法一致。
 */
int32_t cpp_add(int32_t a, int32_t b);
