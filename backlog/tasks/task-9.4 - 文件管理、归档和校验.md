---
id: TASK-9.4
title: 文件管理、归档和校验
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:52Z'
updated_date: '2026-12-29T18:32:12Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
将新建、复制、ZIP 输出限制在当前应用数据目录中授权的 exports 单层子目录。使用相对目录句柄和 create_new，SHA-256 生成与复核区分失败。加入成功、冲突与越权测试，以及只在点击时运行的入口。
<!-- SECTION:PLAN:END -->
