---
id: TASK-13.1
title: 将原生 Wasm 编译与实例化移至后台
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T05:02:01Z'
updated_date: '2026-12-30T05:34:49Z'
labels: []
dependencies: []
references:
  - native/src/wasm.rs
  - sdk/lib/wasm.mjs
  - playground/src/Wasm.tsx
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52685623819
  - >-
    https://github.com/yuyi919/custom-nsh-host/commit/c9848fdad171a31778e4a697137db355afbb8153
documentation:
  - research/THREADING.md
parent_task_id: TASK-13
priority: high
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
保持 Web 和 Native 使用同一 SDK，复用实例的短调用仍是同步的。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 普通 Wasm 和 WasmGC 初次编译时引擎仍能推进定时器。
- [x] #2 错误不回退到同步重试，验证旧宿主、并发限制和资源释放。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
新增有界原生工厂并由 SDK 探测使用。验证生成的声明、旧接口、错误、GC 样例和切页清理。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
本地 NSH 0.11.1 Linux Native 实测普通与 GC 解析、内存读写、释放，Chromium 运行 Web 包得到 41 42 42。并发发起 8 次 GC 实例化，2 次成功、6 次 busy，期间 5 ms 定时器持续触发，结束后可重新加载。SDK 测试覆盖旧宿主及异步拒绝不重试。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
新增 WasmInstance.instantiate，SDK 优先探测异步方法。保留 Web API、旧构造器和同步调用。Linux 预构建中普通与 GC 加载返回中位数均为 0.08 ms，7 个独立窗口的等待期间均有计时器触发。验证编译时编辑、切页、过载恢复和新旧 SDK。Windows 与 Linux Native 的 Wasm 窗口测试通过。
<!-- SECTION:FINAL_SUMMARY:END -->
