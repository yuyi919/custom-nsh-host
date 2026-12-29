---
id: TASK-8.1
title: 整曲和 A–B 区间无缝循环
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:49Z'
updated_date: '2026-12-29T18:57:59Z'
labels:
  - P1
  - audio
dependencies:
  - TASK-7
references:
  - playground/README.md
documentation:
  - backlog/decisions/decision-4 - 按解码采样帧执行循环和双轨等功率切换.md
parent_task_id: TASK-8
priority: medium
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
素材重复播放不应因设备重建、重新解码或边界舍入产生空白帧。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 可设置、清除循环区间或整曲循环，错误区间有明确反馈。
- [ ] #2 跨多个输出块、短区间、切换与回绕有逐帧断言和可操作演示。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
构造可定位的半开区间和整曲回绕，验证单帧、越界、跨输出块、跳转、停止、循环清除与 Playground 交互。
<!-- SECTION:PLAN:END -->
