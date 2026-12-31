---
id: TASK-22.1
title: 在宿主存储层提供可复用的目录、显式关联与分层检索
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T09:42:08Z'
updated_date: '2026-12-31T10:01:01Z'
labels: []
dependencies: []
references:
  - native/src/storage
parent_task_id: TASK-22
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Folio 与后续记忆应用需要共享授权、异步工作线程、真值和可重建索引。参考 decision-7、TASK-21.3 及 d02510d。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SQLite 保留可追溯对象、业务字段、分层标签、双向查询的显式边、来源与操作者、软删除和单调修订号。
- [x] #2 按库、空间和编码版本隔离，增量追平并验证回退、重建、容量增长、空闲关闭、再打开与推荐。
- [x] #3 全文与 SDR 召回、融合及 SDK 异步入口可测，已有存储类保持兼容。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 从 SqliteStore 提取授权连接、FTS5 与分词复用点，沿用 StorePath、Managed、Sdr 与作业上限。
2. 建 LocalCatalog 命名空间，分离 SQLite 状态、不可变附件、组织关系和可重建检索，串行写入。
3. 将规范路径、映射增长和主动空闲回收移进 storage，按空间及版本验证位倒排、修订与回退。
4. 测试授权边界、异步接口、三模式、手动边、删除和重开，核对导出。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
实现 decision-18 至 20。Linux cargo test --manifest-path native/Cargo.toml --locked --lib 105 通过，5 项需要设备或外部工具的测试默认忽略。其中存储 36 项覆盖新旧声明、跨库与特征空间、位图扩容、回放、备份分叉、空闲关闭和双向查询。独立复查后为密集码分批刷写、应用槽上限、附件名隔离、取消、临时目录后台析构、作业限流和关联分页补强。三个锁的直接依赖均复用已锁版本。Python 13 和 Node 15 项通过。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
LocalCatalog 复用宿主授权、SQLite、Sdr 和工作线程预算，提供目录、CAS、组织关系、版本隔离的持久位倒排、内存 FTS5 和按需工具接缝。跨平台产物和运行期验收由 TASK-22.3 记录。
<!-- SECTION:FINAL_SUMMARY:END -->
