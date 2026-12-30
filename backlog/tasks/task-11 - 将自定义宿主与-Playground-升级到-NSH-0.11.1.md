---
id: TASK-11
title: 将自定义宿主与 Playground 升级到 NSH 0.11.1
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T03:00:36Z'
updated_date: '2026-12-30T03:52:59Z'
labels:
  - nsh
  - upgrade
dependencies: []
references:
  - https://github.com/longbridge/nsh/releases/tag/v0.11.1
  - prepare.py
  - playground/run.mjs
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52668564049
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52670371920
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-5 - 在-NSH-0.11.1-上复用-Ghostty-的已发布源码.md
priority: high
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在 feat/native-modules 上对齐 NSH 正式标签、构建锁、运行时注册和官方 CLI。上游 Ghostty 目前只声明 NSH 0.10 依赖，需验证组件兼容，同时避免与已发布旧宿主混用。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 桌面、GPUI、独立原生模块的依赖图仅使用固定的 NSH 0.11.1 核心，保留现有模块和类型导出。
- [x] #2 Playground 与 CI 使用匹配的 CLI 和 Native 运行时，清楚提示旧版本边界，验证构建、绑定和实际原生调用。
- [x] #3 验证 Linux 与 Windows Native 的真实窗口及 Windows GPUI 构建，复核 SDK 和文档，记录审查结果及未覆盖的平台。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
先比对正式标签源码、官方二进制和 Ghostty、图标依赖。尽量仅调整依赖声明，对三套 Cargo 锁检查同源性，验证准备脚本可重复执行。按所选宿主检查官方 CLI，保留历史 SDK 配对路径。跑依赖图、Rust、脚本、SDK 和真实 NSH 窗口测试，触发 Windows、Linux Native 与 Windows GPUI 开发构建。由独立子代理复审，更新版本依据、使用方式和实测范围。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
上游 v0.11.1 对应 9b9260cd8ce04e797729e424c6188f79715bce85。固定官方 Linux、Windows CLI 校验值。richerfu 的 nsh-ghostty 0.10.0 暂无兼容新版，准备阶段用已校验的本地副本适配两个正常依赖，逐一比对 20 份 Rust 文件均未改变。连续运行两次 prepare.py 的上游工作区差异相同。桌面、GPUI 和独立原生库各在 Windows x64、Linux x64 和 macOS ARM64 解析到单份本地 0.11.1 核心。Linux 常规测试通过 62 项，留出 5 项环境用例。Python、Node 各 12 项通过。Web 组件核验后在 Chromium 得到 Wasm result 41 42 42。复审指出相对 NSH_BIN 和同版本 nightly，已统一检查和启动的路径并补充版本测试。旧版 CLI 可正常打包，旧宿主和新版 CLI 混用会在写入绑定前终止。

本地 Linux Debug 宿主 0.11.1 在 Node 22、官方 CLI 9b9260c 下通过含 MoonBit 和 WasmGC 的 9 项窗口测试。和 52605421620 的 Linux 0.10.0 对比，两个注册表的 exports 与 declarations 一致。干净应用单独设置 NSH_RUNTIME 报三个 TS2307 及 nsh-icon 的 UNRESOLVED_IMPORT。使用 SDK installBindings 后同源码通过检查、打包、Fff 搜索和图标窗口调用，未生成应用 Rust 工作区。四段文档示例与 Playground 的 TypeScript 严格检查通过。67 项隔离声卡回归全过，回录 115,200 帧、5 次回绕、0 静音帧。禁用默认特性时 62 项通过，Clippy 与格式检查通过。

真实窗口发现新版 View 的 tooltip 字符串只会告警。四处提示统一使用 nsh/base.Tooltip，在 Lucide 用例中验证悬停出现 Orbit、移走后消失。0.11.1 调试宿主和已发布 0.10.0 宿主均通过该用例。上游 Ghostty 的配置同步和光标闪烁在调试构建中有 effect 写入信号提示，终端交互与回收已通过，未改写其 Rust 源码。

独立复审通过。已明确 npm ci 初次安装与 NSH_HOST_DIR 自带 CLI 的行为。用 97aefc5 的 Linux 预构建运行修正提示后的 Playground，MoonBit 和 WasmGC 在内的 9 项窗口测试通过，已无 tooltip 协议告警。97aefc5 和 13b5c57 的原始 tar.gz 还附有升级前的首页说明，后续可复用的产物要连同根目录文档一起构建。CI 不发布。

97aefc5 三项通过。13b5c57 的 Windows 和 Linux Native 各 9 项窗口测试通过，悬停验证无协议告警。Linux 67 项原生测试通过，Windows 为 58 项加 QuickSearch 3 项，无声卡而跳过设备 2 项。实测 Windows 和 Linux 注册表切换后 QuickSearch 类型仅在 Windows 可用，Linux 9 个公共值均能在 NSH 窗口取到。用 npm 临时 SDK 验证了 HTTPS 安装、缓存、文档示例、Wasm、图标、VT、音频切换、目录限额和 5 类权限限制。Linux CLI 下同一工作区从缓存连接窗口用时 2.42 秒，重建 TSX 用时 187 毫秒。手动重载和 NSH_AUTO_RELOAD=1 都生效。最终归档使用 25cba66 的文档，验证运行 52672550119。

25cba66 的 52672550119 运行全部成功，发布步骤跳过。Linux Native 8 分 31 秒，Windows Native 9 分 58 秒，Windows GPUI 13 分 2 秒。已核验三个 Actions 压缩包的 SHA-256、首页版本与许可证。两份 Native 均通过绑定、官方 CLI、9 项窗口和上传后下载检查。Linux 67 项，Windows 58 项加 QuickSearch 3 项通过，后者无输出设备而跳过设备用例 2 项。Linux 独立验证 MoonBit 的两种 Wasm、9 个公共导出、临时 SDK 和开发窗口，缓存启动 4.49 秒，重建 154 毫秒。在旧 SDK 与临时 SDK 来回切换时无须清理缓存。两版都偶见虚拟声卡短间隙。Windows GPUI 未做窗口验证，macOS 仅验证依赖解析。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
NSH 0.11.1 已在 feat/native-modules 上完成接入。ADR 5 记录 Ghostty 的清单兼容方式。Windows 和 Linux Native、Windows GPUI 的最新可复用开发构建为 52672550119。两端 Native 均通过实际窗口、模块导入与绑定测试。SDK 仍需 setup，已发布的旧版继续配对 0.10.0 CLI。未合并 main、发布新版 SDK 或变更 Baldron OS。其余平台和音频设备验证边界见 research/NATIVE-MODULES.md。
<!-- SECTION:FINAL_SUMMARY:END -->
