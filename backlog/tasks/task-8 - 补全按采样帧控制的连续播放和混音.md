---
id: TASK-8
title: 补全按采样帧控制的连续播放和混音
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:26Z'
updated_date: '2026-12-29T19:58:34Z'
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
- [x] #1 循环、交叉淡化、效果三个子任务完成，统一使用播放引擎和可调的 Playground。
- [x] #2 通过确定性音频样本验证连续性、边界和参数变化，记录适用的音源与资源上限。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
按 ADR-4 分离逐帧混音和设备输出，复用现有 AudioDeck。离线逐帧、真实虚拟声卡、NSH 操作和旧版降级均验证后由独立子代理复核。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
7eed822 已完成原生与 UI 集成并发起三目标验证。额外回归覆盖完整解码后再预载、重播重新预热、压缩音频在 HTTP 结束前可用，以及在托管机器上真实下载刚上传的产物生成 SDK 入口。Linux 虚拟输出按双声道样本逐帧核对，Windows 缺少音频端点时只允许明确的设备缺失错误。

三个子项均已验收。9cc18eb 的 NSH 0.10.0 Linux 与 Windows Native 在运行 52599631954 各通过 9 项窗口用例并验证 GitHub CLI 下载。Linux 64 项原生测试全部通过，双声道回录 115200 帧中静音为 0。Windows 托管机无默认声卡，验证了效果控件和明确的不可用反馈，2 项输出设备用例跳过。独立复审确认重播、耗空后重新预填、回录时序和子进程清理已修正。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
AudioDeck 和 Playground 现提供整曲及 A–B 循环、预载、等功率交叉渐隐和六项混音调参。适用音源、PCM 与队列上限、调参延迟和压缩格式差异见模块说明。真实耳机、扬声器和 Windows 硬件听感仍需在目标设备确认。
<!-- SECTION:FINAL_SUMMARY:END -->
