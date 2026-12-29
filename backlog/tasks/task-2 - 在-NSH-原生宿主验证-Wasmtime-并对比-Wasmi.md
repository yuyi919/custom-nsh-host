---
id: TASK-2
title: 在 NSH 原生宿主验证 Wasmtime 并对比 Wasmi
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T09:25:35Z'
updated_date: '2026-12-29T09:29:05Z'
labels: []
dependencies: []
references:
  - research/WASM.md
  - native/src/wasm.rs
type: spike
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
沿用 TASK-1 的无导入、数字与线性内存接口。验证 Wasmtime 在 NSH 0.10 中运行 MoonBit wasm-gc 的可行性与成本。仅实验分支，不改应用、不发布、不决定正式引擎。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 保留 SDK 与原生声明、独立实例和资源限制，验证 GC、SIMD 及异常路径
- [ ] #2 Windows x64 与 Linux x64 Native 均有未发布的 CI 产物，记录构建时间与体积对照
- [ ] #3 Linux 真实 NSH 运行 TSX，核对 XXH32 与 MoonBit 两种产物的结果，并与 Wasmi 比较初始化与复用耗时，记录限制
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 确认 Rust、锁文件和发布条件，沿用 TASK-1 样本和 SDK。
2. 基于 Wasmtime 复用引擎、按实例设置限制，增加 GC、导出及燃料验证，更新三个锁文件。
3. 只构建 Windows 与 Linux x64 Native，在 Linux 用相同 TSX 和模块对照 Wasmi。
4. 区分初始化与重复调用、缓存与平台差异，记录实测证据和局限。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
已用 Wasmtime 51.0.2、Cranelift 和复制式 GC 替换实验分支的 Wasmi。每进程复用 Engine，构造时重新编译，实例独立。三个 Cargo 锁文件对 Linux 与 Windows x64 通过 metadata --locked，Linux cargo check --tests、SDK 7 项和 Python 8 项通过。
<!-- SECTION:NOTES:END -->
