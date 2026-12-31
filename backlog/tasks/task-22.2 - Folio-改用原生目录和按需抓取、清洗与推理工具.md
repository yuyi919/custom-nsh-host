---
id: TASK-22.2
title: Folio 改用原生目录和按需抓取、清洗与推理工具
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T09:42:09Z'
updated_date: '2026-12-31T10:26:03Z'
labels: []
dependencies: []
references:
  - examples/bookmarks
parent_task_id: TASK-22
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
旧启动器依赖上游运行器、端口服务和重复存储。需要让普通浏览完全在自定义宿主中工作。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 复用 Playground 宿主和 SDK，正常操作不依赖常驻服务或工具，不传输大图。
- [x] #2 原生 UI 覆盖抓取选项、清洗、分类树、阅读、三模式和手动链接，旧库有安全保留路径。
- [x] #3 浏览器、正文提取、可选 CLIP 仅在需要时使用，Windows 子进程受控。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 将旧服务收窄为直接 CDP 抓取、离线 dom_smoothie 与 htmd、按需 CLIP 三个一次性操作，测试真实浏览器与可选模型。
2. 用 SDK 和自定义 Native 产物启动，界面直接导入 LocalCatalog。保留树、分页和图像路径，增加显式关联与推荐。
3. 单独验证旧档保留与迁移、无工具浏览、真实窗口测试和取消降级。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
本机 Linux x64 NSH 0.11.1 自定义宿主完成 setup/check/build。无进程权限与默认窗口各 2/2 通过，真实 ONNX Runtime 1.24.4 + 量化 CLIP 2/2。工具 9/9 含 Chromium。实测 v2 旧库离线导入、坏记录后继续、保留原文、重复导入去重与无工具重开。独立审查后按附件角色暂存、延长取消宽限并在提交前复查取消。Windows 矩阵见 TASK-22.3。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Folio 使用实际 Native 产物和 SDK 导入，移除本机 RPC 服务及示例的平行数据库和索引。开发入口按需调用单次抓取、清洗和可选推理工具，原生窗口支持显式出入链与相似推荐。旧库显式导入，不改写来源。
<!-- SECTION:FINAL_SUMMARY:END -->
