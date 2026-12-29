---
id: TASK-7.1
title: 本地文件解码、播放控制与输出设备
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:25Z'
updated_date: '2026-12-29T18:00:40Z'
labels:
  - P0
  - audio
dependencies:
  - TASK-5
references:
  - playground/README.md
parent_task_id: TASK-7
priority: high
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
文件试听需要准确状态和退出行为，避免单纯完成元数据探测就宣称能播放。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 支持本地常用格式的播放、暂停、继续、跳转、停止、音量、进度和结束状态。
- [ ] #2 验证有效和损坏样本、无输出设备的错误、重复操作、释放行为及 NSH 交互。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
实现 Symphonia 解码、重采样、CPAL 设备输出、播放控制和 NSH 权限。用合成信号、错误样本和隔离的 Linux 音频输出验证，Windows 运行同一套原生断言和 UI。
<!-- SECTION:PLAN:END -->
