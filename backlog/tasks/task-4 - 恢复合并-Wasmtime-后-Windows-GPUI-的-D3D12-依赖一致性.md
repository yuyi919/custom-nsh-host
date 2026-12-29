---
id: TASK-4
title: 恢复合并 Wasmtime 后 Windows GPUI 的 D3D12 依赖一致性
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T11:50:05Z'
updated_date: '2026-12-29T11:50:46Z'
labels: []
dependencies: []
references:
  - locks/gpui.lock
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
主分支运行 52512775121 的 wgpu-hal 调用 gpu-allocator 时出现不兼容的 Windows COM 类型。合并后的 GPUI 锁把后者切到了 0.58。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 桌面与 GPUI 的 wgpu-hal 和 gpu-allocator 选择同一 windows 版本，保留 QuickSearch 自己的版本。
- [ ] #2 用锁文件检查复现原错误，并验证 Windows GPUI 实际构建。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
对照合并前与 desktop.lock，先跑负例检查，再只恢复锁内 gpu-allocator 对 windows 的版本边；核查 --locked 解析和 Windows CI，不改变原生接口。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
已在旧锁复现两个版本的 wgpu-hal 失败，恢复 gpu-allocator 对 windows 0.62.2 的单行依赖后，Windows x64 GPUI 的 --locked 离线解析和 9 项 CI 测试通过。待主分支实际构建。
<!-- SECTION:NOTES:END -->
