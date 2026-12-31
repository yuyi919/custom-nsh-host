---
id: TASK-21
title: 在 examples 提供个人本地书签归档与多模态检索
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:17Z'
updated_date: '2026-12-31T09:01:01Z'
labels: []
dependencies: []
references:
  - research/LOCAL-SEARCH.md
  - research/THREADING.md
documentation:
  - examples/bookmarks/DECISIONS.md
  - examples/bookmarks/README.md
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
- [x] #1 M1 至 M3 可逐步复验，示例有启动、存储、清理、限制和各项 ADR 索引。
- [x] #2 应用不携带浏览器或 WebView。抓取、清洗、编码、建索引与查询脱离 UI 线程。只串行写入，长图不跨 TSX 桥。
- [x] #3 宿主 smoke、native、QuickSearch 及桌面与 GPUI 锁文件无改动，验证结果分平台列明。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 确认 NSH 0.11.1 组件、Windows 子进程与宿主锁文件基线。用独立决策记录集成、冷存储、检索、原生视图及分段验证。
2. 依次实施并自测归档、阅读与内存全文、图像及混合召回，按实际覆盖记录限制。
3. 隔离审查，复验原生交互和主干差异，记录运行方法。

4. 按新增分层要求核对 CatalogStore 和 SearchIndex 边界。仅派生位倒排保存在 heed，验证双水位兼容和回收。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
M1 到 M3 均已实测并完成。两轮隔离审查覆盖抓取与对象清理、SQLite 与 heed 的提交和恢复、TTL、图像语义与长查询。决策 10–17 见应用索引，16 专门记录 SQLite、heed 和内存全文的双水位选择。Linux 在正常启动和隔离窗口中验证。Windows 运行结果见 TASK-21.3。桌面主干基线 https://github.com/yuyi919/custom-nsh-host/actions/runs/52926400429 已通过 Windows Native、Windows GPUI 和 Linux Native。示例的独立 Windows 验证 https://github.com/yuyi919/custom-nsh-host/actions/runs/52934945732 同样通过。

对照主干 27921f5，native、smoke、quick-search、宿主工作流及 locks 均无差异。desktop.lock 与 gpui.lock 的 SHA-256 校验一致。主仓库 13 项 Python 和 13 项 Node 测试通过。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
feat/bookmarks 提供可本地运行的 Folio 示例，含独立 Rust 服务、系统浏览器快照、离线清洗、原生分类树与阅读器、三模式检索和可选本机模型。目录与原件可单独备份，派生索引可删除重建。Windows 与 Linux 验证已通过，macOS 和 Windows CLIP 实际推理未测，未合并本示例或发布新宿主。
<!-- SECTION:FINAL_SUMMARY:END -->
