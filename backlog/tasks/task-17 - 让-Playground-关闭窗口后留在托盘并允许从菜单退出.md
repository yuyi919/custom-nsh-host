---
id: TASK-17
title: 让 Playground 关闭窗口后留在托盘并允许从菜单退出
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T19:10:02Z'
updated_date: '2026-12-30T19:10:05Z'
labels: []
dependencies: []
references:
  - nsh/website/modules/nsh-desktop.md
priority: high
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户希望关闭窗口或浏览其他能力时仍能继续播放音频，可通过托盘恢复窗口或彻底退出。需保留无可用托盘平台的退出路径。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 受支持的桌面后端能隐藏和恢复主窗口，托盘菜单可显式退出，托盘不可用时不会留下不可达进程
- [ ] #2 切换标签与隐藏窗口保持同一播放器，退出释放资源，覆盖离线测试和平台限制
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 对照 NSH 0.11.1 桌面 API、平台实现和测试能力记录生命周期决策。
2. 使用托盘菜单和窗口隐藏语义，明确退出和退化行为。
3. 保留音频组件实例并验证跨页、恢复和退出。
<!-- SECTION:PLAN:END -->
