---
id: decision-16
title: 用 rev 追平 SQLite 真值与可丢弃的 heed 和 Tantivy 索引
date: '2026-12-31T08:01:52Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21。用户指定 SQLite 作为唯一控制面，heed 承载可重建的 Roaring 位倒排，Tantivy 只驻内存。Windows 需避免大映射预分配和未关闭的独占文件。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
CatalogStore 负责真值和按 rev 获取最新变更。SearchIndex 按首次查询懒建，独立维护内存全文水位和持久稀疏水位。每批按序删除旧位和旧文档、插入现状。heed 在一个写事务中提交正向位表、倒排表及已处理 rev。冷启动从零重建 Tantivy，只给 heed 应用落后部分。索引 Env 采用命名库并保留 hannoy 所需空间。到期由检索线程主动丢弃查询、模型和索引，等待 Env 关闭事件再重开。只在无活动事务时从小映射按需增长，失败回滚并限量重试。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
磁盘上允许保留小型派生 LMDB，不能依赖它恢复正文。配置版本或数据库身份不同、派生水位超前、损坏或文件膨胀时先关闭再仅重建专属索引目录。查询与归档均在后台，落盘串行。拒绝在仍有映射时删除文件。达到上限时明确报告并允许重试。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
只在修改时同步更新索引会拖慢归档。仅用时间戳漏掉同一秒内的修改。单一水位会让 TTL 后空的 Tantivy 漏索引。为 heed 预分配大文件对 Windows 不友好。
<!-- SECTION:ALTERNATIVES:END -->

