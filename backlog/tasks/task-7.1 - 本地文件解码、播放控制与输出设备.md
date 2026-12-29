---
id: TASK-7.1
title: 本地文件解码、播放控制与输出设备
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:25Z'
updated_date: '2026-12-29T18:30:15Z'
labels:
  - P0
  - audio
dependencies:
  - TASK-5
references:
  - playground/README.md
parent_task_id: TASK-7
priority: high
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
文件试听需要准确状态和退出行为，避免单纯完成元数据探测就宣称能播放。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 支持本地常用格式的播放、暂停、继续、跳转、停止、音量、进度和结束状态。
- [x] #2 验证有效和损坏样本、无输出设备的错误、重复操作、释放行为及 NSH 交互。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
实现 Symphonia 解码、重采样、CPAL 设备输出、播放控制和 NSH 权限。用合成信号、错误样本和隔离的 Linux 音频输出验证，Windows 运行同一套原生断言和 UI。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Linux CPAL 经过 PulseAudio null sink 捕获。修正 ALSA 临时错误判定后，连续 8 次本地与未结束在线流播放均收到非静音样本。系统缺少输出时的失败路径另有独立回归。FFmpeg 将合成脉冲转成 MP3、FLAC、Ogg Vorbis、AAC、M4A，均解码成功，48 kHz 下前三者 96000 帧，后两者含编码延迟。

完整的六项窗口联测在新宿主和旧 SDK 上均通过。24 位满幅转换有正负边界断言。独立审查后已收紧无输出设备例外，移除业务参数中的 System，真实 SDK 严格类型检查通过。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
新增本地完整解码和低内存顺序播放、暂停、继续、跳转、音量及退出释放。用 6 种合成输入和 Linux 虚拟输出、独立无设备进程、NSH 窗口验证。Windows 产物联调由父任务跟踪。
<!-- SECTION:FINAL_SUMMARY:END -->
