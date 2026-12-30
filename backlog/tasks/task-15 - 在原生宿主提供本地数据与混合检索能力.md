---
id: TASK-15
title: 在原生宿主提供本地数据与混合检索能力
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:46Z'
updated_date: '2026-12-30T19:05:10Z'
labels: []
dependencies: []
priority: high
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
为应用提供可独立使用的 SQLite、Roaring SDR 与基于 heed 和 hannoy 的本地向量索引，让文档检索可在后台完成，避免在应用内进行原生构建。技术依据见 TASK-14。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 各原生能力可在同一宿主和 SDK 中导入并能组合检索
- [ ] #2 Playground、有界后台执行、独立审查和跨平台验证有记录
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 在 dev 分支实现可独立使用的原生数据类型和有界后台操作。
2. 聚合 SDK、Playground、持续集成与文档。
3. 独立评审，分别记录本地和远程平台结果；同项两次失败则隔离并记录重试。
<!-- SECTION:PLAN:END -->
