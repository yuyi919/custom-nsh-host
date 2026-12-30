---
id: TASK-13.2
title: 在后台启动本地 PTY
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T05:02:04Z'
updated_date: '2026-12-30T05:31:35Z'
labels: []
dependencies: []
references:
  - native/src/terminal.rs
  - playground/src/Terminal.tsx
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52685623819
  - >-
    https://github.com/yuyi919/custom-nsh-host/commit/c9848fdad171a31778e4a697137db355afbb8153
documentation:
  - playground/NATIVE.md
parent_task_id: TASK-13
priority: high
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
仅在用户明确启动且有进程权限时打开会话。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 启动和创建子进程不占用引擎线程，原构造器可继续使用。
- [x] #2 验证权限、重复点击、关闭、尺寸变化和真实终端 I/O。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
提取共享启动逻辑，新增异步入口，Playground 管理未完成操作，测真实终端与错误路径。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Rust 验证无授权与尺寸错误、重设尺寸和关闭。Linux 真实窗口验证换页关闭、PTY 收发、中文回读和子进程退出后尾部输出。命令构造一并进入后台，覆盖 Windows 注册表读取。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
新增 LocalPty.open，保留 new。启动中的界面防重复操作，按新尺寸接入，页面退出时释放晚到会话。Windows 与 Linux Native 的真实 PTY 测试通过。Linux 新包在混合负载中 7 轮均于首个 GC 实例完成前读到 Shell 回显。
<!-- SECTION:FINAL_SUMMARY:END -->
