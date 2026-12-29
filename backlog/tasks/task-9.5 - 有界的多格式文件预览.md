---
id: TASK-9.5
title: 有界的多格式文件预览
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:52Z'
updated_date: '2026-12-29T19:55:59Z'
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
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
开发者需要在宿主快速预览常用内容，避免自动执行文件或无上限解码。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Playground 可预览文本、图像和结构化文档，明确标注格式支持范围。
- [x] #2 验证大文件截断、损坏文件、不支持格式、编码或尺寸边界。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
按内容和扩展分派，限制读取、图像像素、归档数量及文本长度。实现只读文本、位图缩略图、JSON、表格和 ZIP 文档摘要，测试损坏或超出范围时的可见反馈。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0 Linux 与 Windows Native 的窗口用例覆盖 JSON、CSV 和 PNG 缩略图。独立审查后根据 EXIF 调整 JPEG 方向，并保留完整 JSON 原文。原生测试覆盖 UTF-8 截断、无效内容、超限图像、损坏归档和不支持的格式。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
FileTools.preview 提供文本、表格、位图、归档目录和 OBJ 统计，文档列明可用扩展和上限。Office 文件只显示归档结构，OBJ 只统计已读前缀，不执行内容。
<!-- SECTION:FINAL_SUMMARY:END -->
