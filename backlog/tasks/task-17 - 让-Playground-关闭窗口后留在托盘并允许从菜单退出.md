---
id: TASK-17
title: 让 Playground 关闭窗口后留在托盘并允许从菜单退出
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:10:02Z'
updated_date: '2026-12-30T19:45:03Z'
labels: []
dependencies: []
references:
  - playground/src/Tray.ts
  - research/PLAYBACK-AND-TRAY.md
  - playground/Tray.test.tsx
priority: high
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户希望关闭窗口或浏览其他能力时仍能继续播放音频，可通过托盘恢复窗口或彻底退出。需保留无可用托盘平台的退出路径。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 受支持的桌面后端能隐藏和恢复主窗口，托盘菜单可显式退出，托盘不可用时不会留下不可达进程
- [x] #2 切换标签与隐藏窗口保持同一播放器，退出释放资源，覆盖离线测试和平台限制
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 对照 NSH 0.11.1 桌面 API、平台实现和测试能力记录生命周期决策。
2. 使用托盘菜单和窗口隐藏语义，明确退出和退化行为。
3. 保留音频组件实例并验证跨页、恢复和退出。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
六种模拟平台组合验证关闭、状态保留、重新唤起和退出。在 Linux Native 0.11.1 隔离桌面通过 D-Bus 测试面板验证切页、隐藏、菜单及图标恢复，进度 1→4→9 秒。退出码 0，托盘撤销，音频流归零。详见 research/PLAYBACK-AND-TRAY.md。Windows 和 macOS 的实际物理托盘未验证。

另起无托盘服务的 Linux 桌面，首次关窗时实际最小化。18 次采样均为单一未暂停音频流。窗口管理器恢复后进度从 1 秒至 4 秒。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Native 提供显示窗口和退出菜单，播放器按需挂载并跨页保持。Windows 和 Linux 首次托盘交互前只最小化，GPUI 暂按最小化处理。侧栏提供独立的退出操作。
<!-- SECTION:FINAL_SUMMARY:END -->
