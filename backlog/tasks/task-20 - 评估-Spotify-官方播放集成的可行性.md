---
id: TASK-20
title: 评估 Spotify 官方播放集成的可行性
status: To Do
assignee: []
created_date: '2026-12-31T04:35:08Z'
updated_date: '2026-12-31T04:37:00Z'
labels: []
dependencies: []
references:
  - playground/src/Spotify.tsx
documentation:
  - research/PLAYBACK-AND-TRAY.md
  - research/SPOTISH.md
priority: low
type: spike
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
这是播放器方向的最低优先级。保留 TASK-16 的官方链接入口和 decision-8，通用播放器与桌面控制不依赖此项。以后启动评估时先复查当时的官方能力、政策和实际运行环境，再决定是否值得进一步接入。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 区分外部打开、设备遥控、窗口内试听与完整播放，标注所需账户、平台、授权条件和实测范围。
- [ ] #2 给出继续或维持现有入口的依据，明确与本地混音的边界。不能验证的能力保留为未知。
<!-- AC:END -->
