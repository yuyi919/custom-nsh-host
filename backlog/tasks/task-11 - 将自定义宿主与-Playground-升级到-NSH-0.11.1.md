---
id: TASK-11
title: 将自定义宿主与 Playground 升级到 NSH 0.11.1
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T03:00:36Z'
updated_date: '2026-12-30T03:09:02Z'
labels:
  - nsh
  - upgrade
dependencies: []
references:
  - https://github.com/longbridge/nsh/releases/tag/v0.11.1
  - prepare.py
  - playground/run.mjs
documentation:
  - research/NATIVE-MODULES.md
priority: high
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在 feat/native-modules 上对齐 NSH 正式标签、构建锁、运行时注册和官方 CLI。上游 Ghostty 目前只声明 NSH 0.10 依赖，需验证组件兼容，同时避免与已发布旧宿主混用。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 桌面、GPUI、独立原生模块的依赖图仅使用固定的 NSH 0.11.1 核心，保留现有模块和类型导出。
- [ ] #2 Playground 与 CI 使用匹配的 CLI 和 Native 运行时，清楚提示旧版本边界，验证构建、绑定和实际原生调用。
- [ ] #3 验证 Linux 与 Windows Native 的真实窗口及 Windows GPUI 构建，复核 SDK 和文档，记录审查结果及未覆盖的平台。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
先比对正式标签源码、官方二进制和 Ghostty、图标依赖。尽量仅调整依赖声明，对三套 Cargo 锁检查同源性，验证准备脚本可重复执行。按所选宿主检查官方 CLI，保留历史 SDK 配对路径。跑依赖图、Rust、脚本、SDK 和真实 NSH 窗口测试，触发 Windows、Linux Native 与 Windows GPUI 开发构建。由独立子代理复审，更新版本依据、使用方式和实测范围。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
上游 v0.11.1 对应 9b9260cd8ce04e797729e424c6188f79715bce85。固定官方 Linux、Windows CLI 校验值。richerfu 的 nsh-ghostty 0.10.0 暂无兼容新版，准备阶段用已校验的本地副本适配两个正常依赖，逐一比对 20 份 Rust 文件均未改变。连续运行两次 prepare.py 的上游工作区差异相同。桌面、GPUI 和独立原生库各在 Windows x64、Linux x64 和 macOS ARM64 解析到单份本地 0.11.1 核心。Linux 常规测试通过 62 项，留出 5 项环境用例。Python、Node 各 12 项通过。Web 组件核验后在 Chromium 得到 Wasm result 41 42 42。复审指出相对 NSH_BIN 和同版本 nightly，已统一检查和启动的路径并补充版本测试。旧版 CLI 可正常打包，旧宿主和新版 CLI 混用会在写入绑定前终止。
<!-- SECTION:NOTES:END -->
