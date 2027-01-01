---
id: TASK-23.1
title: 做可校验的 SDK 命令行和 Windows 进程管理器
status: Done
assignee:
  - '@codex'
created_date: '2027-01-01T17:35:55Z'
updated_date: '2027-01-01T18:05:59Z'
labels: []
dependencies: []
parent_task_id: TASK-23
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
负责 CLI、组件、宿主选择、Windows 进程与打包契约。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 匹配版本并校验摘要，覆盖回退、严格请求、缓存、透传、批量测试和 Web 输出。
- [x] #2 Windows 监督程序独立构建并进入平台包，覆盖正常退出、异常和取消。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 从已锁定上游确认平台、CLI 与组件布局及摘要。
2. 实现 SDK 工具链准备、命令转发、可选回退、严格校验、测试与 Web 产物处理。
3. 将 Windows 程序作为独立包预构建，验证宿主包、SDK 和进程树。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Linux 本机通过官方 CLI、Web、GPUI 归档摘要校验，20 个 Node 测试、14 个 CI 单测，Windows GNU 目标 cargo clippy --locked。临时应用安装 npm pack 的两个包、校验真实 Native 描述并编译使用 Fff、LocalCatalog 和图标的 TSX。进程回收待 Windows CI。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
SDK 统一 CLI、版本、组件与平台宿主选择，按摘要下载并独立缓存，支持显式回退、严格模式、doctor、app 目录测试和校验产物。Windows Native 附带独立预构建的 nsh-launch。构建 53176266817 两平台通过，Windows 真实验证 CLI 退出、父进程退出和取消均终止子树。Linux 13 项 Playground 含音频采样验证，Windows 无输出设备，音频仅验证不可用分支。补充的应用进程 PATH 前缀和 SDK 编译器版本导出在 20 项 Node 测试、Baldron OS 三种入口与 578 项应用对照中验证。
<!-- SECTION:FINAL_SUMMARY:END -->
