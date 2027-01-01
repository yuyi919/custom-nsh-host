---
id: TASK-23.2
title: 让 Playground 和 Folio 复用 SDK 启动并验证发布产物
status: Done
assignee:
  - '@codex'
created_date: '2027-01-01T17:35:55Z'
updated_date: '2027-01-01T18:12:29Z'
labels: []
dependencies: []
parent_task_id: TASK-23
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用两个真实项目验收 SDK，在 GitHub Release 发布开发包。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 保留示例的特有数据与工具，使用同一条 CLI 执行路径，删除 Folio 单独的启动器。
- [x] #2 核对 Windows 和 Linux 的 CI、真实导入与打包、文档、可下载版本。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 明确两套示例专用生成、旧版本选择、构建和权限边界。
2. 让示例复用 SDK 的准备、版本校验和进程树管理。
3. 检验无 Rust 浏览、真实 Native 窗口和 CI，通过后复用双平台产物发开发包。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
本机 Linux x64，NSH 0.11.1。Playground 6 项 Tray 和 13 项桌面用例通过。第一次没有音频设备，启用 CI 虚拟声卡后 13/13 且捕获 1263444 个非静音采样。Folio 浏览和完整归档各 2/2，浏览用不可用的 Cargo 输出路径验证。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Playground、Folio 和 Wasm 验证脚本使用 SDK，两个应用共用 Playground 的版本锁。已删除 folio-launch。构建 https://github.com/yuyi919/custom-nsh-host/actions/runs/53176266817 的两个 Native 均通过安装、浏览和归档。发布 https://github.com/yuyi919/custom-nsh-host/releases/tag/v0.0.3-dev.53177867088 使用该轮二进制和 SDK 提交 88e0ca6。下载全部 5 个归档后逐项核验 SHA-256，平台清单、Windows 启动器与原包一致。公开包在本地通过 Playground Fff、Folio 两种运行模式。未在 macOS 运行。
<!-- SECTION:FINAL_SUMMARY:END -->
