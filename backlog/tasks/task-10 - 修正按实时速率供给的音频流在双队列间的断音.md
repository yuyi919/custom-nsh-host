---
id: TASK-10
title: 修正按实时速率供给的音频流在双队列间的断音
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T20:04:11Z'
updated_date: '2026-12-29T20:31:00Z'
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
  - playground/audio-fixtures.mjs
  - playground/README.md
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52604037333
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52605421620
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-2 - 音频由同一个输出时钟驱动本地和网络播放.md
priority: high
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
将 TASK-7.2 的按需解码接到 TASK-8 的设备预填队列后，按播放速率分块传输的 MP3 在连续来流时仍可短暂进入缓冲并断音。需验证的是实际回录连续性和状态，而非仅响应结束前起播。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 模拟常见设备回调和按实时速率到达的 100 与 250 毫秒 PCM 分块，起播后无多余空帧或缓冲抖动，短尾和真实断流仍能恢复。
- [x] #2 独立 NSH 应用以 128 kbps 无长度 MP3 复测设备回录，检查暂停、换源或停止、三秒上限，重跑 Windows 与 Linux Native 并独立审查。
- [x] #3 有本机可重复使用的限速流入口，普通开发启动不新增监听，真实窗口能填入测试地址并开始播放。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
原版以真实速率分发本地合成信号，记录状态和输出空隙。构造确定性分块/音频回调回归，修正首次及耗空后预填，短尾直通。比较同一虚拟设备和 SDK 在 100、250 毫秒分块、真实停发和暂停时的结果，复核文档、双端原生 CI 和独立审查。

把定速流复测保留在 Playground。用 --stream-demo 显式启用仅监听本机的临时服务，在线页填入合成测试流，使用现有播放按钮。验证默认启动不监听、断开时清理、按 250 ms 发送，以及 SDK 和旧版降级。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
9cc18eb 的 Linux Native，44.1 kHz 128 kbps MP3 到 48 kHz 双声道设备。每 100 ms 定速发送 1600 字节，20 秒回录内出现 5 段超过 2.5 ms 的空隙。45 秒播放含 6.6 秒暂停和在线调参的测试虽能正常结束，但没有捕捉这个问题。

在旧实现上两条模拟用例失败。独立审查指出短暂缺数仍可能引发不必要的重缓冲，第三条用例在第 20 次回调复现。修正为输出仍有余量时立即接收迟到帧，两边均空时再预填设备目标和额外半秒解码帧。同步调整依赖旧阈值的测试与 ADR-2。Linux 的 67 项测试、Clippy 和复审通过。最终本地调试宿主的定速 100 ms 和 250 ms 分块各回录约 20 秒，均未出现超过 2.5 ms 的静音间隙。早期补丁并发编译时另一次 250 ms 回录检测到 48 ms 空隙，因此继续在独立的正式构建产物复核。

补充 Playground 的 --stream-demo，只有启用演示或运行窗口测试时提供回环音频服务。Node 22 实测 30 秒 WAV 共 1440044 字节，在 29.76 秒完成传输，断开后可重新播放，服务关闭后无法连接。窗口测试与开发窗口都能填入地址播放、暂停和恢复。独立审查提示了代理环境，模拟无效本机代理时确实复现失败，仅为子进程添加 127.0.0.1 例外后，两种大小写的环境均通过，复审无阻塞。显式启用演示且选中的旧宿主缺少 AudioDeck 时，会提示换用支持的构建。

运行 52604037333 的 Windows 与 Linux Native 下载校验和 9 项窗口用例均通过。Linux 原生 67 项全过。Windows 原生 58 项与 QuickSearch 3 项通过，无声卡跳过 2 项设备测试。b6bfafb 的 Linux 构建复测定速 MP3 两种分块均无超过 2.5 ms 的间隙，停发两秒只出现一次约 1.98 秒间隙。独立应用播放到 45 秒，暂停 6.6 秒时位置保持不变、等待解码的 PCM 不超过 3 秒，调节效果后继续，stop 让服务端观察到客户断开。新演示与该构建合用，包括 MoonBit 的 9 项窗口用例也通过。

afadb52 的运行 52605421620 已通过两端 Native 打包、各 9 项窗口用例与上传后 GitHub CLI 下载检查。Linux 67 项全过，循环与切换回录 115,200 帧中无静音帧。Windows 通过 58 项宿主和 3 项 QuickSearch 测试，缺少音频设备跳过 2 项。Linux 的二进制和注册表与定速复测的 b6bfafb 一致。新克隆配合 Node 22 启动 --stream-demo，真实窗口填入地址，在播放位置 6 秒暂停，缓冲至 3 秒，继续播放后位置推进。两端产物临时打包核对 SDK。Linux 独立应用的示例调用、权限拒绝与目录规模测试通过。未发版。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
修复定速播放时解码和设备队列相互耗空引起的短暂断音。在首次播放或耗空时保留额外半秒解码余量，仍有设备余量时直接补帧。新增三组回归和可选的 Playground 回环测试流。100、250 毫秒两种 MP3 发送间隔下，20 秒回录中超过 2.5 毫秒的间隙均从 5 次降至 0 次，实际停发后可恢复。双端 Native、独立 SDK 示例、复审通过。Windows 仍需实体声卡试听，系统调度和实际网络条件会影响连续性。
<!-- SECTION:FINAL_SUMMARY:END -->
