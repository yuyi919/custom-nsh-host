---
id: TASK-21.3
title: M3 用文本查询本地画面、正文及融合结果
status: To Do
assignee: []
created_date: '2026-12-31T07:52:45Z'
updated_date: '2026-12-31T08:01:54Z'
labels: []
milestone: m-2
dependencies:
  - TASK-21.2
documentation:
  - examples/bookmarks/DECISIONS.md
parent_task_id: TASK-21
priority: high
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
词语有时只出现在画面特征或正文之一。明确图像来源、计算成本、可识别语义及降级，避免将网页标题冒充图像。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 持久化离线编码的文本和像素 SDR、小缩略图。相同正文不同截图能够凭画面区分，无截图不会凭正文命中图像模式。
- [ ] #2 NSH 可以用文本触发三种模式。SearchIndex 使用可丢弃的 heed 位倒排和内存全文。验证增量追平、删除、TTL 关闭映射、重新打开、按需扩容和独立重建。
<!-- AC:END -->
