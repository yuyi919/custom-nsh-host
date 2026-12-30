---
id: TASK-12
title: 调研 NSH 0.11.1 宿主的引擎线程占用
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T05:00:33Z'
updated_date: '2026-12-30T05:15:28Z'
labels: []
dependencies: []
references:
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119
  - native/src/lib.rs
  - >-
    https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-core/src/element/ambient.rs#L1941
documentation:
  - backlog/decisions/decision-6 - 耗时启动放入有界工作线程，交互控制保留同步语义.md
  - research/THREADING.md
priority: high
type: spike
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
延续 TASK-2、TASK-6、TASK-7、TASK-8、TASK-9。对照上游执行模型和真实窗口，区分请求交给后台的时间与实际处理时间，识别影响输入、绘制或定时器的同步操作。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 梳理各模块执行位置、开销与已有的并发界限。
- [x] #2 用同一预构建宿主测量代表性操作并记录优化取舍。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
核对 NSH 0.11.1 的 async 轮询位置和源码。用同一 Linux Native 包在真实窗口中计时，在用户操作、Promise 返回和完成之间记录定时器心跳，分开统计冷启动和复用，再按场景选取后台工作。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
基线为 run 52672550119，Linux x64 Native、虚拟显示器和 PulseAudio。7 个独立窗口各加载两次 MoonBit 两种产物。普通 Wasm / WasmGC 首次返回中位 126.52 / 234.23 ms，等待期间 5 ms 定时器均为 0 次。热调用 0.22 / 0.24 ms。5 万项分析与 Fff 首搜耗时 160 / 248 ms，期间定时器中位 32 / 45 次。PTY 启动 10.88 ms、音频首播 16.12 ms，均同步。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
确认 NSH 0.11.1 桌面引擎轮询 async fn 的位置。核对各模块并在 Linux x64 预构建包验证 7 轮。ADR 6 采用按场景限制并发的工作线程，TASK-13 承接三处启动优化。此样本不代表物理设备和 Windows 延迟。
<!-- SECTION:FINAL_SUMMARY:END -->
