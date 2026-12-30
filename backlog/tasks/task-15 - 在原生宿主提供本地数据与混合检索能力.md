---
id: TASK-15
title: 在原生宿主提供本地数据与混合检索能力
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:46Z'
updated_date: '2026-12-30T20:22:27Z'
labels: []
dependencies: []
references:
  - research/LOCAL-SEARCH.md
  - research/THREADING.md
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878
priority: high
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
为应用提供可独立使用的 SQLite、Roaring SDR 与基于 heed 和 hannoy 的本地向量索引，让文档检索可在后台完成，避免在应用内进行原生构建。技术依据见 TASK-14。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 各原生能力可在同一宿主和 SDK 中导入并能组合检索
- [x] #2 Playground、有界后台执行、独立审查和跨平台验证有记录
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 在 dev 分支实现可独立使用的原生数据类型和有界后台操作。
2. 聚合 SDK、Playground、持续集成与文档。
3. 独立评审，分别记录本地和远程平台结果；同项两次失败则隔离并记录重试。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
独立审查覆盖存储、线程、UI 和打包。补齐 Windows 日志删除的并发处理、显式释放、授权检查和传递依赖许可。在真实 QuickJS 引擎对 1,025 条向量建图时，另一个 SDR 调用先返回，16 毫秒计时器仍触发 164 次。测试环境和解释见 research/LOCAL-SEARCH.md。

TASK-15.1 至 TASK-15.4 均已完成。09af973 的 CI 通过三个目标。Linux 93 项 Rust 测试，Windows 83 项原生模块与 3 项 QuickSearch 通过，2 项音频设备测试按环境跳过。两端用 Native 二进制验证混合检索。独立审查已复核。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
实现 SqliteStore、HeedStore、Sdr 和 VectorIndex。SDK 独立消费示例和 Playground 均已验证。向量由调用方提供，索引是会话期快照。这一轮交付开发分支与 CI 产物，未发布新版 SDK。
<!-- SECTION:FINAL_SUMMARY:END -->
