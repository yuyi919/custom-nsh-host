---
id: TASK-13.3
title: 将音频设备的初始化移至后台
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T05:02:06Z'
updated_date: '2026-12-30T05:31:37Z'
labels: []
dependencies: []
references:
  - native/src/audio/mod.rs
  - playground/src/Audio.tsx
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52685623819
  - >-
    https://github.com/yuyi919/custom-nsh-host/commit/c9848fdad171a31778e4a697137db355afbb8153
documentation:
  - playground/NATIVE.md
parent_task_id: TASK-13
priority: high
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
按需打开设备，保留解码、混音、设备回调分工与原播放入口。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 首播的设备探测、配置与启动在后台进行，保持权限和播放控制语义。
- [x] #2 停止、切页和替换请求不会因迟到的设备而误播，通过流式与本地音频测试。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
分离设备准备与播放，确保有效请求才能提交。验证无设备、取消、权限、本地和网络播放、混音连续性。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
真实窗口验证同一 JS 回合停止、未授权或无效换源、释放、顺序本地及分块 HTTP 播放。Rust 通过受控的异步完成时机验证驱动错误不会覆盖停止、替换或关闭。虚拟声卡连续性采集 115200 帧，静音帧为 0。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
新增三个异步播放入口，用 Later 登记顺序。旧命令可继续同步调用。Linux 虚拟设备验证两种本地播放、HTTP、循环和混音。Windows 运行器无默认输出设备，仅验证取消、参数及无设备错误，未验证硬件听感。
<!-- SECTION:FINAL_SUMMARY:END -->
