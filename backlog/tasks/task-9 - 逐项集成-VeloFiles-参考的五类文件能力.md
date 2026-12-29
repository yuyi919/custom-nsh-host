---
id: TASK-9
title: 逐项集成 VeloFiles 参考的五类文件能力
status: To Do
assignee: []
created_date: '2026-12-29T17:37:27Z'
updated_date: '2026-12-29T17:46:52Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-3 - 按最小文件能力独立实现-VeloFiles-参考功能.md
priority: low
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
按应用需要扩展原生工具。沿用已有按需搜索，逐项展示 Git、系统集成、目录分析、文件管理和预览，避免未授权的文件变更。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 五个功能子任务分别验证，均有原生入口、Playground 操作和旧宿主提示。
- [ ] #2 覆盖失败或受限情况并记录平台差异、性能和权限边界，保留原有搜索回归验证。
<!-- AC:END -->
