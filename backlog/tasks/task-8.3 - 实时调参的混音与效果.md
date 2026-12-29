---
id: TASK-8.3
title: 实时调参的混音与效果
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:50Z'
updated_date: '2026-12-29T19:54:52Z'
labels:
  - P1
  - audio
dependencies:
  - TASK-7
references:
  - playground/README.md
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52599631954
  - playground/NATIVE.md
documentation:
  - backlog/decisions/decision-4 - 按解码采样帧执行循环和双轨等功率切换.md
parent_task_id: TASK-8
priority: medium
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
开发者需要在同一播放链上调整听感，观察输出变化并恢复原始状态。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 多个参数可在线调整和复位，提供独立于音量的左右声像和效果处理。
- [x] #2 检查边界、旁路、非有限输入和峰值保护，Playground 能控制效果。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
加入声像、宽度、低通与延迟反馈控制，在输出端保护峰值。用脉冲、旁路与参数边界验证实时处理，在 Playground 动态调整和复位。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0，Linux x64 Native 9cc18eb。离线验证左右声像、单声道宽度、低通旁路、延迟脉冲和反馈、边界值与非有限参数的整组拒绝。Playground 实际拖动参数、切换预设、复位和播放，虚拟音频输出检测到有效信号。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
在同一混音器提供六项实时控制、两种预设、复位和输出限幅。测试覆盖顺序与完整素材共用的效果处理。控制作用于新生成的帧，已缓冲的声音会稍后播完。
<!-- SECTION:FINAL_SUMMARY:END -->
