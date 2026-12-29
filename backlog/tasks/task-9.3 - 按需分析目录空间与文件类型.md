---
id: TASK-9.3
title: 按需分析目录空间与文件类型
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:51Z'
updated_date: '2026-12-29T19:55:56Z'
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
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
磁盘用量分析会占用资源，用户需要限定扫描范围、可取消且看到真实空间分布。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 显示文件数、目录占用与文件类型分布，支持取消或上限截断。
- [x] #2 验证多级目录、符号链接和不可访问条目，报告跳过或截断情况。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
目录统计后台执行，按条目和深度截断，遇到链接、无权限或特殊文件时统计跳过数，返回聚合大小、最大条目和类型分布。用多级树验证并加入工作台。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0 Linux x64 Native 的独立 SDK 应用构造两个目录和 50150 个空文件，限制 50000 项，三次均统计到 49998 个文件和两个目录并置 truncated。测试覆盖多层、链接、特殊文件、不可访问项、大文件排序和扩展名合并。Playground 由用户主动启动分析。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
FileTools.analyze 在后台有界统计逻辑字节、类型、最大文件及跳过数。采用条目上限和深度 64 截断。硬链接可能重复计入，切换页面会忽略旧结果，已启动的扫描仍会运行至完成或上限。
<!-- SECTION:FINAL_SUMMARY:END -->
