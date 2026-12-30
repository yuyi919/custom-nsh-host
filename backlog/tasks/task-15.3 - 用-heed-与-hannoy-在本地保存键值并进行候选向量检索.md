---
id: TASK-15.3
title: 用 heed 与 hannoy 在本地保存键值并进行候选向量检索
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:49Z'
updated_date: '2026-12-30T19:05:20Z'
labels: []
dependencies: []
parent_task_id: TASK-15
priority: high
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
提供独立键值读写与向量搜索，验证按特征和文档 ID 的联合筛选，复用宿主工作线程约定。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 键值可读写和删除，向量索引支持构建、最近邻查询及按候选筛选
- [ ] #2 对空集合、错误维度、重复 ID、无效向量和生命周期有覆盖，LMDB 与 fff 隔离
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 实现应用目录隔离的 heed KV 和会话期向量索引。
2. 维护特征到文档的倒排表，按白名单和候选位图筛选 hannoy 查询。
3. 覆盖写入、重开、异常、空候选、销毁和检索路径。
<!-- SECTION:PLAN:END -->
