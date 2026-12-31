---
superseded_by: decision-19
updated_date: '2026-12-31T09:44:43Z'
id: decision-16
title: 用 rev 追平 SQLite 真值与可丢弃的 heed 和 Tantivy 索引
date: '2026-12-31T08:01:52Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21。用户指定 SQLite 作为唯一控制面，heed 承载可重建的 Roaring 位倒排，Tantivy 只驻内存。Windows 需避免大映射预分配和未关闭的独占文件。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
CatalogStore 提供列表、详情和固定水位的 CatalogSnapshot，CatalogWriter 仅由写线程持有。SQLite 在同一事务内为保存、清洗、编码、改分类与删除分配自增 rev，每个书签只留最新状态或删除标记。最近 16384 次变更各有一个 16 字节随机标记，用来区分从同一份备份产生的不同历史。

SearchIndex 由检索线程首次按需打开。Tantivy 从零建内存全文，heed 只补自己的水位差。SQLite 的 WAL 读快照保证跨批一致。每批最多 64 项，正文合计以 2 MiB 为软上限，单个大文档独占一批。每批写入共用一个互斥锁，归档可在批次之间提交。一个 heed 写事务同步提交正向位表、Roaring 倒排、rev 与对应标记。同一 Env 设置 16 个命名库名额，预留给后续 hannoy。

无查询时默认 120 秒由检索线程主动释放 Tantivy、查询模型和 Env。用 prepare_for_closing 等待映射释放，在重开和重建前检查 env_closing_event。初始映射 1 MiB，遇到 MapFull 终止事务并在没有活跃事务时按需扩容。每次最多增加 8 MiB，总上限 256 MiB。

heed 0.23 打开环境时登记规范路径，查询关闭事件时直接按键查找。两侧统一规范化目录，Windows 另按 heed 的规则转换文件 URL，避免临时目录的长短路径写法导致漏查。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
只有派生位表落盘。身份、格式、历史标记或水位不匹配、标记过期、命名库不齐、检测到截断或文件超限时，先关闭再仅清理 derived-postings 内受管的文件。LMDB 末端空闲页有时不会实际写入。遇到这种短文件，用提交时记录的 free-tail 小标记核对事务和长度，避免误判。缺失标记时保守重建。达到上限时提示清理缓存，拒绝删除仍有映射的文件。目录、原件、缩略图和 SDR 不依赖索引存活。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
只在修改时同步更新索引会拖慢归档。仅用时间戳漏掉同一秒内的修改。单一水位会让 TTL 后空的 Tantivy 漏索引。为 heed 预分配大文件对 Windows 不友好。
<!-- SECTION:ALTERNATIVES:END -->

