---
id: TASK-23
title: 用 nsh-host 统一应用的工具链选择和启动
status: Done
assignee:
  - '@codex'
created_date: '2027-01-01T17:35:38Z'
updated_date: '2027-01-01T18:12:30Z'
labels: []
dependencies: []
references:
  - sdk/bin/nsh-host.mjs
  - examples/bookmarks/run.mjs
priority: high
type: feature
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
承接 TASK-22 的 Native 启动。应用只锁定 SDK，保留官方命令和显式回退，Playground 与 Folio 使用同一执行路径，供 Baldron OS 接入。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 统一 CLI 能独立准备匹配的官方 CLI、组件和平台宿主，校验版本、缓存、授权与严格模式。
- [x] #2 Windows 的进程管理随平台预构建，两个示例共享运行入口，Folio 无工具模式无需本机 Cargo。
- [x] #3 运行本机测试和真实平台 CI，发布可供应用锁定的开发预发布并记录边界。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 统一 SDK 执行契约，在 Windows 平台包提供启动器。
2. 用同一实现运行两个本仓示例，验证真实 CLI、打包和 Windows 回收。
3. 通过验证的 Windows 与 Linux Native 产物做开发预发布，再由 Baldron OS TASK-76.1 独立消费。
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
采纳 decision-21，由 SDK 管理版本、工具链与进程。TASK-23.1、23.2 已交付，CI 53176266817 和发布 53177867088 均成功。Windows 与 Linux x64 Native 预构建已发布。独立版本选择与应用任务验证见 Baldron OS TASK-76.1。本次没有发布 macOS、独立 CLI 或定制 GPUI。
<!-- SECTION:FINAL_SUMMARY:END -->
