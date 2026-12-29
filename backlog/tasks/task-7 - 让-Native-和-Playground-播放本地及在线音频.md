---
id: TASK-7
title: 让 Native 和 Playground 播放本地及在线音频
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:07Z'
updated_date: '2026-12-29T18:27:51Z'
labels:
  - P0
  - audio
dependencies:
  - TASK-5
references:
  - playground/README.md
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-2 - 音频由同一个输出时钟驱动本地和网络播放.md
priority: high
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
应用侧期望一个可复用的播放接口，使用预构建宿主直接运行，支持流式输入且无需桌面应用仓库参与。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 本地与在线两个子任务完成，Playground 可操作、显示状态和报错，缺失模块的宿主仍能运行。
- [ ] #2 Windows 和 Linux Native 具备绑定和验证证据，区分解码、设备输出与真实扬声器听感。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
沿用 ADR-2。先建立单输出时钟、状态与取消协议，再接入文件和网络读取。Playground 显式播放，不自动联网。按双平台产物、无设备行为、虚拟输出和独立复审分别验收。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
第三方审查已逐项修正。Linux 临时虚拟声卡联测全部 26 项原生测试通过，实际播放测试含设备输出、五种转码样本、断流、权限和无设备。试验版窗口可载入本地和 HTTP 后切回本地，真实扬声器听感未验证。
<!-- SECTION:NOTES:END -->
