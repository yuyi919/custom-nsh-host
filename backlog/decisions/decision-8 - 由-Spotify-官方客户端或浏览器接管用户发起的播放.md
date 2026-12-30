---
id: decision-8
title: 由 Spotify 官方客户端或浏览器接管用户发起的播放
date: '2026-12-30T19:06:56Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-14、TASK-16。Spotify 页面没有交给本地解码器的公开音频流。实测 Linux NSH WebView 支持 Media Source 但未暴露 EME。官方播放器和内容使用还有账户、地区及开发者政策限制。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Playground 只接受明确支持的 Spotify 资源，重建 HTTPS 官方链接，经用户点击才交给系统。与 AudioDeck、混音和其他音源分开。离线测试不打开外部应用或访问媒体。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
由官方页面或客户端处理登录、实际播放和内容可用性。此次没有窗口内完整播放或遥控承诺，也不需要将访问令牌交给 Playground。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Embed 在缺少加密媒体时可能只有短试听。Web Playback SDK 需要合规浏览器和授权。Connect 远程控制需要注册应用、用户授权及 Premium 设备，可后续独立评估。
<!-- SECTION:ALTERNATIVES:END -->

