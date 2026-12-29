---
id: TASK-9.4
title: 文件管理、归档和校验
status: To Do
assignee: []
created_date: '2026-12-29T17:37:52Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
parent_task_id: TASK-9
priority: low
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
提供实际文件工作流，让用户在明确操作时完成整理和归档，保留原始文件。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 在指定目录列出元数据，可显式复制或新建、生成归档并校验内容。
- [ ] #2 不覆盖已有文件或隐式删除，校验失败、路径错误、冲突有独立测试。
<!-- AC:END -->
