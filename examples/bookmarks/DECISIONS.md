# Folio 的架构决策

本页索引 Backlog 中的决策和验证记录。当前实现以 [TASK-22 · 共享自定义宿主](../../backlog/tasks/task-22%20-%20让-Folio-直接运行在自定义宿主并共享本机检索栈.md) 为准。

## 当前边界

- [ADR 21 · 由 SDK 统一准备 NSH 工具链和启动桌面宿主](../../backlog/decisions/decision-21%20-%20由-SDK-统一准备-NSH-工具链和启动桌面宿主.md)。版本、绑定和 Windows 进程管理由 SDK 负责。Folio 只准备临时工程和按需工具。
- [ADR 18 · 自定义桌面宿主与按需工具](../../backlog/decisions/decision-18%20-%20由自定义桌面宿主管理目录，外部工具只做按需转换.md)。NSH 加载宿主导出的类。CDP、离线清洗和可选推理属于外围工具。
- [ADR 19 · LocalCatalog 的 SQLite 真值、对象与派生检索](../../backlog/decisions/decision-19%20-%20用分库的-LocalCatalog-统一-SQLite-真值、不可变对象和派生-SDR-倒排.md)。包含命名空间、带版本的空间、删除墓碑、关系和 Windows 关闭协议。
- [ADR 20 · 内存 FTS5 与中日韩双字](../../backlog/decisions/decision-20%20-%20用内存-FTS5-和双字分词复用宿主全文能力.md)。复用 bundled SQLite，词法与画面结果按排名融合。

## 沿用的约定

- 宿主遵循 [ADR 6 · 异步线程](../../backlog/decisions/decision-6%20-%20耗时启动放入有界工作线程，交互控制保留同步语义.md) 和 [ADR 7 · 原生存储与检索分工](../../backlog/decisions/decision-7%20-%20分离-SQLite-文档、heed-键值、SDR-特征与可重建向量索引.md)。独立存储类保留原来的用途。
- 示例遵循 [ADR 12 · 单次 CDP 和离线清洗](../../backlog/decisions/decision-12%20-%20将-CDP-单次抓取与断网清洗分开.md)、[ADR 14 · 原生文件树与双视图](../../backlog/decisions/decision-14%20-%20用-NSH-原生文件树和双视图阅读个人归档.md) 和 [ADR 17 · 像素属性与可选 CLIP](../../backlog/decisions/decision-17%20-%20用画面属性和可选的本机-CLIP-处理文本搜图.md)。模型按次启动，索引按空闲时间释放。

## 验收入口

- [TASK-22.1 · 宿主、导出与 SDK](../../backlog/tasks/task-22.1%20-%20在宿主存储层提供可复用的目录、显式关联与分层检索.md)。测试覆盖分库、回放、扩容、故障恢复和手动建链。
- [TASK-22.2 · Folio 与按需工具](../../backlog/tasks/task-22.2%20-%20Folio-改用原生目录和按需抓取、清洗与推理工具.md)。真实浏览器只访问测试用本地页面，窗口通过自定义宿主运行。
- [TASK-22.3 · 跨平台与文档](../../backlog/tasks/task-22.3%20-%20核验自定义宿主、锁文件与-Folio-跨平台链路.md)。平台结果按实测记录。命令见[示例说明](README.md)。

## 历史

[TASK-21 · 初版](../../backlog/tasks/task-21%20-%20在-examples-提供个人本地书签归档与多模态检索.md) 按 [ADR 15 · M1 至 M3](../../backlog/decisions/decision-15%20-%20书签示例按归档、阅读、图文检索分阶段验收.md) 完成 [TASK-21.1 · 归档](../../backlog/tasks/task-21.1%20-%20M1-保存本机浏览器快照并支持独立离线清洗.md)、[TASK-21.2 · 阅读](../../backlog/tasks/task-21.2%20-%20M2-按虚拟分类浏览、原生阅读并在内存检索正文.md)、[TASK-21.3 · 图文检索](../../backlog/tasks/task-21.3%20-%20M3-用文本查询本地画面、正文及融合结果.md)。以下决策已在 Backlog 中正式替代，仅用于追溯。

| 旧决策 | 当前决策 |
| --- | --- |
| [ADR 10 · 常驻独立服务](../../backlog/decisions/decision-10%20-%20用独立-Rust-sidecar-驱动书签示例和本机浏览器.md) | ADR 18 |
| [ADR 11 · 示例独立元数据与对象库](../../backlog/decisions/decision-11%20-%20用-SQLite-元数据和不可变文件保存书签快照.md)、[ADR 16 · 示例内维护派生索引](../../backlog/decisions/decision-16%20-%20用-rev-追平-SQLite-真值与可丢弃的-heed-和-Tantivy-索引.md) | ADR 19 |
| [ADR 13 · Tantivy 与位倒排](../../backlog/decisions/decision-13%20-%20用内存-BM25、heed-位倒排和排名融合检索书签.md) | ADR 20 |
