---
id: TASK-14
title: 核对本地检索依赖与 Spotify 官方播放边界
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:03:48Z'
updated_date: '2026-12-30T19:29:39Z'
labels: []
dependencies: []
references:
  - research/LOCAL-SEARCH.md
  - research/PLAYBACK-AND-TRAY.md
priority: high
type: spike
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
本轮白名单涵盖 SQLite、heed、hannoy、Roaring SDR 和 Playground 的 Spotify 入口。先验证版本、隔离与平台约束，延续 TASK-12 和 TASK-13 的线程策略。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 有可复核的依赖、中文 BM25、候选过滤和 NSH 引用验证记录
- [x] #2 明确官方播放途径、已测平台和未测范围，记录架构决策
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 对照宿主、milli 和 SDK，复核独立 Rust 与 NSH 验证。
2. 核对官方播放说明与本机 WebView 的媒体能力。
3. 登记决策并按能力拆分任务。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
对照 milli 和宿主三个锁文件。Linux 隔离 Rust 与 NSH 0.11.1 实测，原生引用层 15 次任务均离开引擎线程，释放后对象为零。真实类测试得 BM25 文档 1/2/4/5，经工作区与特征过滤返回 2/1。WebKitGTK 6 安全上下文没有 EME，未连接 Spotify。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
调研与决策已记录。decision-7 区分文档、特征和临时索引，decision-8 选择用户主动打开官方播放器。TASK-15 和 TASK-16 分别负责实现。
<!-- SECTION:FINAL_SUMMARY:END -->
