---
id: TASK-9.4
title: 文件管理、归档和校验
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:52Z'
updated_date: '2026-12-29T19:55:58Z'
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
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
提供实际文件工作流，让用户在明确操作时完成整理和归档，保留原始文件。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 在指定目录列出元数据，可显式复制或新建、生成归档并校验内容。
- [x] #2 不覆盖已有文件或隐式删除，校验失败、路径错误、冲突有独立测试。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
将新建、复制、ZIP 输出限制在当前应用数据目录中授权的 exports 单层子目录。使用相对目录句柄和 create_new，SHA-256 生成与复核区分失败。加入成功、冲突与越权测试，以及只在点击时运行的入口。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0 Linux 与 Windows Native 在 Playground 中实际创建目录、复制、计算和对照摘要、归档、校验及复试重名。独立审查后加固相对路径写入及 ZIP 头、大小、成员边界、内容与 CRC 检查。单测覆盖链接、损坏压缩包和同名冲突，另由受限 SDK 应用确认无写入授权时拒绝创建。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
FileTools 在应用数据 exports 下只新建，提供 SHA-256 和 ZIP 校验。单个副本或一组归档输入上限 32 MiB，ZIP 校验不解压落盘。中断可能留下不完整的新文件，原文件不会被删除或覆盖。
<!-- SECTION:FINAL_SUMMARY:END -->
