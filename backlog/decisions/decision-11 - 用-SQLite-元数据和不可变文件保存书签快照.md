---
superseded_by: decision-19
updated_date: '2026-12-31T09:44:40Z'
id: decision-11
title: 用 SQLite 元数据和不可变文件保存书签快照
date: '2026-12-31T07:54:21Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.1。SQLite 是唯一目录真值，WAL 以外的派生索引必须可删除。HTML、MHTML 与 WebP 太大，不能进入控制库。断网后仍应能重做清洗。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
L0 用 bundled SQLite 记录元数据、虚拟 slug、单次选项、对象名、正文、限尺寸缩略图和每条记录的离线稀疏特征。通过 CatalogStore 隔离目录读写和变更读取。每次添加、编辑、派生更新和删除都在同一事务推进单调 rev。每个 ID 只保留最后一次变更，左联缺失条目表示删除。库有独立身份，防止误复用其他库的索引。原始正文、DOM、MHTML 与 WebP 各按 BLAKE3 去重。临时文件与成品同卷，先持久化文件再提交 SQLite。离线派生单独执行。删除先提交，再清扫无引用的受管文件。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
文件和数据库没有跨资源事务，故障可能暂留孤儿文件，启动时重试回收。目录写者持有实例锁。备份在应用关闭后复制 SQLite 和对象目录。每个已删除编号保留轻量墓碑。快照未加密，可能含个人信息。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
不把目录与索引分散为两个权威数据库。heed 只担任可丢弃的派生层，见 decision-16。按标签建物理目录无法自然表达多重分类。
<!-- SECTION:ALTERNATIVES:END -->

