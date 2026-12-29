---
id: TASK-3
title: 在宿主仓库提供可交互的 NSH Playground
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T11:39:32Z'
updated_date: '2026-12-29T12:10:08Z'
labels: []
dependencies: []
references:
  - native/src/lib.rs
  - sdk/lib/bindings.mjs
  - playground/Playground.test.tsx
documentation:
  - playground/README.md
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在宿主仓库就能开发和验证新的原生接入，避免为了演示修改 Baldron OS。延续 TASK-2 的实验成果并兼顾仍在使用的 Native 预构建。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 独立 NSH 应用可切换多个功能标签，真实演示 Fff、nsh-icon/Lucide 和具备权限的可选宿主能力。
- [x] #2 Windows QuickSearch 保持按需，缺少特定模块时其余演示可继续使用。
- [x] #3 仓库内有便捷启动方式与操作文档，无需修改应用仓库，默认不编译 Rust。
- [x] #4 以真实宿主验证标签交互、结果与降级路径，记录覆盖范围。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
从已合并的 Wasmtime 实现出发，在 playground/ 内通过仓库 SDK、已发布预构建和本地或 CI 宿主生成接入。实现图标预览、Fff 文件查询、按需 QuickSearch、Wasm 及运行环境标签。验证真实 NSH 0.10 Native 的操作、缺失能力和目录错误，补启动与扩展说明。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
在 playground/ 实现图标、文件、Wasm 和宿主信息四页，支持发布包、main 的 Native 产物和本地解压目录。Linux NSH 0.10.0 真实窗口已分别验证旧预发布、Wasmtime 实验宿主和 main bd19adc。四个交互测试在每组均通过，另验了最小窗宽、复制 TSX、普通及 GC 两种 MoonBit 模块的实例复用与错误返回。待验证干净环境的下载和 Windows 路径。

干净运行器分别验证 https://github.com/yuyi919/custom-nsh-host/actions/runs/52516964745 (Linux) 和 https://github.com/yuyi919/custom-nsh-host/actions/runs/52517191727 (Windows)。各自通过 --ci 下载并校验 main bd19adc 的 Native，再分别对该份解压目录和 0.0.3-dev.50217152568 执行 check、build、test，共通过 16 次窗口用例。Windows 验证了 zwcs 匹配、空查询不触发应用枚举，搜索 Command Prompt 后才加载列表。临时验证流程未并入项目，CI 只新增 3 项无桌面的产物选择和完整性测试。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
独立的 NSH Playground 已在 feat/host-playground 完成。图标、Fff、可选 QuickSearch、Wasm 读写与 GC、MoonBit AST、运行诊断均可通过真实宿主演示。Windows 与 Linux x64 Native 已验证。旧预发布缺少 Wasm 时可继续使用其他页面。无需编译 Rust，未发布 SDK 或修改 Baldron OS。
<!-- SECTION:FINAL_SUMMARY:END -->
