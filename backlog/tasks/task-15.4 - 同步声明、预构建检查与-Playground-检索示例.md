---
id: TASK-15.4
title: 同步声明、预构建检查与 Playground 检索示例
status: Done
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:50Z'
updated_date: '2026-12-30T20:22:26Z'
labels: []
dependencies: []
references:
  - playground/src/searchDemo.ts
  - playground/NATIVE.md
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878
parent_task_id: TASK-15
priority: high
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
经由交付给使用方的入口验证，展示文字匹配、特征集合和向量距离的不同作用。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 注册和分发契约覆盖新能力，打包后可导入
- [x] #2 可交互演示能复现过滤并释放对象，冒烟检查覆盖实际调用
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 增加本地检索交互和新旧宿主能力探测。
2. 串联导出检查、SDK、TS 类型与 Native 冒烟。
3. 分开记录无界面测试、Native 和 GPUI 的结果。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Linux Native 0.11.1 的 13 项窗口测试全部通过，默认与最小窗口尺寸均经截图核对。分别使用老版 SDK 和新版声明完成应用检查。额外通过本地 npm 平台包和 SDK 的独立应用，直接导入并调用文档示例，验证结果、数据库重开、删除和 SDR 引用独立性。

Windows 和 Linux Native 均通过 13 项真实窗口、6 项无界面托盘与上传后下载检查。Linux 首轮上传后回下载失败，仅重跑失败的任务后通过。两轮 Linux 归档解开后 104 个文件一致。独立核对 Windows 和 Linux 检索类声明相同。Windows GPUI 只验证构建与归档。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
新类与结果类型由 NSH 注册表生成。Playground 展示中文短语、空间和 SDR 过滤及向量重排。以实际用户入口和临时 npm 包分别验证了预构建和类型兼容性。
<!-- SECTION:FINAL_SUMMARY:END -->
