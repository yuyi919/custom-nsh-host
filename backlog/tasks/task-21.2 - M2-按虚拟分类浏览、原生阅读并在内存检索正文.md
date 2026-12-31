---
id: TASK-21.2
title: M2 按虚拟分类浏览、原生阅读并在内存检索正文
status: To Do
assignee: []
created_date: '2026-12-31T07:52:44Z'
updated_date: '2026-12-31T07:55:14Z'
labels: []
milestone: m-1
dependencies:
  - TASK-21.1
documentation:
  - examples/bookmarks/DECISIONS.md
parent_task_id: TASK-21
priority: high
type: feature
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
个人资料可挂在多条手写 slug 下。日常不打开浏览器，阅读存档和检索不冻结 NSH 窗口。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 可录入和修订多个虚拟路径，树可导航到分支及收藏。NSH 原生切换清洗后的 Markdown 和长图，缺图或清洗失败可恢复。
- [ ] #2 全文检索支持中英文，异步懒建、更新失效及空闲到期自动销毁可复验。没有磁盘全文索引。
<!-- AC:END -->
