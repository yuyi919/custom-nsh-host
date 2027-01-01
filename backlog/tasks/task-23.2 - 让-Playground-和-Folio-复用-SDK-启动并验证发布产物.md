---
id: TASK-23.2
title: 让 Playground 和 Folio 复用 SDK 启动并验证发布产物
status: In Progress
assignee:
  - '@codex'
created_date: '2027-01-01T17:35:55Z'
updated_date: '2027-01-01T17:52:43Z'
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
- [ ] #1 保留示例的特有数据与工具，使用同一条 CLI 执行路径，删除 Folio 单独的启动器。
- [ ] #2 核对 Windows 和 Linux 的 CI、真实导入与打包、文档、可下载版本。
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
