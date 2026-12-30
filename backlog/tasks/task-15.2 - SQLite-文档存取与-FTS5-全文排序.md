---
id: TASK-15.2
title: SQLite 文档存取与 FTS5 全文排序
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:48Z'
updated_date: '2026-12-30T19:05:11Z'
labels: []
dependencies: []
parent_task_id: TASK-15
priority: high
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
为中文和英文文档提供持久化、可参数化查询的本地入口，与文件名搜索保持分离。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 可以按 ID 写入、读取、更新及删除，全文搜索支持 BM25、中文短词与结果上限
- [ ] #2 读写遵守 NSH 目录授权，有持久性、错误路径和异步验证
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 以受限名称打开应用内 SQLite 存储，参数化文档读写并维护 FTS5。
2. 验证中英文 BM25、短词、原子更新、大小限制、关闭重开与异常输入。
3. 经过后台工作线程集成到原生导出和实际引擎测试。
<!-- SECTION:PLAN:END -->
