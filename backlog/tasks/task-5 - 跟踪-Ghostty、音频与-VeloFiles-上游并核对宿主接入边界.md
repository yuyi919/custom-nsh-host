---
id: TASK-5
title: 跟踪 Ghostty、音频与 VeloFiles 上游并核对宿主接入边界
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:36:35Z'
updated_date: '2026-12-29T17:36:45Z'
labels:
  - research
  - P0
dependencies: []
references:
  - research/UPSTREAM.md
  - research/README.md
priority: high
type: spike
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-3 已有可复现实验的 Playground。此前的上游基线可能已变化，需在实现前核实实际版本、许可证、现有原生能力与构建约束，优先 Windows 和 Linux Native。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 对照两个 nsh-ghostty、Haiku、VeloFiles 和 NSH 的默认分支与历史快照，记录提交、许可、变化及复查方法。
- [ ] #2 给出可复现的依赖与接入验证，标明终端、在线音频、混音和其余文件模块的边界与限制。
- [ ] #3 持久取舍写入 ADR，调研结论经过独立审查，后续实施有分功能任务可追踪。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
先按原研究记录查默认分支与历史差异，核实 NSH 0.10 的原生和 PTY 接口、音频网络与输出依赖、许可及平台约束。用独立样本验证关键假设，记录快照和 ADR，拆分 P0/P1/P2 后提交独立审查。
<!-- SECTION:PLAN:END -->
