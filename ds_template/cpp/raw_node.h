#pragma once

#include <cstdint>
#include <memory>

// 受限 C++ 层：只提供节点内存与原始指针操作，不承载数据结构逻辑。
// 约定：不使用异常、RTTI、模板、继承、运算符重载与 STL 容器；
//       类型用 UpperCamelCase，函数与字段用 snake_case，与 Rust 风格一致。
struct RawNode {
    int32_t value;
    RawNode* next;
};

// 所有权交给 Rust 的 UniquePtr<RawNode>，由 C++ 的 delete 释放。
std::unique_ptr<RawNode> raw_node_new(int32_t value);

// 下面的函数只读写已存在的节点；node 用引用表示非空，next 可以是 nullptr。
int32_t raw_node_value(const RawNode& node);
void raw_node_set_value(RawNode& node, int32_t value);
RawNode* raw_node_next(const RawNode& node);
void raw_node_link(RawNode& node, RawNode* next);
void raw_node_unlink(RawNode& node);
