---
id: TASK-22.3
title: 核验自定义宿主、锁文件与 Folio 跨平台链路
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-31T09:42:10Z'
updated_date: '2026-12-31T10:14:05Z'
labels: []
dependencies: []
references:
  - .github/workflows/hosts.yml
parent_task_id: TASK-22
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
接入共享宿主后必须同时验证现有消费者与真实应用，避免只跑示例独立单测。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 导出、类型、打包、声明、依赖许可及两份锁文件与宿主实现一致。
- [ ] #2 运行原生、锁和 SDK 测试，用真实自定义宿主冒烟并明列每个平台的实测范围。
- [ ] #3 更新使用说明、决策索引和维护边界，复查工作树。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 核对跨平台依赖、导出、SDK、通知与测试，扩展宿主构建的可选 Folio 冒烟。
2. 在真实 Linux 自定义桌面宿主和 Windows CI 验证启动、归档、检索与离线使用，逐项记录实测范围。
3. 更新决策索引与维护文档，执行 Backlog 和变更复查。
<!-- SECTION:PLAN:END -->
