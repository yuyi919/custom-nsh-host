---
id: TASK-9.2
title: 系统位置、自然排序和文件图标
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:51Z'
updated_date: '2026-12-29T19:55:54Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52599631954
  - playground/NATIVE.md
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
- [x] #1 从原生接口读取常用系统目录并提供自然顺序列表，展示文件类型图标或系统缩略图。
- [x] #2 空目录、不可访问路径与平台不支持的资源可降级，不隐式打开文件。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
使用系统记录的用户路径和 NSH 可信路径，按文件夹优先与自然数序列排序，按文件类型选择 Lucide 图标。限制目录条目，拒绝越权和链接逃逸，检查中文路径、空目录与资源缺失。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0 Native 在 Linux 和 Windows 打包后检查文件工具。受限路径、空目录、中文和数字自然序、分页及类型图标各有验证。独立 SDK 消费应用在 20100 个文件中读取两页，每页 60 项，total 为 20000，truncated 为真。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
新增 places 与 list，使用已授权的系统位置、目录优先的数字排序和 Lucide 类型图标。未知类型用通用图标，不会自动打开文件。单次目录枚举最多 20000 项。
<!-- SECTION:FINAL_SUMMARY:END -->
