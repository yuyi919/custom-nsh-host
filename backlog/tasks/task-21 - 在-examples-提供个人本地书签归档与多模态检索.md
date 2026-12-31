---
id: TASK-21
title: 在 examples 提供个人本地书签归档与多模态检索
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:17Z'
updated_date: '2026-12-31T08:01:53Z'
labels: []
dependencies: []
references:
  - research/LOCAL-SEARCH.md
  - research/THREADING.md
documentation:
  - examples/bookmarks/DECISIONS.md
priority: high
type: feature
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
从本机 Chrome 或 Edge 保存可长期离线浏览的网页。按自定义层级归类，并用文本查找正文或画面。仅在 examples/bookmarks 开发，沿用 TASK-13、TASK-15 和 decision-6、decision-7 的线程及检索边界。通用播放器与 Spotify 暂缓。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 M1 至 M3 可逐步复验，示例有启动、存储、清理、限制和各项 ADR 索引。
- [ ] #2 应用不携带浏览器或 WebView。抓取、清洗、编码、建索引与查询脱离 UI 线程。只串行写入，长图不跨 TSX 桥。
- [ ] #3 宿主 smoke、native、QuickSearch 及桌面与 GPUI 锁文件无改动，验证结果分平台列明。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 确认 NSH 0.11.1 组件、Windows 子进程与宿主锁文件基线。用独立决策记录集成、冷存储、检索、原生视图及分段验证。
2. 依次实施并自测归档、阅读与内存全文、图像及混合召回，按实际覆盖记录限制。
3. 隔离审查，复验原生交互和主干差异，记录运行方法。

4. 按新增分层要求核对 CatalogStore 和 SearchIndex 边界。仅派生位倒排保存在 heed，验证双水位兼容和回收。
<!-- SECTION:PLAN:END -->
