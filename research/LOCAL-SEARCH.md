# 从本地文档到向量候选

TASK-14 和 TASK-15 的验证以 NSH 0.11.1 为基线。实际导出始终以目标构建的 `native-modules.json` 为准。查阅 [decision-7](../backlog/decisions/decision-7%20-%20分离-SQLite-文档、heed-键值、SDR-特征与可重建向量索引.md) 和[应用接入示例](../playground/NATIVE.md)。

## 数据从哪里来

`Fff.search` 继续匹配文件路径。`QuickSearch` 在 Windows 上补充应用枚举和拼音匹配。它们的索引和数据库都不会喂给本地文档搜索。应用自行挑选文档并提供稳定的 u32 编号、稀疏特征及稠密向量。演示使用手写向量，无需模型、网络或全盘扫描。

| 组件 | 本轮用途 | 更新时检查 |
| --- | --- | --- |
| [SQLite FTS5](https://sqlite.org/fts5.html#the_bm25_function) 和 [rusqlite](https://docs.rs/rusqlite/0.44.0/rusqlite/) | 持久化文档和正文索引，按 BM25 升序、文档 ID 升序取命中 | bundled 构建在各端包含 FTS5，支持 contentless_delete，写入失败时两表一并回滚 |
| [heed](https://github.com/meilisearch/heed) | 供应用显式打开的 UTF-8 键值库，也支撑向量快照的 LMDB | 本模块使用 0.23.1。fff-search 0.12.1 仍依赖 0.22.1。两个版本绝不打开相同目录，三个锁文件中各只有一个 lmdb-master-sys |
| [hannoy](https://github.com/nnethercott/hannoy) | 在专属临时目录中建立余弦 HNSW，按允许的文档 ID 检索 | 0.3.0 接收 `&RoaringBitmap`，候选数低于 1000 时可能线性精排。近似检索的召回率需结合真实样本测量 |
| [roaring](https://docs.rs/roaring/0.11.5/roaring/) | 同一特征空间内的交并差、重叠及 Jaccard，另用于文档倒排表 | 0.11.5 与 hannoy 类型相容。倒序输入先排序去重，避免反复搬动容器 |

[Meilisearch 的 milli 清单](https://github.com/meilisearch/meilisearch/blob/main/crates/milli/Cargo.toml)用于跟踪版本组合。此次仅接入所需的 crate。`HeedStore` 和 SQLite 独立提交。向量快照由上层按需重建，应用更新原文时应同时更换旧快照。需要共享修订、删除和重放语义时，可使用下述目录。

## 可追溯目录和可重建检索

TASK-22 将 [Folio](../examples/bookmarks/README.md) 的存储迁入 [storage/catalog](../native/src/storage/catalog)。选型与取舍见[决策 18–20](../examples/bookmarks/DECISIONS.md)。已有的四个独立类继续支持简单用途。需要多个投影共用一个真值时选择 `LocalCatalog`。

- 同一个受权名字下，文档库、键值库和目录各有自己的文件。目录用独占锁和一个有界队列串行处理 SQLite、CAS 和索引事务。耗时作业共享存储层的四个并发名额。外部处理器另有两个名额，不在运行浏览器期间占用写事务。
- SQLite 保存业务属性、BLAKE3 对象引用、标签和有向边、正文、缩略图与特征。每次提交推进 `rev`。同一 ID 多次更新只回放最新状态。删除保留墓碑及对象哈希，最后一个活动引用消失后清理文件。最近 16,384 个事务的随机标记用于辨识同号分叉。
- 首次检索在固定快照上追平两个独立水位。FTS5 独立内存连接对中日韩连续字符提取双字和单字，查询按双字或独立单字匹配。heed 保存按位的文档 ID 和按 ID 的正向码。每个命名空间独立分配 `(space_id, encoding_version, width)` 槽位，正向和倒排在一个事务更新。一个 Env 最多 16 个命名库，当前只用三张表。既有 `VectorIndex` 仍使用临时快照，尚未在此 Env 建立持久 HNSW。
- 默认空闲 120 秒后释放全文和映射，状态查询不续期。下次只增量补位表，全文从零开始。初始映射 1 MiB，达到 MapFull 后等事务退出，独占增长，单步最多 8 MiB，总量最多 256 MiB。常规 `HeedStore` 支持多句柄，不在读事务存活时调整映射。两者共用 Windows 规范路径关闭检查。
- 业务模型可在显式授权后使用一次性工具。临时目录中的 `request.json`、`response.json` 和 `asset-角色.格式` 彼此隔离。NSH 的 `process.execute` 必须精确匹配由启动器设置的 `BALDRON_CATALOG_TOOL` 绝对路径。选择程序即信任它以当前用户身份运行。请勿从归档内容或不可信输入选择可执行文件。

### 应用接入与 DIVE-MEM 预留

以有权访问同一目录的消费者为边界。[可运行的调用示例](../playground/NATIVE.md#localcatalog)展示用同一个句柄保存文档、写入应用 SDR 和检索。跨应用同步、记忆提取器、权限委托和自动关系生成均未接入。

| 需求 | 当前接口与约定 |
| --- | --- |
| 溯源 | 记录目录身份、文档 ID、附件角色与 BLAKE3 摘要。用 `get(id, 0)` 返回的 `entry.files` 查哈希。当正文清洗策略变化时原件标识不变。路径是本机位置，移动备份后可能改变。删除后库内保留锚点，但公开读取接口只返回活跃条目。 |
| 编码演进 | 用 `setSdr(id, "memory", 1, code)` 写入特征。升级编码器时改版本，两个版本可并存。`recall("memory", 1, query, 20)` 只在相同空间、版本和位宽内按重叠数返回 ID。文档与特征的 ID 不能互换。 |
| 组织与推荐 | `retag` 更新分类。`link` 写有向边，`links` 从同一条边读取两个方向。来源 `origin` 和操作者 `actor` 保持可追溯。`recommend` 使用内建词法、像素和可选语义码，应用自定义空间显式调用 `recall`。推荐只读，手动确认才写边。 |
| 业务扩展 | `attributes` 适合每条不超过 32 KiB 的 JSON 对象。需要事务内约束与独立查询时，在 [schema.sql](../native/src/storage/catalog/schema.sql) 和存储层扩展受控业务表，沿用单写者、修订和删除流程。不要从另一个连接更新运行中的库。 |
| 派生数据 | `CatalogStore` 给出一致快照，`SearchIndex` 通过文档最新状态追平。`rev` 是投影水位，连续编辑可能合并，不能充当逐事件审计日志。以后可在此 Env 加入 hannoy 命名库，持久化前还需定义向量来源、版本与重建流程。 |

#### 处理器的文件协议

进程的工作目录归宿主管理。输入为 `request.json`，输出为 `response.json`，根键使用 `result` 或 `error`。工具从标准输入读到 EOF 时结束进行中的工作。客户端调用参数和进程入口分别见 [Folio UI](../examples/bookmarks/ui/src/library.ts)、[宿主](../native/src/storage/catalog/tool.rs) 和[处理器](../examples/bookmarks/src/main.rs)。

- `import` 收到业务参数 `parameters`，返回标题、业务属性、虚拟路径、可选正文与附件清单。每项为 `{role, format}`，文件名由这两个字段生成，宿主检查大小和内容并写入 CAS。返回值不允许指定任意文件路径。
- `transform` 只接收所选 `roles` 中通过校验的文件副本。对照 `files` 判断哪些角色缺失。补丁可单独返回 `body`、`embedding` 或 `warning`，未提供正文就保留旧正文。处理失败可以从原件重试。
- `project` 仅供显式启用语义查询的消费者使用，接收 `text` 并返回本地 CLIP 的 512 维文本向量。当前投影的编码语义对应固定模型。其他编码器使用不同的应用 SDR 空间，避免混合不可比较的表征。

## 为什么要区分两套编号

SDR 的 101 代表一个活跃特征，文档 ID 101 代表某篇文档。只有先查特征对应的倒排表，才能把前者转换成后者。`searchFiltered` 先对命中任一查询特征的文档求并集，再和调用方给出的文档清单求交集。两边任一为空时返回空结果。这个清单是查询条件，应用仍要自行完成访问授权。

[Playground 的五个样例](../playground/src/searchDemo.ts)刻意让语义接近的结果分属不同空间和类别。

1. 输入「全文检索」。标题权重 5、正文权重 1，全文命中 1、2、4、5。单独做最近邻，第 4 篇最接近。
2. 当前空间排除 4。特征 101 和 207 排除 5。快照在剩余文档里按距离排序，得到 2、1。
3. 改用特征 404 得到 5，改用 500 得到空集。1 和 2 的特征重叠为 1，Jaccard 为 1/3。

这是先筛选再排序。BM25 分数和余弦距离分别显示，没有把两套量纲直接相加。前置文本搜索有条数上限，向量排序只能看到传入的候选。

## 复核方法

- 先用 `cargo test --locked --manifest-path native/Cargo.toml --lib storage::`。五篇样例覆盖过滤，另用 1024 个有效候选验证图检索不会返回范围外文档。并发释放重开、空集、维度、重复 ID 和异常回滚也有对应测试。
- 用 `node playground test --ci=RUN_ID --filter=HybridSearch` 验证实际宿主，确认运行编号导出四个类且测试进入命中结果分支。旧宿主只会验证降级提示。
- 用 `python3 -m unittest ci.test_locks` 核对锁文件。升级时对照 [upstream 清单](UPSTREAM.md)以及 [构建检查](../build.py)，同时验证新生成声明和各平台许可文件。

隔离实验里 SQLite trigram 能搜到「全文检索」，直接搜索「检索」没有结果。因此采用相同的写入和查询预处理，将汉字分开后交给 unicode61 并用短语匹配。单字和双字可以命中，反序短语不命中。它没有词典、同义词或自动繁简转换。上述实验验证功能边界，未测大规模吞吐和召回率。

## 从应用侧复核

用 NSH 0.11.1 的 Linux Native 调试构建在本地打包平台包和 SDK。新建独立应用，通过本地压缩包填充 SDK 缓存，再执行 `nsh-host setup`、`nsh check`、`nsh build --release` 和目标窗口测试。安装过程没有访问发布渠道。把[应用示例](../playground/NATIVE.md)原样作为函数调用，返回文档 42、相似度 1/3 和保存的排序偏好。重开两个数据库后能读回并删除记录。释放原始 SDR 后，交集、并集、差集的活跃位数仍为 2、4、1。

另在目标窗口创建 1,025 条 32 维向量，使用其中一条记录的文档 ID `4294967295` 检查 SQLite 和候选查询对 u32 上界的处理。建图前启动间隔为 16 毫秒的 JS 计时器。提交建图后立即发起一次 SDR 重叠计算。在一次 Linux 调试构建中，建图用了 3,307 毫秒，计时器触发 164 次，重叠计算在建图完成前返回。此实验只验证后台建图期间引擎还能调度任务。实际速度取决于数据、设备负载和编译配置。

## 预构建验收

### TASK-22 · 共享目录和 Folio

[自定义宿主实测](../examples/bookmarks/README.md#平台验收)覆盖 Native 模块、示例工具和窗口。用该轮的两份 Native 产物在本地试打 SDK，逐项比对 `LocalCatalog`、文档、关系和查询结果的声明，Windows 与 Linux 一致。两份包的注册表均保留原生搜索、Wasm 和图标能力。Windows 额外包含 `QuickSearch`。未发布本地试打包。

在 Linux x64 上将试打的 SDK 离线安装到独立工程，从配套平台包生成模块和类型。用真实 Native 窗口写入 384 条约 2,000 字符的合成资料，四次分页读取，首次查询前两份索引均未打开。首次检索时每 10 毫秒调度的界面计时器触发了 22 次。连续 25 次热查询均未重放记录。改一个分类再删除一条后，两边都只处理两个变化，删除内容已搜不到。把 TTL 设为两秒，释放后首次检索重放 384 条当前状态（含一条墓碑），持久位表重放 0 条。手动清理后两边均可完整重建。该实验检查异步调度和数据一致性，计时不代表跨机器性能承诺。

另一次窗口测试在两个命名空间中分别写入同号文档和不同版本的 SDR。第一个库对同一条边更新 16,385 次，超过历史标记保留数量。空闲关闭后重开，两份投影各处理 2 条文档状态，入链只显示最后一次说明。删除来源后入链与对应位命中均消失，第二个库的文档和自定义码仍可召回。重复打开同一个库的写句柄被拒绝。

并发验收同时向五个库发起冷查询，四个取得名额，一个收到繁忙提示并在稍后重试成功。单个文档的 221 条关联分三页读出，110 条出链和 111 条入链无遗漏或重复。删除另一端后关联列表为空。

### TASK-14 与 TASK-15 · 独立存储和向量类

[09af973 的构建记录](https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878)对应早期独立类的实现。首轮分别下载三个归档并核对 GitHub 提供的 SHA-256。Windows 和 Linux Native 中的四个检索类声明一致，Windows 另有 QuickSearch。安装和试运行方式见 [Playground](../playground/README.md)。

| 目标 | 结果与边界 |
| --- | --- |
| [Windows Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878/job/163519544964) | 83 项原生模块、3 项 QuickSearch、6 项无界面托盘和 13 项窗口测试通过。托管机没有默认输出设备，跳过 2 项需要设备的 Rust 测试。窗口验证了最小化和无设备提示。上传后通过 GitHub CLI 下载并生成绑定 |
| [Linux Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878/job/163519544856) | 93 项原生模块、6 项无界面托盘和 13 项窗口测试通过。首轮上传后 CLI 回下载失败。通过 GitHub 连接器独立下载首轮产物，校验后在另一环境从缓存加载，含 MoonBit 的 13 项窗口测试均通过。[同一提交第二次运行](https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878/job/163535906298)通过全部检查，含上传后的 CLI 下载。两份压缩包解开后的 104 个文件逐一校验相同，首次下载失败的具体原因未确定。另见[托盘与音频复核](PLAYBACK-AND-TRAY.md) |
| [Windows GPUI](https://github.com/yuyi919/custom-nsh-host/actions/runs/52824832878/job/163519544824) | 构建和归档通过，核对了宿主可执行文件及许可。未运行图形界面 |

作为兼容性检查，在锁定的旧版 SDK 上用 NSH 0.10.0 对 Linux Native 运行窗口测试，11 项通过，2 项按能力跳过。此时混合检索测试覆盖的是缺少模块时的提示。验证新功能时，应以导出的四个类和实际检索结果为准。
