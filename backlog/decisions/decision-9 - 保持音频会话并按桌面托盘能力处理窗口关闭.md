---
updated_date: '2026-12-30T19:24:35Z'
id: decision-9
title: 保持音频会话并按桌面托盘能力处理窗口关闭
date: '2026-12-30T19:15:12Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-17。此前音频页离开时销毁 AudioDeck。NSH 0.11.1 的 Tray.set 没有已注册反馈，GPUI 忽略 SetTray，Linux 桌面可能缺少 StatusNotifierWatcher。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
首次访问音频页才创建组件，随后切页只隐藏。Native 托盘可以恢复聚焦或退出。Windows 和 Linux 在首次托盘交互前保留任务栏入口，macOS 另有 Dock 恢复路径。GPUI 和无托盘环境请求最小化，不按回执超时自动关闭。窗口始终提供明确的退出入口。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
用户可以在其他标签继续播放。Windows 和 Linux 首次点击托盘图标或显示窗口菜单后，关闭才切换为隐藏。没有窗口管理器时最小化可能被忽略，此时窗口保持可达。托盘菜单退出、应用退出和卸载都会回收资源。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
无条件隐藏会在没有托盘的平台留下不可达进程。销毁窗口并重建会打断现有的播放器和其他会话。
<!-- SECTION:ALTERNATIVES:END -->

