---
id: TASK-9.1
title: Git 仓库发现与状态
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:50Z'
updated_date: '2026-12-29T19:55:52Z'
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
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
文件工作区需要看当前路径所属仓库、分支及改动，避免隐式写入版本库。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 显示可用性、仓库根、分支及变更，处理中文和未跟踪文件。
- [x] #2 有仓库、非仓库、系统 Git 不可用时都有可核验的结果或提示。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
确认最新 Git 插件的只读界面及 NSH 权限。使用受限的系统 Git 命令，检查授权根和仓库根，按 NUL 分隔解析状态。限制时间与输出，测试中文、缺少 git、非仓库、授权和未跟踪条目。集成到 Playground。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
NSH 0.10.0 Native。Windows 与 Linux 运行 52591600581 已通过仓库视图，9cc18eb 在 Linux 要求 Playground 返回工作树根。用临时 Git 仓库检查中文路径、暂存与未暂存、未跟踪、无仓库、未安装和权限拒绝，前后比对索引文件。独立审查后补了 worktree 配置、输出上限及残留子进程回收测试。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
FileTools.gitStatus 按需查询系统 Git 的只读状态，分开反馈缺失程序和未发现仓库。每条命令限制 8 秒和 2 MiB，遇到本地外部过滤器或 include 配置会明确拒绝。
<!-- SECTION:FINAL_SUMMARY:END -->
