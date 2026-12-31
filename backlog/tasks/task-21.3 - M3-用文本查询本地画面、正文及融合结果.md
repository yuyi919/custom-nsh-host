---
id: TASK-21.3
title: M3 用文本查询本地画面、正文及融合结果
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:45Z'
updated_date: '2026-12-31T09:00:45Z'
labels: []
milestone: m-2
dependencies:
  - TASK-21.2
documentation:
  - examples/bookmarks/DECISIONS.md
  - examples/bookmarks/README.md
  - examples/bookmarks/docs/clip.md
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
- [x] #1 持久化离线编码的文本和像素 SDR、小缩略图。相同正文不同截图能够凭画面区分，无截图不会凭正文命中图像模式。
- [x] #2 NSH 可以用文本触发三种模式。SearchIndex 使用可丢弃的 heed 位倒排和内存全文。验证增量追平、删除、TTL 关闭映射、重新打开、按需扩容和独立重建。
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

验证时发现 Windows 的目录长短路径导致关闭事件查询失败。统一到 heed 的规范路径后，TTL 测试可拿到活动事件并等待实际关闭。测试站点改用 Axum 处理并发预连接和分段请求，抓取期间的跳转由真实 CDP 第二次导航触发。Windows Server 2025 对应 1e1a16b 的验证 https://github.com/yuyi919/custom-nsh-host/actions/runs/52934945732 全部通过，27 项 Rust 测试、Edge 原生窗口和可选 CLIP 编译检查。临时验证分支已清理。

Linux 最终代码 d9acc1f 通过 28 项默认测试，启用固定 CLIP 和 ONNX Runtime 1.24.4 时 30 项全过。两种配置均通过 NSH 0.11.1 窗口场景和 Clippy。Linux 单独新增了分离进程回收测试，Windows GNU 目标复检通过。默认启动的临时 GTK 库保存后关闭站点，用 v1 目录重开，验证自动升级、离线清洗、仅图像检索、TTL 释放并再次唤醒。示例 1280 × 2041 WebP 留在文件系统，SQLite 缩略图 3324 字节、文本 SDR 1566 字节、图像 SDR 42 字节。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
以 SQLite 为唯一真值。首次检索按两个 rev 追平 heed 位表与内存 Tantivy，空闲后释放。NSH 可查询文字、画面或融合排名，也可丢弃派生缓存。无模型时只识别明确的画面属性。固定 CLIP 已在 Linux 跑通真实图文编码与重排，未验证 Windows 上的模型推理或 macOS。
<!-- SECTION:FINAL_SUMMARY:END -->
