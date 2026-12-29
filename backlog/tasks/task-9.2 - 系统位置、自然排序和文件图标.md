---
id: TASK-9.2
title: 系统位置、自然排序和文件图标
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:51Z'
updated_date: '2026-12-29T18:30:57Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
parent_task_id: TASK-9
priority: low
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
让文件视图能复用操作系统惯例、标准目录和可用的本地视觉资源。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 从原生接口读取常用系统目录并提供自然顺序列表，展示文件类型图标或系统缩略图。
- [ ] #2 空目录、不可访问路径与平台不支持的资源可降级，不隐式打开文件。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
使用系统记录的用户路径和 NSH 可信路径，按文件夹优先与自然数序列排序，按文件类型选择 Lucide 图标。限制目录条目，拒绝越权和链接逃逸，检查中文路径、空目录与资源缺失。
<!-- SECTION:PLAN:END -->
