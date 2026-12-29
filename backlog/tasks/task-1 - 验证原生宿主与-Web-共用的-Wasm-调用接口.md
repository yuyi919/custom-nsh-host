---
id: TASK-1
title: 验证原生宿主与 Web 共用的 Wasm 调用接口
status: Done
assignee: []
created_date: '2026-12-29T08:44:40Z'
updated_date: '2026-12-29T09:19:30Z'
labels: []
dependencies: []
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
先在独立分支验证无宿主导入的通用 Wasm 模块，明确与完整 WebAssembly、WASI 的边界。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 同一模块验证实例状态、整数调用和线性内存读写
- [x] #2 验证原生资源限制与 Web 降级，记录未覆盖平台
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
对照 Wasmi 与 Chromium，注册 NSH 类，提供 SDK 共用入口；检查锁文件、声明和负例。实验不发布。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
选择 Wasmi 2.0.6 与浏览器 WebAssembly 共用无 imports 模块。Linux 原生 Rust 4 项、SDK 7 项、Python 打包 8 项通过。NSH 0.10.0 从 SDK tarball 构建真实 TSX，Chromium 验证持久实例和内存拷贝。首轮 Windows release 在测试无限循环启动函数时触发栈溢出，改为 portable-dispatch，保留原燃料限制与反例。待验证 https://github.com/yuyi919/custom-nsh-host/actions/runs/52486561358 和 Linux 宿主实调。

最终以 89f74a9 和 Actions 52487849977 为准。Windows x64 与 Linux x64 Native 均构建成功，Windows release 的 6 个 native 测试包含 4 个 Wasm 测试，覆盖声明、SIMD、实例隔离与资源限制。SDK 7 项、Python 8 项通过。Chromium 156 和本轮 Linux 宿主都通过打包 SDK 计数器、XXH32 四组对照和普通 MoonBit 270 次 AST 校验。GC 版在 Chromium 与独立 Wasmtime 各通过 270 次，Wasmi 无法加载。未在 Windows 窗口、macOS、GPUI 或 CLI 实测。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
实验接口与验证已完成。共用普通 wasm，原生使用 Wasmi portable-dispatch 和 SIMD。复测入口 ci/smoke_wasm.py，临时 FFI 实验结论见 research/WASM.md。未发布 SDK 或宿主，未更改应用。
<!-- SECTION:FINAL_SUMMARY:END -->
