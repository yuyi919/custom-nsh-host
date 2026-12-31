---
id: TASK-21.3
title: M3 用文本查询本地画面、正文及融合结果
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:45Z'
updated_date: '2026-12-31T08:44:14Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 在归档的独立派生阶段计算文本位、截图可见属性位和受限缩略图。图像编码只读取本地 WebP，增加可选 CPU CLIP 与固定权重验证。
2. 为 SearchIndex 接入 heed 命名库、原生 Roaring 正反位表与独立水位。测试合并修改、删除、跨 TTL 追平、损坏重建、映射关闭和扩容。
3. 按查询文本分别召回，稳定 RRF 融合，在 NSH 窗口验证三个模式与无图降级。更新说明、独立评审，核对平台和锁文件。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
已接入目录快照、按批追平、稀疏位倒排和 NSH 三种检索模式。隔离审查指出备份分叉、文件截断、长查询误召回、区域绑定与冷建占锁风险。已用短变更标记、命名库与文件长度验证、逐词求交、按区域绑定和 WAL 读快照处理。Linux 上带真实 Chromium 与可选本机 CLIP 的 27 项测试通过，扩容重开专测连续 32 轮通过。窗口测试覆盖同页面有图和无图时三种模式、清理缓存再查、删除最后一条。计划另用独立临时分支手动验证 Windows，避免向常规宿主流水线新增任务。
<!-- SECTION:NOTES:END -->
