---
id: TASK-18
title: 记录 Spotish 播放架构与通用播放器的复用边界
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T04:34:48Z'
updated_date: '2026-12-31T04:40:12Z'
labels: []
dependencies: []
references:
  - >-
    https://github.com/huacnlee/spotish/tree/82c873818b560d1eacc6776d6e1281a18f5450f5
  - research/PLAYBACK-AND-TRAY.md
documentation:
  - research/SPOTISH.md
type: docs
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
对照 huacnlee/spotish 和宿主现有音频实现，区分可独立复用的桌面能力、平台验证范围和 Spotify 专属路径。明确后续优先级，保留 TASK-14、TASK-16、TASK-17 与 decision-8、decision-9 的历史。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 在 research 中可以从索引和上游维护表找到带固定提交的源码对照，说明通用播放器可参考的状态、媒体键、托盘和测试方式。
- [x] #2 明确现有行为、上游自述、待验证项与未来方向的区别。通用播放器排在 Spotify 之前，后者为最低优先级，不变更运行时代码。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 对照固定版本的 Spotish 源码、依赖和许可，复核现有 AudioDeck、托盘、历史任务与决策。
2. 将研究笔记接入索引和上游对照表，分别登记通用播放器与 Spotify 的后续优先级。
3. 核对代码路径、链接、任务状态和变更范围，进行独立只读审查。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
对照 Spotish 82c8738 与宿主 459c3e6，核对 19 个固定版本的上游链接、14 份上游源文件及仓库内链接和章节锚点。独立只读审查未发现实质问题。backlog doctor 和 git diff --cached --check 通过。仅修改文档和任务，未启动宿主或 Spotish，未登录 Spotify 或测试在线播放。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
已将 research/SPOTISH.md 接入调研索引、上游对照表和桌面播放说明。TASK-19 优先跟踪音频页和托盘共用播放状态与控制，TASK-20 以最低优先级保留 Spotify 官方集成评估。两项均待实施。
<!-- SECTION:FINAL_SUMMARY:END -->
