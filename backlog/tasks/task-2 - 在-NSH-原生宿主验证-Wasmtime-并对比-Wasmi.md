---
id: TASK-2
title: 在 NSH 原生宿主验证 Wasmtime 并对比 Wasmi
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T09:25:35Z'
updated_date: '2026-12-29T10:08:11Z'
labels: []
dependencies: []
references:
  - research/WASM.md
  - native/src/wasm.rs
documentation:
  - research/WASMTIME.md
type: spike
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
沿用 TASK-1 的无导入、数字与线性内存接口。验证 Wasmtime 在 NSH 0.10 中运行 MoonBit wasm-gc 的可行性与成本。仅实验分支，不改应用、不发布、不决定正式引擎。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 保留 SDK 与原生声明、独立实例和资源限制，验证 GC、SIMD 及异常路径
- [x] #2 Windows x64 与 Linux x64 Native 均有未发布的 CI 产物，记录构建时间与体积对照
- [x] #3 Linux 真实 NSH 运行 TSX，核对 XXH32 与 MoonBit 两种产物的结果，并与 Wasmi 比较初始化与复用耗时，记录限制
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

8059611 已触发双平台 Native 构建 https://github.com/yuyi919/custom-nsh-host/actions/runs/52491401586，prerelease=false。Linux 本地 7 项 Rust 测试、格式及 Clippy 通过。MoonBit 0.1.20261218 复编后两个模块的 SHA-256 均与上次一致。独立 Rust 探针使用相同桥，每种产物各验证 1200 次长输入并每 100 次触发 GC。

Windows release 测试步骤通过。原 Linux 系统依赖安装超过 15 分钟，已在同一 8059611 仅重建 Linux（52493988257，关闭发布）。隔离空 target 离线独立构建精简引擎及其依赖，两个构建轮次为 Wasmi 46.48 和 44.64 秒、Wasmtime 262.75 和 237.30 秒，非完整宿主。TSX 计时另含首棵 AST 验证，以覆盖 Wasmi 默认的延迟翻译。

Linux 和 Windows 两份 Wasmtime Native 均来自 8059611。52491401586 的 Windows job 162390313072 成功，原 Linux 依赖安装停滞，使用同提交 52493988257 成功产物后取消冗余 Linux。各平台的 native-modules.json 与 Wasmi 相同。手动 Windows 测试先发现 npm 命令缺少 .cmd，b277e62 修复后 52497218764 成功，3a892db 移除临时验证入口并恢复原 CI。两端实际 SDK 计数器和普通、GC 各 270 次均通过，Linux 另验 XXH32 四组与 18 项边界。Chromium 156 复测两种 AST 与 XXH32 也通过。构建与运行的设置、差异和局限已记录到 research/WASMTIME.md。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
实验分支以 Wasmtime 51.0.2 验证了 NSH 0.10.0 的既有 SDK / Native 接口。Linux 与 Windows 实际 TSX、Chromium 的两种 MoonBit 各 270 次通过。两端可执行文件增加约 8 MiB。Linux 普通模块首次构造到首棵 AST 约 216 ms，复用实例后 9 例整组约 1.03 ms。编译开销与进程启动需要单独评估，宿主尚未缓存 Module。未发布、未更改应用，未测 Windows 性能、macOS、GPUI 和定制 CLI。
<!-- SECTION:FINAL_SUMMARY:END -->
