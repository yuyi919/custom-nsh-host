---
id: TASK-15.1
title: Roaring 稀疏分布式表示的原生引用与集合运算
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:47Z'
updated_date: '2026-12-30T19:37:01Z'
labels: []
dependencies: []
references:
  - native/src/storage/sdr.rs
parent_task_id: TASK-15
priority: high
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
提供不可变的特征位引用，避免每次重传稀疏集合。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 外部只能通过原生对象操作，支持交并差、重叠和相似度
- [x] #2 异步计算、维度校验、引用释放和空集语义均有测试
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 使用 NSH 类与不可变 RoaringBitmap，分离特征位与文档 ID。
2. 在有界工作池内执行批量运算。
3. 用原生和 JS 双端验证异常、销毁和引用复用。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 注册类型 Sdr，Rust 测试覆盖宽度、越界、容量、重复位、空集和独立释放。Linux Native 的 HybridSearch 实际调用 overlap、jaccard 和带引用的向量接口。类型回归检查防止引用退回无类型值。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
以不可变 Roaring 位图表示稀疏特征。JS 持有原生引用，批量集合运算在后台执行。空集对空集的 Jaccard 返回 null。
<!-- SECTION:FINAL_SUMMARY:END -->
