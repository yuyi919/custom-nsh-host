---
id: decision-19
title: 用分库的 LocalCatalog 统一 SQLite 真值、不可变对象和派生 SDR 倒排
date: '2026-12-31T09:44:25Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-22.1 延续 decision-7。Folio、记忆应用等需要可追溯对象、显式关联、可回放特征和可靠的 Windows 生命周期。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
每个授权 namespace 使用独立目录、SQLite、单写锁与派生 Env。文档通过有界 JSON 扩展业务属性。对象引用保留内容哈希和角色，正文与层级标签、带方向的显式边独立。标签和边记录 origin、actor，双向查询同一行，推荐不自动写边。文档、标签和关联保留删除墓碑。每次逻辑变更在同一事务分配单调 rev 和随机标记。CatalogStore 提供稳定快照，SearchIndex 首查按两个水位分批追平，验证身份及历史标记。SQLite 存稀疏特征，heed 用同一个 Env 持有正向与 Roaring 位表并为 hannoy 留命名库。键隔离 space_id、编码版本和宽度。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
索引空闲默认 120 秒主动释放。等待规范路径对应的关闭事件，Windows 按 heed 的文件 URL 规则处理别名。独占映射从 1 MiB 起步，MapFull 先退出事务，再以最大 8 MiB 步幅增长至 256 MiB。重建只触及已关闭的派生文件。应用在授权根内管理本地库，禁止外部进程在使用中改写或移动文件。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
让所有应用各自分配全局位段会让不同模型静默串扰。直接对业务库暴露 SQL 或共享可随时调整大小的 Env 会削弱授权与并发边界。
<!-- SECTION:ALTERNATIVES:END -->

