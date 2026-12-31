---
id: TASK-21.3
title: M3 用文本查询本地画面、正文及融合结果
status: To Do
assignee: []
created_date: '2026-12-31T07:52:45Z'
updated_date: '2026-12-31T07:55:15Z'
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
- [ ] #2 三个模式可通过 NSH 文本输入切换，验证纯内存位倒排、融合、过期重建及独立后端替换边界。
<!-- AC:END -->
