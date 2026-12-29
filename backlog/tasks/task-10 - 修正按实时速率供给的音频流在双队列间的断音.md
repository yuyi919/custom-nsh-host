---
id: TASK-10
title: 修正按实时速率供给的音频流在双队列间的断音
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T20:04:11Z'
updated_date: '2026-12-29T20:10:25Z'
labels:
  - P0
  - audio
  - regression
dependencies:
  - TASK-7.2
  - TASK-8
references:
  - native/src/audio/device.rs
  - native/src/audio/mixer.rs
documentation:
  - research/NATIVE-MODULES.md
priority: high
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
将 TASK-7.2 的按需解码接到 TASK-8 的设备预填队列后，按播放速率分块传输的 MP3 在连续来流时仍可短暂进入缓冲并断音。需验证的是实际回录连续性和状态，而非仅响应结束前起播。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 模拟常见设备回调和按实时速率到达的 100 与 250 毫秒 PCM 分块，起播后无多余空帧或缓冲抖动，短尾和真实断流仍能恢复。
- [ ] #2 独立 NSH 应用以 128 kbps 无长度 MP3 复测设备回录，检查暂停、换源或停止、三秒上限，重跑 Windows 与 Linux Native 并独立审查。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
原版以真实速率分发本地合成信号，记录状态和输出空隙。构造确定性分块/音频回调回归，修正首次及耗空后预填，短尾直通。比较同一虚拟设备和 SDK 在 100、250 毫秒分块、真实停发和暂停时的结果，复核文档、双端原生 CI 和独立审查。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
9cc18eb 的 Linux Native，44.1 kHz 128 kbps MP3 到 48 kHz 双声道设备。每 100 ms 定速发送 1600 字节，20 秒回录内出现 5 段超过 2.5 ms 的空隙。45 秒播放含 6.6 秒暂停和在线调参的测试虽能正常结束，但没有捕捉这个问题。

在旧实现上两条模拟用例失败。独立审查指出短暂缺数仍可能引发不必要的重缓冲，第三条用例在第 20 次回调复现。修正为输出仍有余量时立即接收迟到帧，两边均空时再预填设备目标和额外半秒解码帧。同步调整依赖旧阈值的测试与 ADR-2。Linux 的 67 项测试、Clippy 和复审通过。最终本地调试宿主的定速 100 ms 和 250 ms 分块各回录约 20 秒，均未出现超过 2.5 ms 的静音间隙。早期补丁并发编译时另一次 250 ms 回录检测到 48 ms 空隙，因此继续在独立的正式构建产物复核。
<!-- SECTION:NOTES:END -->
