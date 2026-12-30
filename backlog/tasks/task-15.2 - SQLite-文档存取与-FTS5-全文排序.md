---
id: TASK-15.2
title: SQLite 文档存取与 FTS5 全文排序
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:48Z'
updated_date: '2026-12-30T19:37:03Z'
labels: []
dependencies: []
references:
  - native/src/storage/sqlite.rs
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
- [x] #1 可以按 ID 写入、读取、更新及删除，全文搜索支持 BM25、中文短词与结果上限
- [x] #2 读写遵守 NSH 目录授权，有持久性、错误路径和异步验证
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 以受限名称打开应用内 SQLite 存储，参数化文档读写并维护 FTS5。
2. 验证中英文 BM25、短词、原子更新、大小限制、关闭重开与异常输入。
3. 经过后台工作线程集成到原生导出和实际引擎测试。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
原生测试覆盖短汉字、英文、排序、写入及重开、权限、回滚和读写配额。Linux Native 上实际运行中文短语。独立审查后处理 Windows 日志在两次文件检查之间被 SQLite 删除的情况。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
SqliteStore 在授权的应用子目录中提供按 ID 存取、删除和 FTS5 短语查询。BM25 低分优先，返回类型由 NSH 导出。不接受调用方的 SQL。
<!-- SECTION:FINAL_SUMMARY:END -->
