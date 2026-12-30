---
id: TASK-16
title: 在 Playground 提供独立的 Spotify 官方播放入口
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:51Z'
updated_date: '2026-12-30T19:45:04Z'
labels: []
dependencies: []
references:
  - playground/src/Spotify.tsx
  - research/PLAYBACK-AND-TRAY.md
priority: medium
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
本地音频解码器不能消费 Spotify 页面。用官方播放器由用户启动播放，兼顾不具备 EME 的原生环境。调研见 TASK-14。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 显式用户操作打开经过校验的官方链接且不接入 AudioDeck，也不读取凭据或自动请求音乐
- [x] #2 无网络测试覆盖无效地址和用户触发边界；说明播放位置、兼容性和未测试项
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 以独立页面接收用户粘贴的官方内容链接，规范化并严格限定 Spotify 主机及资源路径。
2. 仅在显式点击时将链接交给系统打开，遵循 NSH 能力，保留手动复制路径。
3. 用离线输入和组件测试覆盖，不请求受保护音频，文档说明外部播放器边界。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
在 NSH 0.10.0、0.11.1 上验证链接处理，离线拦截外部打开操作。整套 Linux Native 窗口测试通过。未连接真实服务、登录账号或播放受保护音频。可行性和限制见 research/PLAYBACK-AND-TRAY.md。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
支持 Spotify URI 与官方分享链接，校验后可预览、复制和显式打开。由客户端或官方网页处理播放，未实现内嵌流媒体。
<!-- SECTION:FINAL_SUMMARY:END -->
