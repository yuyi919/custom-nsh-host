---
id: TASK-8.2
title: 预载下一首并无缝交叉渐隐
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:49Z'
updated_date: '2026-12-29T19:54:51Z'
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
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
切换音源时需要保留当前输出，给用户可调的淡入淡出长度。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 两路已就绪的素材可按可调时长重叠并自动接管，预载失败不会中断当前播放。
- [x] #2 验证首尾增益、帧数、短曲和停止行为，Playground 能调参并切换。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
预载第二路可定位素材，当前路独立播放。验证等功率首尾、零时长、短曲、自动和手动切换、失败恢复与资源释放，在 Playground 提供队列操作。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0，Linux x64 Native 9cc18eb。逐帧验证等功率首尾、0 和 1 帧、短素材、自动交接、手动退出循环、预载失败和停止取消。回录两段各 48000 帧，增加 5 个 4800 帧的循环，交叠 4800 帧，实收 115200 帧，静音 0 帧。操作页验证预载、撤回、暂停中切换与曲目接管。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
同一输出设备上预载下一首，交叠可调 0–30 秒。预载独立报告错误。审查后完善预载期间的恢复和换曲时保留编辑内容。连续切换要求下一首及时就绪，单首完整 PCM 上限 256 MiB。
<!-- SECTION:FINAL_SUMMARY:END -->
