---
id: TASK-22
title: 让 Folio 直接运行在自定义宿主并共享本机检索栈
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-31T09:41:51Z'
updated_date: '2026-12-31T09:42:11Z'
labels: []
dependencies: []
references:
  - research/LOCAL-SEARCH.md
  - playground/NATIVE.md
documentation:
  - examples/bookmarks/DECISIONS.md
  - examples/bookmarks/README.md
priority: high
type: feature
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-21 为隔离构建采用独立服务。现解除禁止修改宿主和锁文件的限制，统一存储与检索实现，保留既有归档和原生阅读体验。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 自定义桌面宿主通过 baldron-nsh-native 提供 Folio 日常存取、分层检索和显式链接，示例无平行存储服务。
- [ ] #2 说明宿主边界、存储演进、全文取舍并标明失效决策，保留可复验的原生体验。
- [ ] #3 按目标平台记录原生、锁、导出、打包及自定义宿主端到端验收结果。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 对照 decision-7 与书签实现，记录宿主、外围工具、冷热分层和全文取舍。
2. 先实现可复用目录与增量索引并校验 SDK，再让 Folio 接入和替换服务。
3. 在自定义桌面宿主上端到端验证，按平台核对锁、打包、导出、回归和审查结果。
<!-- SECTION:PLAN:END -->
