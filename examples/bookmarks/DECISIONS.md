# 书签归档的架构决策

[TASK-21](../../backlog/tasks/task-21%20-%20在-examples-提供个人本地书签归档与多模态检索.md) 按三个里程碑交付。正式决策由 Backlog 维护。

- [ADR 10 · 用独立 Rust sidecar 驱动书签示例和本机浏览器](../../backlog/decisions/decision-10%20-%20用独立-Rust-sidecar-驱动书签示例和本机浏览器.md)
- [ADR 11 · 用 SQLite 元数据和不可变文件保存书签快照](../../backlog/decisions/decision-11%20-%20用-SQLite-元数据和不可变文件保存书签快照.md)
- [ADR 12 · 将 CDP 单次抓取与断网清洗分开](../../backlog/decisions/decision-12%20-%20将-CDP-单次抓取与断网清洗分开.md)
- [ADR 13 · 用内存 BM25、heed 位倒排和排名融合检索书签](../../backlog/decisions/decision-13%20-%20用内存-BM25、heed-位倒排和排名融合检索书签.md)
- [ADR 14 · 用 NSH 原生文件树和双视图阅读个人归档](../../backlog/decisions/decision-14%20-%20用-NSH-原生文件树和双视图阅读个人归档.md)
- [ADR 15 · 书签示例按归档、阅读、图文检索分阶段验收](../../backlog/decisions/decision-15%20-%20书签示例按归档、阅读、图文检索分阶段验收.md)
- [ADR 16 · 用 rev 追平 SQLite 真值与可丢弃的 heed 和 Tantivy 索引](../../backlog/decisions/decision-16%20-%20用-rev-追平-SQLite-真值与可丢弃的-heed-和-Tantivy-索引.md)
- [ADR 17 · 用画面属性和可选的本机 CLIP 处理文本搜图](../../backlog/decisions/decision-17%20-%20用画面属性和可选的本机-CLIP-处理文本搜图.md)

## 分阶段验收

- [TASK-21.1 · M1 保存本机浏览器快照并支持独立离线清洗](../../backlog/tasks/task-21.1%20-%20M1-保存本机浏览器快照并支持独立离线清洗.md)
- [TASK-21.2 · M2 按虚拟分类浏览、原生阅读并在内存检索正文](../../backlog/tasks/task-21.2%20-%20M2-按虚拟分类浏览、原生阅读并在内存检索正文.md)
- [TASK-21.3 · M3 用文本查询本地画面、正文及融合结果](../../backlog/tasks/task-21.3%20-%20M3-用文本查询本地画面、正文及融合结果.md)
