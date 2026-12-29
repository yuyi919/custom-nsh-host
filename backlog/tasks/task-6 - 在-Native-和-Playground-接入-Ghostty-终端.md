---
id: TASK-6
title: 在 Native 和 Playground 接入 Ghostty 终端
status: To Do
assignee: []
created_date: '2026-12-29T17:37:07Z'
updated_date: '2026-12-29T17:46:49Z'
labels:
  - P0
  - ghostty
dependencies:
  - TASK-5
references:
  - playground/README.md
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-1 - 保留-NSH-0.10-并按组件集成-Ghostty.md
priority: high
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户需要独立于 Baldron OS 验证原生终端。从两份上游实现及官方 NSH 的能力确定兼容的分层，避免重复终端和默认拉起进程。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 真实 Ghostty 处理终端字节流、样式、光标与尺寸，Playground 演示可输入、收发输出和重置。
- [ ] #2 显式启动和关闭本地 PTY，验证资源释放、错误、非 ASCII 输出、旧宿主降级以及预构建加载。
<!-- AC:END -->
