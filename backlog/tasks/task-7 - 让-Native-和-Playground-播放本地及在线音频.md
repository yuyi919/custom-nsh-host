---
id: TASK-7
title: 让 Native 和 Playground 播放本地及在线音频
status: To Do
assignee: []
created_date: '2026-12-29T17:37:07Z'
updated_date: '2026-12-29T17:46:50Z'
labels:
  - P0
  - audio
dependencies:
  - TASK-5
references:
  - playground/README.md
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-2 - 音频由同一个输出时钟驱动本地和网络播放.md
priority: high
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
应用侧期望一个可复用的播放接口，使用预构建宿主直接运行，支持流式输入且无需桌面应用仓库参与。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 本地与在线两个子任务完成，Playground 可操作、显示状态和报错，缺失模块的宿主仍能运行。
- [ ] #2 Windows 和 Linux Native 具备绑定和验证证据，区分解码、设备输出与真实扬声器听感。
<!-- AC:END -->
