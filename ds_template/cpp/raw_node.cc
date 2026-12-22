#include "ds_template/cpp/raw_node.h"

std::unique_ptr<RawNode> raw_node_new(int32_t value) {
    RawNode* node = new RawNode{value, nullptr};
    return std::unique_ptr<RawNode>(node);
}

int32_t raw_node_value(const RawNode& node) {
    return node.value;
}

void raw_node_set_value(RawNode& node, int32_t value) {
    node.value = value;
}

RawNode* raw_node_next(const RawNode& node) {
    return node.next;
}

void raw_node_link(RawNode& node, RawNode* next) {
    node.next = next;
}

void raw_node_unlink(RawNode& node) {
    node.next = nullptr;
}
