---
id: TASK-8
title: 补全按采样帧控制的连续播放和混音
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:26Z'
updated_date: '2026-12-29T19:38:00Z'
labels:
  - P1
  - audio
dependencies:
  - TASK-7
references:
  - playground/README.md
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-2 - 音频由同一个输出时钟驱动本地和网络播放.md
  - backlog/decisions/decision-4 - 按解码采样帧执行循环和双轨等功率切换.md
priority: medium
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
播放引擎需支持多轮无静音断点的素材循环、两首之间的平滑切换和实时调节的混音效果。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 循环、交叉淡化、效果三个子任务完成，统一使用播放引擎和可调的 Playground。
- [ ] #2 通过确定性音频样本验证连续性、边界和参数变化，记录适用的音源与资源上限。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
按 ADR-4 分离逐帧混音和设备输出，复用现有 AudioDeck。离线逐帧、真实虚拟声卡、NSH 操作和旧版降级均验证后由独立子代理复核。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
7eed822 已完成原生与 UI 集成并发起三目标验证。额外回归覆盖完整解码后再预载、重播重新预热、压缩音频在 HTTP 结束前可用，以及在托管机器上真实下载刚上传的产物生成 SDK 入口。Linux 虚拟输出按双声道样本逐帧核对，Windows 缺少音频端点时只允许明确的设备缺失错误。
<!-- SECTION:NOTES:END -->
