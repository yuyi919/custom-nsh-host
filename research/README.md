# 自定义宿主调研

[终端、音频和文件能力跟踪](NATIVE-MODULES.md)记录了新一轮上游差异、分阶段验证和 ADR。下文的依赖统计与 0.7 兼容性结论取自当时的快照。

目标是让 Baldron OS 开发者修改 TSX 后直接运行。**本地等待超过 30 秒就不适合作为常规开发路径**。首次下载、首次构建、热启动、修改 Rust 后的重链分别计时。CI 构建时间单独记录。维护者请接着读[上游对照与升级步骤](UPSTREAM.md)。

[线程与响应性](THREADING.md)说明 NSH 引擎和各后台线程的分工，包含 Wasm、终端和音频的启动测量方法。

[本地检索](LOCAL-SEARCH.md)记录 SQLite FTS5、heed、hannoy 与 Roaring 的组合及复核方法。[桌面播放与窗口](PLAYBACK-AND-TRAY.md)记录 Spotify 官方入口、托盘和资源生命周期。

[Spotish 与通用播放器](SPOTISH.md)对照播放状态、托盘菜单和系统媒体键。后续优先让音频页和托盘共用同一播放器的状态与控制（TASK-19），Spotify 专属评估排在最后（TASK-20）。

## WebAssembly

[Wasmtime 与 Wasmi 对照](WASMTIME.md)记录了 Native 和浏览器的接口边界、MoonBit 普通模块与 GC 模块、首次编译及实例复用的成本。主分支使用 Wasmtime，早期的 [Wasmi 结果](WASM.md)用作对照。发布包的可用性见 [SDK 与宿主说明](../README.md#wasm-实验接口)。

## SDK 验证与早期记录

当前接入见 [SDK 说明](../README.md#应用使用的-sdk)。[新版 Windows 实测](https://github.com/yuyi919/custom-nsh-host/actions/runs/50220834158)使用 `v0.0.3-dev.50217152568`，通过 `baldron-nsh-native` 调用 FFF 和 QuickSearch，并验证图标。

早期版本 `v0.0.3-dev.50211740402` 配合官方 CLI 0.10.0，Linux x64 的 setup 首次 3.587 秒、复用 0.080 秒，不含安装依赖和启动。Baldron OS 已验证桌面导入和开发启动。[Windows 独立应用](https://github.com/yuyi919/custom-nsh-host/actions/runs/50211909262) 验证 FFF、QuickSearch 和图标，未覆盖完整 Windows 应用、GPUI 或本地 Rust 混用。

以下是 SDK 发布前的记录，验证范围仅限各行所列提交。

| 范围 | 已验证的边界 | 对开发者的影响 |
| --- | --- | --- |
| [NSH 0.10.0 九项构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/50023701334) | 298261b 的三平台 CLI、Native、GPUI 经重试完成 | 仅覆盖当时版本，后续新增的图标和搜索不在这轮验证内 |
| [Windows 早期预览的源码](https://github.com/yuyi919/custom-nsh-host/commit/298261be96cb334bfdc0f506c84c1efe6e5ce199) | 当时发布 Windows x64 CLI、Native 和校验文件，含 FFF。该预发布已清理 | 不能据此下载 GPUI 或测试 QuickSearch |
| [图标改动](https://github.com/yuyi919/custom-nsh-host/commit/aa8330f) | 宿主注册 Icon，压缩包携带 Lucide TS 源文件 | 应用需要接入这份 TS 导出，不能假定包名自动解析 |
| [Windows 搜索改动](https://github.com/yuyi919/custom-nsh-host/commit/6e76005) | Linux 隔离测试验证了匹配和索引复用。[Windows CI](https://github.com/yuyi919/custom-nsh-host/actions/runs/50037804811) 在任务分配前被账户额度或计费问题阻止 | 尚缺该版本的 Windows 实机和构建验证 |

## 为什么装了图标后 Windows 找不到 FFF

NSH 的编译器需要知道 TSX 可导入的原生模块，实际运行的宿主也必须注册这些模块。SDK 提供 JS 入口和类型，实际启动的宿主仍决定哪些调用可用。

在 0.11.1 中，官方 [own_sets](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-cli/src/main.rs#L76-L80) 只内置 `nsh/base`。[NSH_RUNTIME](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-cli/src/runtime.rs#L30-L39) 选择运行时目录。应用有 Rust crate 时，CLI 另行[生成工作区和描述程序](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-cli/src/rust_app/mod.rs#L13-L25)。当前使用 SDK 生成入口，版本配对见 [Playground](../playground/README.md)。

在 [0.10 的入口选择逻辑](https://github.com/longbridge/nsh/blob/138a434c038b0d7604eb8eaf82719aeb882629b2/crates/nsh-cli/src/main.rs#L1374-L1392) 中，开发时复用可描述官方 nshm 的宿主有 macOS 平台条件。[支持列表](https://github.com/longbridge/nsh/blob/138a434c038b0d7604eb8eaf82719aeb882629b2/crates/nsh-cli/src/runtime_nshm.rs) 还会检查来源、版本和应用自己的 Rust crate。Windows 项目在 nsh.json 中声明 Rust nshm 后可能进入应用专属构建，生成的宿主没有静态注册的 baldron-nsh-native。典型提示为 `its host has no baldron-nsh-native (it was built for another app)`。单改 PATH 无法给另一个二进制补上注册表。

- **只用官方模块**时，保留官方 CLI 和应用锁文件，接受实际需要的 Rust 构建。升级 NSH 时重新生成字节码。
- **手动配对定制二进制**时，用同一修订的定制 CLI 和宿主，在隔离应用验证 `Fff.search`。图标实验将 `nsh-icon@0.2.5` 注册到二进制，把 `nsh-icon-lucide@0.2.5` 的 `tsx/index.ts` 作为 `icons/lucide.ts` 随包分发。Lucide 的原生注册函数为空。[冒烟样例](../smoke/App.tsx) 使用相对导入，文件由 [build.py](../build.py) 复制。该路径无需再次把两个包声明为应用 Rust 依赖。
- **需要自写 Rust**时，短小的进程外工具可以独立编译，宿主通过子进程传参。它适合粗粒度任务，需要另行约定取消、错误、输入验证与版本兼容。若要求同进程注册，先测生成工作区和宿主的重链代价。不要把可执行文件当成通用动态插件接口。

## 计时证据

历史快照仅用于选择路线。Linux x64 的 0.10 无头测试使用 Rust 1.100.1、三个 Cargo jobs，常规探针关闭 dev 调试信息。下表不含安装依赖命令。共享缓存可能已有传递依赖。探针未覆盖完整桌面启动。

| 环境与操作 | 观察值 | 解释 |
| --- | ---: | --- |
| Linux，空 target，VeloFiles git 的首次 nsh test | 19 分 14 秒 | 同时涉及 crate 和无头运行器，原样复测 2.41 秒 |
| Linux，共享热缓存，加入 local-fingerprint，再加入 os-shell | 9.34 秒、14.64 秒 | 三模块调用复测 1.29 秒，缓存失效后不能沿用此值 |
| Linux，git、os-shell、指纹和本地 FFF | crate 阶段 8 分 33 秒，运行器阶段 12 分 20 秒 | 4 项调用通过。阶段时间单列，重型依赖仍会触发长构建 |
| Linux，官方图标 nshm 无头测试 | 运行器阶段 18 分 34 秒，断言 66 毫秒 | 有并发 Cargo 锁等待，使用优化的 dev 配置。验证 Search 图标及可访问标签，不能据此推算图标自身编译成本 |
| [Windows 2025，预构建 FFF + 独立 Rust 子进程](https://github.com/yuyi919/custom-nsh-host/actions/runs/50031862797) | Native 首次 21.014 秒，GPUI 复用后 0.609 秒 | 分别包含构建 20.161 秒和 0.054 秒。两次均验证 FFF 命中文件后交给子进程算摘要，不含宿主下载，不能比较两种渲染器的冷启动 |
| Linux，0.9 旧版小型 registry 探针 | 热构建 0.156 秒，三次改动 1.337–1.738 秒 | 仅链接小型探针，不能外推到 0.10 GUI |

记录新结果时保留提交、平台、目标、工具链、profile、缓存目录是否为空、是否含下载与并发等待。分别从任务开始计到首个成功断言，记录无改动、改 TSX、改已有 Rust 函数、添加 crate 四种场景。FFF 首次扫描本身也有 30 秒超时，和本地开发等待目标分开统计。

## 历史依赖规模和选型

[当前接口](../playground/NATIVE.md)用 `FileTools` 实现 Git、系统位置、空间分析、导出与预览。以下为 VeloFiles 旧快照的依赖统计，Git 功能后续已迁至插件。下表按 Windows x64 的 Cargo 普通和构建依赖统计，包含根包，按包名和版本去重。各模块独立解析，数字不能相加，也不等于增量编译秒数。复查命令和提交见[上游说明](UPSTREAM.md)。

| VeloFiles 模块 | 包数 | 适合绑定的能力 | 接入条件 |
| --- | ---: | --- | --- |
| git | 149 | Git 检测、状态、仓库发现 | 已验证 Linux 的 Git.isAvailable，仍依赖系统 Git |
| os-shell | 160 | 自然排序、文件图标、缩略图、系统位置 | 已验证排序。打开文件和回收站操作单独授权 |
| disk-tree | 163 | 目录大小、文件类型和空间分布 | 只在请求时扫描，验证取消和大目录内存 |
| quick-search | 158 | 应用查找、拼音匹配 | 数字对应上游完整模块。宿主只取只读子集，详见下节 |
| explorer-fs | 226 | 文件管理、归档、校验 | 先拆读写接口，永久删除不可隐式开放 |
| file-preview | 319 | 文本、图片、归档、模型预览 | 解码和 GPU 依赖较多，按格式拆分，限制大文件和解压资源 |

### 搜索如何互补

[FFF](../native/src/lib.rs) 负责一个活动工作区的文件列表和监听。现有接口只返回文件相对路径，未暴露全文 grep。上游 quick-search 的注册本身可延迟，但 start_index 会探测服务，已有管理员权限时还可能直接进入 MFT 和 USN 路径。默认回退还会扫描当前目录和多个用户文件夹。

[Windows 适配层](../native/src/quick.rs) 仅在显式调用 QuickSearch.files 时对 FFF 已有文件名补充拼音匹配，两路按排名交替、按路径去重，上限 50 项。应用枚举独立延迟到首次非空 QuickSearch.apps 调用。没有引入上游的服务、提权、全盘扫描和启动程序接口。详见[调用说明](../README.md#windows-按需搜索)。

下一步用含中文文件名的万级和十万级工作区，分别测普通搜索、首字母、全拼和连续输入。记录首个结果延迟、P95、峰值内存和漏匹配。若每次遍历开销过高，优先研究按工作区缓存中文文件名的拼音，并随 FFF 文件变动失效。保留原 API 作为基线。

### 两个同名的 nsh-ghostty

本轮对照见[上游快照](NATIVE-MODULES.md)。两个项目在快照时均已适配 NSH 0.10。本仓在 [NSH 0.11.1](../backlog/decisions/decision-5%20-%20在-NSH-0.11.1-上复用-Ghostty-的已发布源码.md) 上沿用 richerfu 的 `nsh-ghostty 0.10.0`，本地适配两项依赖，关闭默认特性，单独接入 `LocalPty`。下表保留早期 NSH 0.7 快照的包数。

| 实现 | 包数 | 适用方向 |
| --- | ---: | --- |
| minifish-org | 212 | 面向 Herdrlet 的 Rust 绑定，固定 nsh-core 和 nsh-base 0.7.0，适合研究字节流、终端状态和剪贴板策略 |
| richerfu | 默认 277，关闭默认特性 211 | TSX 与原生组件，默认 gpu 引入 wgpu、字体和窗口依赖。pty 需单独开启。优先试无默认特性的移植，再决定 GPU 与 PTY |

当时只比较了依赖树。窗口行为和 PTY 收尾由 [Playground 测试](../playground/Playground.test.tsx)与[终端原生测试](../native/src/terminal.rs)覆盖。

### 音频与存储

[Haiku 的播放实现](https://github.com/zsakvo/haiku/tree/2614c26c205f6ec45007bfa0fd05b1d7ee903c72/native/crates/haiku-audio/src) 用 Symphonia 解码，rodio 0.20.1 关闭默认解码器，通过 CPAL 输出。参考其职责划分，独立实现播放、暂停、跳转、停止和设备错误处理。Haiku 仓库含 GPLv3 许可，采用代码前先审查许可。

早期 Linux 独立探针固定 Symphonia 0.5.5，关闭默认特性，只开 aac、isomp4、mp3、flac、ogg、vorbis。调用 get_probe 的构建耗时为 dev 6.17 秒、release 12.54 秒。未测设备输出、播放、宿主重链或 Windows 构建。Ogg 是容器，该组合不提供 Opus 解码。后续的 [AudioDeck](../native/src/audio/mod.rs) 直接使用 CPAL 0.18.2，并为 Symphonia 增加 WAV 和 PCM。解码探针不含这些集成工作。

SQLite 的后续接入见[本地检索](LOCAL-SEARCH.md)。独立 notify 监听仍是候选项，先核对 FFF 监听覆盖范围。本文列出的候选模块均不代表已发布能力。
