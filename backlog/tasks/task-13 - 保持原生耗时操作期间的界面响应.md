---
id: TASK-13
title: 保持原生耗时操作期间的界面响应
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T05:01:47Z'
updated_date: '2026-12-30T05:34:49Z'
labels: []
dependencies: []
references:
  - native/src
  - playground/src
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52685623819
  - >-
    https://github.com/yuyi919/custom-nsh-host/commit/c9848fdad171a31778e4a697137db355afbb8153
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
- [x] #1 三个场景均接入 Playground，重复请求、切页和失败可安全处理。
- [x] #2 记录运行边界，通过独立审查与目标构建，用同口径的宿主测量验证交互。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
先按场景拆分，复用 NSH 的后台执行能力并限制并发。逐项验证代码、绑定、权限与资源释放。独立审查后运行 Windows Native、Linux Native 和 Windows GPUI 开发构建并复测计时。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
独立审查发现命令创建会读取系统环境、延迟错误可能覆盖取消状态，以及加载时编辑输入会回写旧结果。已将命令准备移入工作线程、统一同步和异步的换源顺序并检查输入是否仍匹配。第二次独立复核未发现新的阻断项。

NSH 0.11.1 的 Windows Native、Linux Native 和 Windows GPUI 开发构建均成功，三个上传产物的 SHA-256 校验通过。Linux Native 74 项 Rust 及 10 项窗口测试通过。Windows Native 65 项 Rust 和 3 项 QuickSearch 通过，2 项环境测试忽略，10 项窗口测试通过，无默认声卡，仅覆盖无设备处理。GPUI 只核对构建和包。两端 Native 的五项异步签名一致。用临时打包的 SDK 在 Linux 完成离线安装、两次 setup、真实导入与运行。未创建发布。

在 Linux Native 额外用 7 轮窗口比较前后版本，混合负载中从发起工作到读出 Shell 回显的中位数从 586 ms 降至 48 ms。用同一新宿主交替运行新旧 SDK 复核编译时间。另以临时测试副本延迟 PTY 结果 1.4 秒并重复触发，确认单次启动、切页后释放、最新网格尺寸生效。Wasm 编译期间改写输入或切页不会覆盖新状态。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
根据 TASK-12 和 ADR 6，把 Wasm 实例化、启动 PTY 和音频设备交给有界工作线程。保留旧接口和即时控制。三个子任务均已验收，完成独立审查、三项 CI 构建、兼容性和 Linux 交互测量。引擎线程仍同步执行导出调用、内存复制、权限与本地路径检查和显式停止。未改动消费应用，未合并或发布。
<!-- SECTION:FINAL_SUMMARY:END -->
