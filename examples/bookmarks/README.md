# Folio · 本地书签

用本机 Chrome、Edge 或 Chromium 保存网页，断网后在 NSH 原生窗口里看正文、看长图、查收藏。默认配置不需要模型。代码和 Cargo 锁文件都在这个示例里，启动时无需重编自定义宿主。

## 启动

安装 Rust 1.92+、平台 C 工具链、[NSH 0.11.1 桌面 CLI](https://github.com/longbridge/nsh/releases/tag/v0.11.1) 和一个浏览器。Windows 推荐 MSVC 与 Visual Studio 的 C++ 桌面工作负载。首次构建需要获取 Cargo 依赖。

```sh
cd examples/bookmarks
cargo run --locked
```

应用会启动 Rust 本地服务和 `nsh run`。NSH 只获准读取库内图片目录并向本次会话的回环端口发送请求。直接在 `ui/` 启动 NSH 会缺少本地服务。修改 TSX 后重启示例即可。

| 可选环境变量 | 用途 |
| --- | --- |
| `NSH_BIN` | NSH CLI 可执行文件的绝对路径。默认在 PATH 里找 `nsh` |
| `BOOKMARK_BROWSER` | 浏览器可执行文件的绝对路径。默认查 Windows 常用安装位置、macOS Applications 或 Linux PATH |
| `BOOKMARK_TTL_SECONDS` | 无查询时释放检索引擎的秒数，默认 120，可设 1–3600 |

## 保存和阅读

1. 点击「新建归档」，输入完整的 HTTP(S) 地址。虚拟分类可以填 `dev/rust/lmdb, design/ui`。用斜杠分层，多个路径用逗号隔开，留空进入「未分类」。同一条收藏可在多处显示，按时间浏览时只出现一次。
2. 按本次需求勾选隐藏图片，或设置页面加载完成后的额外等待时间（0–60000 毫秒，默认 0）。正常归档保存原始 HTML 响应正文、渲染后的 DOM、MHTML 和 WebP 全页长图。「跳过截图，仅归档 HTML」只保存前两项，额外等待归零。
3. 保存后从左侧文件树打开收藏，切换「阅读正文」和「网页长图」。用「归档信息」改分类、查看文件位置或确认删除。最后一条引用删除后才会回收共享文件。
4. 快照提交成功后，后台单独清洗正文、生成缩略图和稀疏特征。清洗失败仍保留原件。「重新清洗」只读取已有文件，适用于断网重试和启用模型后补算已有截图。

浏览器只在新增归档时启动。每次使用新建的临时配置和 CDP 端口，无需提供个人浏览器的登录信息。登录墙、框架、严格的页面样式策略和未触发的懒加载会影响结果。等待期间跨文档跳转会中止保存。隐藏图片只影响显示，原始文件仍可能含有图片和链接。

## 用文字搜索

输入 1–256 个字符，回车或点「搜索」，最多返回 200 条。切换模式会重跑当前查询。「清除」或「返回目录」回到文件树。

| 模式 | 检索范围 | 可以试试 |
| --- | --- | --- |
| 仅文本（默认） | 标题、分类和清洗正文。中日韩文字按相邻字对或单字匹配，英文按词且忽略大小写 | `检索`、`Rust`、`sqlite` |
| 仅图像 | 只使用截图像素的特征，自动打开命中的长图。仅 HTML 的收藏不会命中 | `顶部红色`、`深色`、`蓝色 长图`、`top red bottom blue` |
| 图文混合 | 两个通道按排名融合（RRF），同时命中会得到加分。缺少图像证据时仍能返回文本结果 | `Rust 红色`、`dark terminal` |

默认图像词覆盖黑、白、灰、红、橙、黄、绿、青、蓝、紫、粉、棕等颜色，支持顶部、底部、左侧、右侧和中央，以及明暗、饱和度、对比度和长宽特征。识别以 72 × 72 像素采样为准。全图颜色至少占 5%，指定区域至少占该区域的 22%，小图标可能不会被召回。多个明确属性需要同时满足。描述物体或场景时可以启用[本地 CLIP](docs/clip.md)。

![同一网页分别归档为完整快照和仅 HTML，搜索红色时只命中带图的那条](docs/image-search.png)

上图来自 NSH Linux 窗口测试。示例网页由测试进程在回环地址提供。

## 备份与索引

| 系统 | 数据目录 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\dev.baldron.bookmarks` |
| macOS | `~/Library/Application Support/dev.baldron.bookmarks` |
| Linux | `$XDG_DATA_HOME/dev.baldron.bookmarks`，默认 `~/.local/share/dev.baldron.bookmarks` |

**备份前先退出应用。** 把 `library.id`、`library.sqlite` 及同名 WAL 文件、`pages/`、`images/` 一起复制。恢复时使用同一份备份，省略 `derived-postings/`。遇到身份不匹配先核对备份，避免用空库覆盖原件。每个目录只允许一个实例。个人存档未加密，请只保存自己有权归档的内容，避免在浏览器直接打开不可信的原始归档。

左下角「索引」可查看冷热状态。点击「清理索引缓存」会释放内存、关闭映射并删除受管派生文件，保留全部归档。下次搜索自动重建。Windows 报文件占用时先关闭其他实例，等待映射释放。不要在应用运行时手动移动或删除映射文件。

### 数据流与边界

- [真值存储](src/catalog.rs)由 SQLite 实现。变更在事务内分配递增的 `rev`。每个书签保留最新状态或删除标记。原件按 BLAKE3 去重，先写 CAS 再提交目录。SQLite 只保存正文、元数据、每条记录的 SDR 和不超过 32 KiB 的缩略图。高清图留在磁盘，TSX 只收到路径、宽高等元数据。
- [检索引擎](src/index/mod.rs)首次查询才打开。Tantivy 使用 `create_in_ram`、无词典 Bi-gram 和 BM25。heed 的单个 Env 承载可丢弃的 Roaring 位倒排、正向码和水位，预留同一 Env 的其他命名库给将来的 hannoy。两者独立追平，空闲释放后全文从零重建，位表只补差量。近期 16384 个变更各有一个短标记，旧索引超出窗口、历史分叉或版本不符时会重新构建。
- [映射管理](src/index/postings.rs)从 1 MiB 起步，写满时回滚事务，再按需扩容，单次最多增加 8 MiB，总上限 256 MiB。达到上限可先清理缓存以消除空页。重建后仍超限时需减少库规模或调整实现。空闲关闭会等待 heed 的关闭事件。
- [后台线程](src/workers.rs)分别负责读、写和检索。抓取、清洗、SDR、索引和查询都在 Rust 端执行。写操作串行，冷建按 SQLite 一致性读快照分批进行。Windows 上通过 [process-wrap](src/child.rs) 为 NSH 和浏览器配置 JobObject、KillOnDrop 和 CREATE_NO_WINDOW。Unix 使用独立进程组。Linux 在系统允许时还会回收分离的辅助进程。在限制进程回收的容器里，建议为容器启用 init。
- NSH 原生 `Tree`、`TextView` 和 `Image` 负责目录、Markdown 与本机 WebP。正文不自动打开链接或加载外部图片。每页最多 12000 个 Unicode 字符，超长代码块可能在分页处断开。长图按宽度缩放后纵向滚动。
- HTML 使用浏览器解码的响应正文，不含 HTTP 传输头。原始和渲染 HTML 各限 16 MiB，MHTML 限 64 MiB，清洗后正文限 4 MiB。全页截图超过 16000 像素单边或 2400 万像素时等比缩小。

## 开发验证

在 `examples/bookmarks` 执行。下列抓取测试只访问本机临时网页，窗口测试也使用独立的临时书签库。

```sh
cargo test --locked
cargo test --locked --lib -- --include-ignored --test-threads=1
cargo run --locked -- --test-ui
nsh check ui
```

窗口测试需要桌面或有图形支持的隔离显示环境。可将环境变量 `BOOKMARK_TEST_SHOTS` 设为已存在的绝对目录，保存测试窗口截图。测试检查归档选项、分类树、Markdown、长图解码、三种模式、清理索引后重建和删除。更多内容见[架构决策与分阶段验收](DECISIONS.md)及[本地 CLIP 验证](docs/clip.md)。
