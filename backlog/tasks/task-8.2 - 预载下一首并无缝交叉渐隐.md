---
id: TASK-8.2
title: 预载下一首并无缝交叉渐隐
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:49Z'
updated_date: '2026-12-29T18:58:00Z'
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
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
切换音源时需要保留当前输出，给用户可调的淡入淡出长度。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 两路已就绪的素材可按可调时长重叠并自动接管，预载失败不会中断当前播放。
- [ ] #2 验证首尾增益、帧数、短曲和停止行为，Playground 能调参并切换。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
预载第二路可定位素材，当前路独立播放。验证等功率首尾、零时长、短曲、自动和手动切换、失败恢复与资源释放，在 Playground 提供队列操作。
<!-- SECTION:PLAN:END -->
