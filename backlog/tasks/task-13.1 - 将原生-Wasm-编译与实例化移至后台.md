---
id: TASK-13.1
title: 将原生 Wasm 编译与实例化移至后台
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T05:02:01Z'
updated_date: '2026-12-30T05:17:40Z'
labels: []
dependencies: []
references:
  - native/src/wasm.rs
  - sdk/lib/wasm.mjs
  - playground/src/Wasm.tsx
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
- [ ] #1 普通 Wasm 和 WasmGC 初次编译时引擎仍能推进定时器。
- [ ] #2 错误不回退到同步重试，验证旧宿主、并发限制和资源释放。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
新增有界原生工厂并由 SDK 探测使用。验证生成的声明、旧接口、错误、GC 样例和切页清理。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
本地 NSH 0.11.1 Linux Native 实测普通与 GC 解析、内存读写、释放，Chromium 运行 Web 包得到 41 42 42。并发发起 8 次 GC 实例化，2 次成功、6 次 busy，期间 5 ms 定时器持续触发，结束后可重新加载。SDK 测试覆盖旧宿主及异步拒绝不重试。
<!-- SECTION:NOTES:END -->
