---
id: TASK-9
title: 逐项集成 VeloFiles 参考的五类文件能力
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:27Z'
updated_date: '2026-12-29T19:38:00Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-3 - 按最小文件能力独立实现-VeloFiles-参考功能.md
priority: low
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
按应用需要扩展原生工具。沿用已有按需搜索，逐项展示 Git、系统集成、目录分析、文件管理和预览，避免未授权的文件变更。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 五个功能子任务分别验证，均有原生入口、Playground 操作和旧宿主提示。
- [ ] #2 覆盖失败或受限情况并记录平台差异、性能和权限边界，保留原有搜索回归验证。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
按 ADR-3 共用 NSH 文件权限解析与有界后台任务。先做只读 Git 和系统位置，再做目录统计、沙盒导出/校验和多格式预览。在文件工具标签展示每一项，独立检查权限、回归和平台差异。P0 双端产物验证优先，P1 可开始后优先交付。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
10acf07 的 Windows、Linux Native 均已在运行 52591600581 通过，覆盖 8 项窗口检查。继续检查强制 Git 根目录、真实图像加载、子进程超时回收和旧宿主兼容，更新开发者文档后逐项验收。
<!-- SECTION:NOTES:END -->
