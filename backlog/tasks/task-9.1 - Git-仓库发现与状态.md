---
id: TASK-9.1
title: Git 仓库发现与状态
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:50Z'
updated_date: '2026-12-29T18:30:56Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
parent_task_id: TASK-9
priority: low
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
文件工作区需要看当前路径所属仓库、分支及改动，避免隐式写入版本库。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 显示可用性、仓库根、分支及变更，处理中文和未跟踪文件。
- [ ] #2 有仓库、非仓库、系统 Git 不可用时都有可核验的结果或提示。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
确认最新 Git 插件的只读界面及 NSH 权限。使用受限的系统 Git 命令，检查授权根和仓库根，按 NUL 分隔解析状态。限制时间与输出，测试中文、缺少 git、非仓库、授权和未跟踪条目。集成到 Playground。
<!-- SECTION:PLAN:END -->
