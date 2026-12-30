---
id: decision-7
title: 分离 SQLite 文档、heed 键值、SDR 特征与可重建向量索引
date: '2026-12-30T19:06:54Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-14、TASK-15。fff-search 间接使用的 heed 0.22 不提供应用数据库。hannoy 0.3 使用 heed 0.23 和 roaring 0.11，候选位图中的号码是文档 ID。用户希望减少 JS 和 Rust 间复制并避免阻塞界面。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
SqliteStore 提供参数化的文档与 FTS5 BM25 操作，HeedStore 在独立授权目录保存键值。VectorIndex 在独立临时 LMDB 里批量建立可重建的余弦 HNSW。Sdr 不可变，JS 只持有 NSH 原生引用。先将活跃特征经倒排表映射到文档 ID，再与显式候选取交集交给 hannoy。重活遵循 decision-6 的有界工作线程策略。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
应用负责稳定的 u32 ID 和向量生成。SQLite 与 LMDB 之间没有共同事务，索引只代表一次构建快照。持久化索引、变更日志和任意 SQL 超出本轮范围。默认不扫描文件或启动索引服务。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
仅使用 fff 无法排序文档正文。把特征位直接传给候选接口会混淆编号空间。进程内复用 fff 数据目录会破坏 LMDB 的打开约束。
<!-- SECTION:ALTERNATIVES:END -->

