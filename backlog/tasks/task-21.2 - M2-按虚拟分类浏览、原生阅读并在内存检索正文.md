---
id: TASK-21.2
title: M2 按虚拟分类浏览、原生阅读并在内存检索正文
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:44Z'
updated_date: '2026-12-31T08:20:01Z'
labels: []
milestone: m-1
dependencies:
  - TASK-21.1
documentation:
  - examples/bookmarks/DECISIONS.md
  - examples/bookmarks/README.md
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
- [x] #1 可录入和修订多个虚拟路径，树可导航到分支及收藏。NSH 原生切换清洗后的 Markdown 和长图，缺图或清洗失败可恢复。
- [x] #2 全文检索支持中英文，异步懒建、更新失效及空闲到期自动销毁可复验。没有磁盘全文索引。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 核对 NSH 0.11.1 Tree、TextView、Image 布局与离线能力，在本地窗口运行手写分类、编辑、多路径浏览、分页和双视图。
2. 在独立检索线程用 SearchIndex 隔离 Tantivy 内存 BM25。CatalogStore 按 rev 向索引提供新增、修改和删除。分词不引入外部词典。
3. 以时钟和临时库实测懒建、增量、空闲释放。原生窗口复验中文查询、错误恢复、关窗和图片读取。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
15 项 Rust 测试含真实浏览器、变更合并、TTL 自动回收、无更新增量为 0、反序词不命中。NSH 0.11.1 check 和 Linux Native 窗口测试通过，复验隐藏与仅 HTML 开关、等待值复位、两条分类、树叶、阅读与 1280×2291 WebP 加载、中文检索、编辑、删除。Windows GNU 目标 cargo check --tests 通过，未实机测试。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
原生 Tree、TextView 和 Image 经真实窗口复核。搜索线程只在首次查询时初始化 SearchIndex，Tantivy 使用 RAM Directory，不持久化全文。下一阶段增加独立的派生位倒排和可选语义通道。
<!-- SECTION:FINAL_SUMMARY:END -->
