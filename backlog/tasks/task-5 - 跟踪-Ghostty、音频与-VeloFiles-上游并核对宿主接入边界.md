---
id: TASK-5
title: 跟踪 Ghostty、音频与 VeloFiles 上游并核对宿主接入边界
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:36:35Z'
updated_date: '2026-12-29T20:20:49Z'
labels:
  - research
  - P0
dependencies: []
references:
  - research/UPSTREAM.md
  - research/README.md
  - >-
    https://github.com/longbridge/nsh/compare/dcd8b2fd20ebf69ea1454f7a4f3f460971a03b3f...ea89135160967de8a6b394db82192dbde61dc924
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-1 - 保留-NSH-0.10-并按组件集成-Ghostty.md
  - backlog/decisions/decision-2 - 音频由同一个输出时钟驱动本地和网络播放.md
  - backlog/decisions/decision-3 - 按最小文件能力独立实现-VeloFiles-参考功能.md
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
- [x] #1 对照两个 nsh-ghostty、Haiku、VeloFiles 和 NSH 的默认分支与历史快照，记录提交、许可、变化及复查方法。
- [x] #2 给出可复现的依赖与接入验证，标明终端、在线音频、混音和其余文件模块的边界与限制。
- [x] #3 持久取舍写入 ADR，调研结论经过独立审查，后续实施有分功能任务可追踪。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
先按原研究记录查默认分支与历史差异，核实 NSH 0.10 的原生和 PTY 接口、音频网络与输出依赖、许可及平台约束。用独立样本验证关键假设，记录快照和 ADR，拆分 P0/P1/P2 后提交独立审查。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
已将五个上游的 HEAD 和历史提交逐一对照。三个平台以目标三元组验证了不含默认 GPU 的依赖树。独立审查确认五个快照与许可，补齐绑定许可证、MPL 源码、PTY 环境和重定向要求。后续 TASK-6/7/8/9 分别验证实际宿主。

交付前于 2026-12-29 20:19 UTC 再取五个默认分支。两份 nsh-ghostty、Haiku 和 VeloFiles 的 HEAD 未变，longbridge/nsh 从 dcd8b2f 增至 ea89135，新增 11 个提交。核对 31 个变更文件与 Cargo 版本，仍为 0.11.1，未调整 0.10.0 的集成基线。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
上游快照和复查命令已记录，ADR 1–3 已接受，按优先级拆分了终端、两种播放来源、三项混音功能和五类文件能力。依赖解析与运行验证分开记录，未切换 NSH 版本。
<!-- SECTION:FINAL_SUMMARY:END -->
