---
id: TASK-9.3
title: 按需分析目录空间与文件类型
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:51Z'
updated_date: '2026-12-29T18:32:11Z'
labels:
  - P2
  - files
dependencies:
  - TASK-5
references:
  - playground/README.md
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
- [ ] #1 显示文件数、目录占用与文件类型分布，支持取消或上限截断。
- [ ] #2 验证多级目录、符号链接和不可访问条目，报告跳过或截断情况。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
目录统计后台执行，按条目和深度截断，遇到链接、无权限或特殊文件时统计跳过数，返回聚合大小、最大条目和类型分布。用多级树验证并加入工作台。
<!-- SECTION:PLAN:END -->
