---
id: TASK-22.2
title: Folio 改用原生目录和按需抓取、清洗与推理工具
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-31T09:42:09Z'
updated_date: '2026-12-31T10:01:04Z'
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
- [ ] #1 复用 Playground 宿主和 SDK，正常操作不依赖常驻服务或工具，不传输大图。
- [ ] #2 原生 UI 覆盖抓取选项、清洗、分类树、阅读、三模式和手动链接，旧库有安全保留路径。
- [ ] #3 浏览器、正文提取、可选 CLIP 仅在需要时使用，Windows 子进程受控。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 将旧服务收窄为直接 CDP 抓取、离线 dom_smoothie 与 htmd、按需 CLIP 三个一次性操作，测试真实浏览器与可选模型。
2. 用 SDK 和自定义 Native 产物启动，界面直接导入 LocalCatalog。保留树、分页和图像路径，增加显式关联与推荐。
3. 单独验证旧档保留与迁移、无工具浏览、真实窗口测试和取消降级。
<!-- SECTION:PLAN:END -->
