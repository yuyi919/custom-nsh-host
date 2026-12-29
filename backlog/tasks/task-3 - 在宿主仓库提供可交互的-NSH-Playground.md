---
id: TASK-3
title: 在宿主仓库提供可交互的 NSH Playground
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T11:39:32Z'
updated_date: '2026-12-29T12:05:40Z'
labels: []
dependencies: []
references:
  - native/src/lib.rs
  - sdk/lib/bindings.mjs
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在宿主仓库就能开发和验证新的原生接入，避免为了演示修改 Baldron OS。延续 TASK-2 的实验成果并兼顾仍在使用的 Native 预构建。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 独立 NSH 应用可切换多个功能标签，真实演示 Fff、nsh-icon/Lucide 和具备权限的可选宿主能力。
- [ ] #2 Windows QuickSearch 保持按需，缺少特定模块时其余演示可继续使用。
- [ ] #3 仓库内有便捷启动方式与操作文档，无需修改应用仓库，默认不编译 Rust。
- [ ] #4 以真实宿主验证标签交互、结果与降级路径，记录覆盖范围。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
从已合并的 Wasmtime 实现出发，在 playground/ 内通过仓库 SDK、已发布预构建和本地或 CI 宿主生成接入。实现图标预览、Fff 文件查询、按需 QuickSearch、Wasm 及运行环境标签。验证真实 NSH 0.10 Native 的操作、缺失能力和目录错误，补启动与扩展说明。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
在 playground/ 实现图标、文件、Wasm 和宿主信息四页，支持发布包、main 的 Native 产物和本地解压目录。Linux NSH 0.10.0 真实窗口已分别验证旧预发布、Wasmtime 实验宿主和 main bd19adc。四个交互测试在每组均通过，另验了最小窗宽、复制 TSX、普通及 GC 两种 MoonBit 模块的实例复用与错误返回。待验证干净环境的下载和 Windows 路径。
<!-- SECTION:NOTES:END -->
