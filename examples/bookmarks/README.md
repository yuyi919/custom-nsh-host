# Folio · 本地书签

Folio 用本机 Chrome、Edge 或 Chromium 归档网页。窗口运行在本仓库的 **NSH 0.11.1 自定义 Native 宿主**。目录、全文、画面检索、手动链接和阅读直接使用 `baldron-nsh-native`。日常浏览不需要常驻服务、模型或浏览器。

## 从仓库根运行

准备 Node.js 22.13+、npm、curl 和 tar。Linux 使用桌面会话并安装 [Native 所需的系统库](../../playground/README.md#启动)。从仓库根目录运行，首次需联网获取[锁定的 SDK](../../playground/package-lock.json)、匹配的官方 CLI 和自定义宿主。

```sh
node examples/bookmarks --no-tool
```

需要归档时，安装 Rust 1.92+ 和平台 C 工具链（Windows 用 MSVC），然后执行 `node examples/bookmarks`。首次会编译 `folio-tool`，之后复用。修改工具后执行 `node examples/bookmarks setup` 重新准备。`--no-tool` 在 Windows 和 Linux 都无需 Cargo。

[示例入口](run.mjs)通过[统一 SDK](../../sdk/README.md)校验二进制、版本与 `LocalCatalog` 导出，在临时工程安装实际模块映射和声明。界面源码变化会同步过去。版本或导出不匹配会停止，直接执行 `nsh run` 会绕开这些检查。

试验其他宿主时，执行 `node examples/bookmarks --ci=RUN_ID --no-tool`。编号取自[已上传对应 Native 的运行](https://github.com/yuyi919/custom-nsh-host/actions/workflows/hosts.yml)，需登录 GitHub CLI。`--ci` 跟随主分支。每次命令都需显式选择，否则使用锁定预发布。也可设置 `NSH_HOST_DIR` 指向含 `native-modules.json`、`icons/` 和 `runtime/` 的解压根目录，Windows 还需 `tools/nsh-launch.exe`。不要同时设置 `--ci`。

| 运行选项或环境变量 | 用途 |
| --- | --- |
| `--no-tool` | 关掉新增归档、重新清洗和推理，移除进程授权。阅读、分类、编辑关系、三模式基础检索和删除仍可用 |
| `--clip` | 显式启用[离线 CLIP](docs/clip.md)。先配置本地模型与 ONNX Runtime，启动时也要带此参数 |
| `NSH_BIN` | 显式指定与宿主配套的 CLI，默认由 SDK 准备 |
| `FOLIO_TOOL` | 使用自己提供的可信 `folio-tool` 绝对路径，跳过工具编译。须与所选功能匹配 |
| `BOOKMARK_BROWSER` | 本机浏览器可执行文件绝对路径，默认探测系统安装位置 |
| `BOOKMARK_TTL_SECONDS` | 检索空闲释放时间，默认 120，范围 1–3600 秒 |

## 保存和阅读

1. 点击「新建归档」，输入完整的 HTTP(S) 地址。虚拟分类可以填 `dev/rust/lmdb, design/ui`。用斜杠分层，多个路径用逗号隔开，留空进入「未分类」。同一条收藏可在多处显示，按时间浏览时只出现一次。
2. 按本次需求勾选隐藏图片，或设置页面加载完成后的额外等待时间（0–60000 毫秒，默认 0）。正常归档保存原始 HTML 响应正文、渲染后的 DOM、MHTML 和 WebP 全页长图。「跳过截图，仅归档 HTML」只保存前两项，额外等待归零。
3. 保存后从左侧文件树打开收藏，切换「阅读正文」和「网页长图」。用「归档信息」改分类、查看文件位置或确认删除。最后一条引用删除后才会回收共享文件。
4. 保存快照时宿主计算像素特征和缩略图。提交成功后，后台单独清洗正文并更新文本特征。清洗失败仍保留原件。「重新清洗」只读取已有文件，适用于断网重试和启用模型后补算已有截图。
5. 打开「双向链接」，按标题、分类或编号找目标，也可点「相似推荐」。添加说明并点「建立链接」后才会写入。目标会显示入链，双方均可跳转或移除关系，正文保持原样。

浏览器只在新增归档时启动。每次使用新建的临时配置和 CDP 端口，无需提供个人浏览器的登录信息。登录墙、框架、严格的页面样式策略和未触发的懒加载会影响结果。等待期间跨文档跳转会中止保存。隐藏图片只影响显示，原始文件仍可能含有图片和链接。

![Folio 中的一条手动出链、关联说明与推荐入口](docs/links.png)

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

## 存储、备份与旧库

新库位于 `${dataDir}/baldron-search/db-folio/catalog/`。开发模式的应用 ID 是 `dev.baldron.bookmarks`。实际文件位置可以在「归档信息」核对。

| 系统 | 默认 `dataDir` |
| --- | --- |
| Windows | `%APPDATA%\dev.baldron.bookmarks` |
| macOS | `~/Library/Application Support/dev.baldron.bookmarks` |
| Linux | `$XDG_DATA_HOME/dev.baldron.bookmarks`，默认 `~/.local/share/dev.baldron.bookmarks` |

**备份前先退出应用**。一起复制 `library.id`、`catalog.sqlite` 及其 WAL 文件、`objects/`，恢复时使用同一套。可省略 `derived-postings/`。若身份校验不通过，检查备份的完整性。每库仅一个写入者。存档未加密，请只保存自己有权归档的内容，避免在浏览器中打开不可信的原始文件。软删除会清空活动正文、业务字段和特征，但仍保留分类、关系说明和对象哈希等墓碑信息。清理索引不会移除这些信息。不再引用的文件若暂时被占用，会在下次打开时重试回收。

从旧版迁移时先关闭旧进程并备份。指定含 `library.sqlite`、`library.id`、`pages/` 和可选 `images/` 的旧目录。旧版 Windows 默认在 `%LOCALAPPDATA%\dev.baldron.bookmarks`。新库和旧库在 Linux 上可共用应用数据根目录。

```sh
node examples/bookmarks --import-legacy="/absolute/path/to/dev.baldron.bookmarks"
```

启动器只对显式指定的 v1/v2 数据库制作临时副本，工具按条校验原件哈希。已存在的来源按旧库标识和原编号跳过，损坏的记录会单独报告，可修复后再运行。保留原始时间、分类、抓取参数和已有 Markdown。旧索引无需迁移，启用 `--clip` 时可以单独补算截图。导入结束后下次正常启动即可。

## 宿主边界与限制

- [LocalCatalog](../../native/src/storage/catalog/mod.rs) 维护 SQLite 真值和不可变的 BLAKE3 文件。正文和小缩略图进入 SQLite，HTML、MHTML 与大图留在 CAS。跨桥仅传分页正文、路径、尺寸和元数据。分类与显式边记录来源和操作者。删除保留修订墓碑与哈希锚点，最后一个活跃引用消失后回收文件。
- [索引](../../native/src/storage/catalog/search.rs) 在首次查询或请求推荐时懒打开。内存 FTS5 用无词典双字分词和 BM25，heed 存按空间及编码版本隔离的 Roaring 位倒排，两个投影按各自的 `rev` 追平。空闲时释放映射和全文缓存。点击「索引」可查看或清理派生数据，下一次搜索再从 SQLite 重建。
- [映射管理](../../native/src/storage/environment.rs) 从 1 MiB 起步，写满后退出事务再独占扩容，单次最多 8 MiB，总上限 256 MiB。达到上限可先清理缓存以消除空页。重建后仍超限时需缩小数据规模。普通多句柄 `HeedStore` 保留原容量策略。
- [宿主后台队列](../../native/src/storage/catalog/service.rs)串行化写操作。抓取、清洗及可选推理使用[按次启动的工具](src/main.rs)，临时工程仅授予这个可执行文件的 `process.execute`。清洗仅暂存已验证的 DOM，图像推理另取 WebP。Windows 运行期通过 process-wrap 配置 JobObject、KillOnDrop 和 CREATE_NO_WINDOW。Unix 使用进程组。Linux 在系统允许时回收分离的浏览器辅助进程。
- NSH 原生 `Tree`、`TextView` 和 `Image` 负责目录、Markdown 与本机 WebP。正文不自动打开链接或加载外部图片。每页最多 12000 个 Unicode 字符，超长代码块可能在分页处断开。长图按宽度缩放后纵向滚动。
- HTML 使用浏览器解码的响应正文，不含 HTTP 传输头。原始和渲染 HTML 各限 16 MiB，MHTML 限 64 MiB，清洗后正文限 4 MiB。全页截图超过 16000 像素单边或 2400 万像素时等比缩小。

[宿主扩展说明](../../research/LOCAL-SEARCH.md#应用接入与-dive-mem-预留)列出了 DIVE-MEM 可复用的溯源、特征空间、关系和业务表扩展方式，以及按需工具的文件协议。

## 平台验收

下表记录上一轮应用能力验收。该轮 Windows 归档不含新版启动器，日常使用请按上方说明选择锁定的预发布。

[构建 52947847875](https://github.com/yuyi919/custom-nsh-host/actions/runs/52947847875) 使用提交 [e8fa994](https://github.com/yuyi919/custom-nsh-host/commit/e8fa9942587f96f5b9abf21d654fd2edcab62530) 和 NSH 0.11.1。产物在 Actions 保留期内可用 `node examples/bookmarks setup --ci=52947847875` 选取。过期后请选新的兼容构建。

| 目标 | 结果 |
| --- | --- |
| [Windows x64 Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52947847875/job/163929932214) | 原生 102 项通过，另 2 项需要音频输出设备的测试跳过。QuickSearch 3 项、示例工具 8 项、Playground 13 项和 Folio 两组各 2 项窗口测试通过。含 Windows 映射关闭、扩容重开和 TTL 测试。 |
| [Linux x64 Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52947847875/job/163929932276) | 原生 112 项、示例工具 9 项、Playground 13 项和 Folio 两组各 2 项窗口测试通过。另在本地用该产物和真实 CPU 模型跑通 `test --clip` 两项。 |
| [Windows x64 GPUI](https://github.com/yuyi919/custom-nsh-host/actions/runs/52947847875/job/163929932248) | 宿主编译、打包和归档校验通过。未运行 GPUI 窗口，Folio 启动器选择 Native。 |
| macOS | 本轮未构建或运行。 |

两个 Native 任务都对本次打包的自定义宿主执行 `setup`、类型检查、应用打包、无工具权限浏览和完整归档。完整流程覆盖取消、仅 HTML、长图、Markdown、分类、双链、三种查询、重建和删除。Windows 未测试可选 CLIP。SDK 试打包和增量重放记录见[宿主验证](../../research/LOCAL-SEARCH.md#预构建验收)。

## 开发验证

在仓库根运行。抓取和窗口测试仅访问本机临时网页，窗口测试使用隔离目录。桌面测试需要可用显示环境。设置 `BOOKMARK_TEST_SHOTS` 为目录可保存窗口实拍。

```sh
cargo test --locked --manifest-path examples/bookmarks/Cargo.toml --bin folio-tool -- --include-ignored --test-threads=1
node examples/bookmarks check
node examples/bookmarks build
node examples/bookmarks test --no-tool
node examples/bookmarks test
```

`build` 只在 `examples/bookmarks/target/out/` 生成应用包，运行时仍需匹配的自定义宿主和工具授权。手动触发宿主 CI 时勾选 `bookmarks_smoke`，会在 Windows 和 Linux Native 上解包本次产物并执行上述验证。GPUI 仅核对构建，模型测试见[本地 CLIP](docs/clip.md)。架构演进和 Backlog 记录见[决策索引](DECISIONS.md)。
