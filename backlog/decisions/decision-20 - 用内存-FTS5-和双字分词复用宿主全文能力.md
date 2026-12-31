---
id: decision-20
title: 用内存 FTS5 和双字分词复用宿主全文能力
date: '2026-12-31T09:44:27Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-22.1 需要中文短语和单字、英文词、画面筛选与语义召回。现有 SqliteStore 已随 bundled SQLite 提供 FTS5。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
保留 SqliteStore 的持久短语接口。目录的 SearchIndex 使用独立内存 SQLite 连接和无正文副本的 FTS5，临时数据仅驻内存。标题、分类和正文先对连续中日韩字符取相邻双字及单字，查询仅对单字段保留单字，英文按词。按字面量绑定 MATCH，用 BM25 排名。三位词签名仅加强真实命中。画面按像素硬筛选，可选固定 512 维投影再做量化余弦重排。图文用 RRF 合并并稳定打破同分。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
沿用 decision-17 的画面与降级语义。模型进程每次处理后退出，代价是语义查询冷启动。纯属性查询不需模型。全文缓存可随空闲丢弃，下一次从零建词表。双字只近似词界，不声称具备词典分词能力。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Tantivy 能提供成熟的分段索引与查询器，但在此规模会重复引入依赖和常驻写入器。直接对未经处理的中文使用 unicode61 容易把长句视为一个词，trigram 也无法满足单字和双字。
<!-- SECTION:ALTERNATIVES:END -->

