---
id: TASK-8.1
title: 整曲和 A–B 区间无缝循环
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:49Z'
updated_date: '2026-12-29T19:54:48Z'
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
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
素材重复播放不应因设备重建、重新解码或边界舍入产生空白帧。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 可设置、清除循环区间或整曲循环，错误区间有明确反馈。
- [x] #2 跨多个输出块、短区间、切换与回绕有逐帧断言和可操作演示。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
构造可定位的半开区间和整曲回绕，验证单帧、越界、跨输出块、跳转、停止、循环清除与 Playground 交互。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0，Linux x64 Native 9cc18eb。离线分别检查七种输出块大小、单帧区间连续 1024 次、区间错误、跳转及清除。Playground 通过整曲和 A–B 交互。独立审查后修正重播与欠载后的预填。48 kHz 双声道回录覆盖 5 次回绕，逐帧相位与幅度一致。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
支持完整解码素材的整曲及半开区间循环，逐帧边界和窗口用例均通过。输入波形与编码器补帧会影响听感，长文件顺序模式与在线流不支持定位循环。
<!-- SECTION:FINAL_SUMMARY:END -->
