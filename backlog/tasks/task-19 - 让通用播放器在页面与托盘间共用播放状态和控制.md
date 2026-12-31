---
id: TASK-19
title: 让通用播放器在页面与托盘间共用播放状态和控制
status: To Do
assignee: []
created_date: '2026-12-31T04:35:08Z'
updated_date: '2026-12-31T04:37:00Z'
labels: []
dependencies: []
references:
  - playground/src/Audio.tsx
  - playground/src/Tray.ts
  - native/src/audio/mod.rs
documentation:
  - research/PLAYBACK-AND-TRAY.md
  - research/SPOTISH.md
priority: high
type: feature
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户优先要一个可独立使用的通用播放器。接手时先核对当前宿主、Playground、平台能力和已有测试，再确定这轮的最小范围。延续 TASK-7、TASK-8、TASK-13.3、TASK-17 的播放、按需初始化和可恢复关窗约束。通用功能无需 Spotify 账户、浏览器或服务。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 用户能在音频页开始播放，在支持的托盘暂停或继续，再回到页面看到同一音源、进度和状态。切页和隐藏不重建播放会话，退出释放资源。
- [ ] #2 本地文件和顺序流均有离线验证，不可定位的音源不提供错误的跳转操作。没有托盘或系统媒体控制时，窗口内仍可操作并显式退出。
<!-- AC:END -->
