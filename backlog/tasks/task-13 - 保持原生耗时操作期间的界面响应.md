---
id: TASK-13
title: 保持原生耗时操作期间的界面响应
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T05:01:47Z'
updated_date: '2026-12-30T05:15:30Z'
labels: []
dependencies: []
references:
  - native/src
  - playground/src
documentation:
  - backlog/decisions/decision-6 - 耗时启动放入有界工作线程，交互控制保留同步语义.md
  - research/THREADING.md
priority: high
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
根据 TASK-12，优先让 Wasm 编译、PTY 启动、音频设备初始化离开引擎线程。保留适合同步调用的短操作与旧宿主兼容路径。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 三个场景均接入 Playground，重复请求、切页和失败可安全处理。
- [ ] #2 记录运行边界，通过独立审查与目标构建，用同口径的宿主测量验证交互。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
先按场景拆分，复用 NSH 的后台执行能力并限制并发。逐项验证代码、绑定、权限与资源释放。独立审查后运行 Windows Native、Linux Native 和 Windows GPUI 开发构建并复测计时。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
独立审查发现命令创建会读取系统环境、延迟错误可能覆盖取消状态，以及加载时编辑输入会回写旧结果。已将命令准备移入工作线程、统一同步和异步的换源顺序并检查输入是否仍匹配。第二次独立复核未发现新的阻断项。
<!-- SECTION:NOTES:END -->
