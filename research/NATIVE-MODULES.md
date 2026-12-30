# 终端、音频与文件能力的上游核对

## NSH 0.11.1 升级

2026-12-30 UTC，TASK-11。宿主 [97aefc5](https://github.com/yuyi919/custom-nsh-host/commit/97aefc5bcf67316ba723741c8b6db611a6594146) 将 NSH [从 0.10.0 升级到 0.11.1](https://github.com/longbridge/nsh/compare/138a434c038b0d7604eb8eaf82719aeb882629b2...9b9260cd8ce04e797729e424c6188f79715bce85)，固定[正式标签](https://github.com/longbridge/nsh/releases/tag/v0.11.1)的 `9b9260c`。同版本号的默认分支和 nightly 可能包含额外改动。CLI 摘要、提交与 Ghostty 来源见 [ci/upstream.py](../ci/upstream.py)。

- **Ghostty**。已发布的 `nsh-ghostty 0.10.0` 有两个常规依赖要求 `^0.10.0`。[ADR 5](../backlog/decisions/decision-5%20-%20在-NSH-0.11.1-上复用-Ghostty-的已发布源码.md) 记录了过渡方式。`prepare.py` 在 `.nsh-deps/` 下解包验证过的 crate，把 `nsh-base`、`nsh-core` 的版本约束固定到 `=0.11.1`。20 个 Rust 文件与发行包逐字节相同。两个桌面工作区和独立原生库对 Linux x64、Windows x64 MSVC 和 macOS ARM64 的依赖解析均指向相同的本地 NSH 源码。保留 Canvas 和按需 PTY。
- **注册**。0.11.1 的 [macOS 入口](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-macos-host/src/main.rs) 只注册 `nsh/base`，已无原来的可选图标分支。现在五个入口统一追加 `baldron-nsh-native` 和 `nsh-icon`，`nsh-icon-lucide` 继续使用同版 TS 导出。重复运行准备脚本后，工作树补丁相同。
- **CLI**。Playground 按产物注册表匹配正式版 CLI。若 0.11.1 CLI 搭配 0.10.0 宿主，启动前提示所需版本，跳过本次绑定生成。首次安装锁定的 SDK 时，`npm ci` 会先重建 `node_modules`。`setup` 不运行 CLI，适合先查看产物的 `nsh` 字段。跨平台预发布可能沿用历史平台包，需逐平台核实。
- **直接导入**。在干净的 Linux 应用中，只设置 `NSH_RUNTIME` 并导入 `baldron-nsh-native`、`nsh-icon` 和 `nsh-icon-lucide`。官方 0.11.1 的 `nsh check` 报三项模块缺失，`nsh build --release` 报 `[UNRESOLVED_IMPORT] Could not resolve 'nsh-icon'`。用 SDK 的 [installBindings](../sdk/lib/bindings.mjs) 生成三个入口，保持 TSX 和宿主不变，检查、打包、运行带图标的窗口和 `Fff.search` 均成功，应用未生成 `.nsh/rust`。因此保留 `setup`。
- **Playground**。新版 `View.tooltip` 需要元素。四处原有的纯文本提示改为共用 `nsh/base` 的 `Tooltip`。用悬停显示图标名、移开隐藏的方式，在 0.11.1 和已发布的 0.10.0 Linux Native 验证。调试版 NSH 会报告 Ghostty 组件在配置同步和光标重置的 effect 中写入信号。实际终端、输入和会话回收检查通过，保留上游源码以便继续对照。
- **独立验证**。使用官方 0.11.1 CLI 和同版 Web 组件，打包 WasmProbe 后在 Chromium 实际得到 `Wasm result 41 42 42`。Linux 原生库在独立 48 kHz 虚拟声卡上通过 67 项测试。5 次回绕后交叉淡化，回录 115,200 帧，0 个静音帧。

### 预构建与开发验证

[首轮 97aefc5](https://github.com/yuyi919/custom-nsh-host/actions/runs/52668564049) 通过 Windows Native、Linux Native 和 Windows GPUI。Linux 与 Windows Native 作业分别用时 15 分 1 秒和 28 分 34 秒，sccache 命中率为 89.76% 和 89.39%。Windows GPUI 用时 27 分 55 秒。首次升级已恢复 Rust 缓存。两端 Native 窗口均暴露了上文的提示兼容问题。[修正提示后的 13b5c57](https://github.com/yuyi919/custom-nsh-host/actions/runs/52670371920) 通过两端各 9 项窗口测试，日志中对应的协议警告已消失。

前两次试跑的 `tar.gz` 附带旧版首页。复用本次升级的构建请选 [25cba66 的开发包](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119)，产物保留期内可执行 `node playground --ci=52672550119 --stream-demo`。GitHub 标记的到期时间为 2027-03-30 03:38 UTC。本次没有发布 SDK 或标签。

[开发构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119) 使用 Cargo 的 release 配置，关闭 LTO，16 个代码生成单元，Cargo 并行度为 2。下表的时长是 GitHub Actions 单个作业从开始到完成的总时间，含缓存还原、打包和验证。sccache 命中次数只统计送到编译器缓存的请求。两端 Native 产物上传后都通过 `gh` 重新下载并生成了绑定。

| 平台 | 作业时间与缓存 | 结果 |
| --- | --- | --- |
| [Linux x64 Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119/job/163007131343) | 8 分 31 秒，恢复 Rust 缓存，sccache 33/34 | 67 项原生测试和 9 项窗口测试通过。MP3、FLAC、ADTS AAC、Ogg 均在响应结束前输出。循环和切换回录 115,200 帧，静音帧为 0 |
| [Windows x64 Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119/job/163007131347) | 9 分 58 秒，恢复 Rust 缓存，sccache 35/36 | 58 项宿主测试、3 项 QuickSearch 测试、9 项窗口测试通过，包括 ConPTY。无默认输出设备，跳过 2 项设备测试，窗口验证无设备提示 |
| [Windows x64 GPUI](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119/job/163007131277) | 13 分 2 秒，恢复 Rust 缓存，未开启 sccache | 构建与打包通过。核验了 x64 可执行文件、图标、57 份许可和说明文件，未运行 GPUI 窗口 |

独立复审通过。另在 Linux 的 25cba66 产物上用 `node playground test --ci=52672550119 --moonbit` 重跑 9 项窗口用例，包含普通 Wasm 与 WasmGC 的 MoonBit 表达式解析。macOS ARM64 仅核对了依赖解析。

### 本地复核

- 用 Linux 官方 0.11.1 CLI 对两个平台的全部命名导出逐一做类型检查和打包。Windows 比 Linux 多 `QuickSearch`。同一应用切回 Linux 绑定后，再导入它会报 TS2305，移除这项导入后窗口运行时能取得全部 9 个公共导出。两端均使用对应平台的官方 CLI 与实际 Native 窗口验证模块调用。
- Debian 13 x64、Node.js 22.24.0。此环境中 `gh` 访问产物的临时下载地址返回 Forbidden。改用 GitHub 连接器取回 ZIP，按 Actions 的 SHA-256 校验后交给 [Playground 的解包和缓存逻辑](../playground/ci.mjs)。在独立仓库副本中运行 `node playground --ci=RUN_ID --stream-demo`，从开始到开发窗口连接为 2.42 秒（97aefc5）和 4.49 秒（25cba66）。实际填入测试流、播放、暂停并继续。改一处 TSX 后，CLI 报告重建用时分别为 187 和 154 毫秒。手动重载与 `NSH_AUTO_RELOAD=1` 自动应用都已验证。此计时不含首次下载。
- 用 25cba66 的两份 Native 归档打出临时平台包和 SDK，核对平台摘要、许可证、图标、声明及执行权限。另在独立应用中用本机 HTTPS 安装 Linux 包。`nsh-host setup` 首次准备 2.44 秒，缓存复用 0.17 秒，第二次没有网络请求。独立应用运行了[四段文档示例](../playground/NATIVE.md)，验证图标、VT、Wasm 和音频切换。在含 50,150 个文件的目录中验证了列表 20,000 项、分析 50,000 项的上限。未授权的 PTY、Git、文件读写和网络访问均被拒绝。
- 在同一份 Linux 测试应用中保留 `.nsh` 和平台缓存，交替使用已发布的 `0.0.3-dev.50217152568` 和 13b5c57 的临时 SDK，对应的 NSH 版本为 `0.10.0 → 0.11.1 → 0.10.0 → 0.11.1`。每次更换 npm 依赖后都执行 `nsh-host setup`，配对官方 CLI 再检查、构建、启动。源码未改，窗口内的搜索和图标均可用，`baldron-nsh-native` 的值导出数为 1、9、1、9。同一版两次生成的字节码摘要相同。
- 沿用下文的 [MP3 实时供流方法](#定速流的额外回归)，按 100 和 250 毫秒分组。首轮使用 0.11.1 时，两组各测到一次间隙，分别为 96.69 和 49.29 毫秒。第 12 秒停发 2 秒的试验测到一次 2.04 秒间隙，之后继续播放。另将 0.10.0 与 0.11.1 交替测两轮，每版每种分组各播两次，每次 20 秒。旧版 4 次中有 2 次出现间隙（50.02 和 47.27 毫秒），新版 4 次中有 1 次（46.90 毫秒），正常供流时均未记录到二次缓冲。这些结果只能说明两版在本测试环境中都可能出现短暂停顿。不能据此认定为 0.11.1 回归或保证流媒体无缝播放。

## NSH 0.10.0 的调研与历史结果

2026-12-29 UTC，TASK-5。宿主基线为 [主分支 ab80ef1](https://github.com/yuyi919/custom-nsh-host/commit/ab80ef1514bedbe9f6294c4f5487ffdee0dbd628) 和 [Playground b49c80c](https://github.com/yuyi919/custom-nsh-host/commit/b49c80cbed788f15d983bbd1fd3564d3659f50a0)。下表是实现前的源码快照。实际接口、资源上限与运行示例见 [Native 使用说明](../playground/NATIVE.md)。判断某个版本能否使用还要核对该平台的 `native-modules.json`、测试和发布包。

### 从历史基线到当时的快照

| 仓库与默认分支提交 | 许可 | 本轮差异与影响 |
| --- | --- | --- |
| [longbridge/nsh](https://github.com/longbridge/nsh/tree/dcd8b2fd20ebf69ea1454f7a4f3f460971a03b3f) | Apache-2.0 | `Cargo.toml` 已为 0.11.1。终端模拟器、鼠标与权限都有变化。当时保留已验证的 [0.10.0](https://github.com/longbridge/nsh/tree/138a434c038b0d7604eb8eaf82719aeb882629b2)，避免同时改变 CLI、字节码和运行时。 |
| [minifish-org/nsh-ghostty](https://github.com/minifish-org/nsh-ghostty/tree/abefe553f2a4cd749d1f6fd1b678fcbf7803f6c7) | Apache-2.0 | 从 `43afd62` 升至 NSH 0.10，继续固定 ghostty-vt 0.9。新增 Kitty 图像和 TUI 更新，适合对照跨帧绘制和输入策略。Cargo 未开放发布。 |
| [richerfu/nsh-ghostty](https://github.com/richerfu/nsh-ghostty/tree/1492f0ec0e0b9571fed60edb29b1f0e62c175d9f) | Apache-2.0，含 NOTICE | 从 `f5df58f` 升至 0.10.0。crates.io 的 0.10.0 包内 `.cargo_vcs_info.json` 与该提交相同。组件、无界面会话、按需 PTY 可独立考察。 |
| [zsakvo/haiku](https://github.com/zsakvo/haiku/tree/2614c26c205f6ec45007bfa0fd05b1d7ee903c72/native/crates/haiku-audio) | 项目 GPLv3，音频 crate 为 GPL-3.0-or-later | 仍为 `2614c26`。仅阅读解码、输出与错误处理的分层。宿主独立实现，不移植 Haiku 代码。 |
| [shixiaozhong/VeloFiles](https://github.com/shixiaozhong/VeloFiles/tree/44257cca63285314d57c0a47248a683c4661a73d) | MIT | 从 `ee527aa` 到本次提交，Git 移至 [plugins/git-integration](https://github.com/shixiaozhong/VeloFiles/tree/44257cca63285314d57c0a47248a683c4661a73d/plugins/git-integration)，独立进程使用插件协议。原生扩展已依赖 NSH 0.11.1，不能套用上一轮包数。 |

2026-12-29 20:19 UTC 再次核对默认分支，除 NSH 外均与上表一致。[NSH 从 dcd8b2f 到 ea89135 的 11 个提交](https://github.com/longbridge/nsh/compare/dcd8b2fd20ebf69ea1454f7a4f3f460971a03b3f...ea89135160967de8a6b394db82192dbde61dc924)主要涉及 Windows 文本、窗口与辅助功能、Apple 绘制、编辑器和测试工具。[版本](https://github.com/longbridge/nsh/blob/ea89135160967de8a6b394db82192dbde61dc924/Cargo.toml)仍为 0.11.1。没有终端、音频和网络授权模块的直接变更。下一轮可以从 `ea89135` 继续比较。

### 实现决策和验证方向

- **TASK-6 · 终端**。NSH 0.10 的 `nsh-base` 有基于 vte 的终端组件，`process` 提供管道。要获得 Ghostty 的终端状态和真实伪终端尺寸事件，选择 richerfu 的 Canvas 组件与会话，另由宿主管理 PTY。上游 PTY 接受任意程序，输出通过无界通道转发。宿主需要显式授权、输入输出背压及关闭回收。上游组件默认允许发送写剪贴板事件，Playground 显式关闭 clipboardWrite 和 clipboardRead，不自动响应 OSC 52。见 [ADR 1](../backlog/decisions/decision-1%20-%20保留-NSH-0.10-并按组件集成-Ghostty.md)。
- **TASK-7 · 文件和网络播放**。内置 `Sound` 限制为短音效，`AudioPlayer` 支持普通流式播放。为统一连续混音，使用 Symphonia 0.5.5 的 WAV/PCM、MP3、FLAC、Ogg/Vorbis、AAC 和 ISO MP4 功能，配合 CPAL 0.18.2。Ogg 容器不意味着支持 Opus。网络测试要在响应结束前证明开始解码，覆盖不定长输入、停止、HTTP 错误和缓冲限制。无可定位来源时禁用跳转。播放必须分别检查音频和来源权限。
- **TASK-8 · 连续性**。先用离线数据检查区间回绕、淡化首尾和跨块连续性，再验证实际设备回调。解码器延迟、补齐帧和素材本身的接缝可能造成可听差异，不能仅以“播放状态正常”判断无缝。见 [ADR 2](../backlog/decisions/decision-2%20-%20音频由同一个输出时钟驱动本地和网络播放.md)。
- **TASK-9 · 文件工具**。以 Git 插件的仓库发现与状态、`ext/os-shell` 的位置与排序、`ext/disk-tree` 的统计、`ext/explorer-fs` 的文件和归档流程、`ext/file-preview` 和官方预览插件的格式分派作参考。保留独立、按需、有限额的绑定，写入只创建新文件。见 [ADR 3](../backlog/decisions/decision-3%20-%20按最小文件能力独立实现-VeloFiles-参考功能.md)。

本仓 [QuickSearch](../quick-search/README.md) 的基线继续使用原提交。上游 `apps.rs` 现以虚拟工具和启动辅助为主，`matcher.rs` 有匹配条件重写，`pinyin_util.rs` 与基线相同。整目录覆盖会丢失现有快捷方式枚举行为，还会引入不需要的服务和全盘索引。

### 0.10.0 实现和验收

| 范围 | 对照实现 | 可复现的验证 |
| --- | --- | --- |
| TASK-6 | [终端](../native/src/terminal.rs) 和 [交互页](../playground/src/Terminal.tsx) | 分块中文与转义序列、Windows ConPTY 初始化、实际 Shell 回显和退出、背压与会话释放 |
| TASK-7 | [数据源](../native/src/audio/source.rs) 与 [解码](../native/src/audio/decode.rs) | 本机 HTTP 分块、未结束响应、受信与不受信的本地 HTTPS、异常中断、停止换源、6 种文件格式和设备不可用 |
| TASK-8 | [逐帧混音](../native/src/audio/mixer.rs)、[输出队列](../native/src/audio/device.rs) 与 [ADR 4](../backlog/decisions/decision-4%20-%20按解码采样帧执行循环和双轨等功率切换.md) | 离线逐帧回绕与短曲交接。Linux 用独立虚拟声卡回录检查相位、幅度与总帧数。原生测试覆盖预载失败，操作页验证暂停期间切换和调参 |
| TASK-9 | [FileTools](../native/src/files) 和 [文件工具页](../playground/src/Workbench.tsx) | 已授权路径、自然排序、仓库发现、扫描上限、缩略图加载、创建冲突、SHA-256 比对和 ZIP 的头部、内容与 CRC |

[Windows 和 Linux 首次打包文件工具的运行](https://github.com/yuyi919/custom-nsh-host/actions/runs/52591600581)在两个 Native 上各通过 8 项窗口用例。该版本的 `AudioDeck` 只提供基础播放。[加入连续播放与混音的运行](https://github.com/yuyi919/custom-nsh-host/actions/runs/52597217412)中，Linux Native 通过了 64 项原生测试与 9 项窗口用例。同次运行的 [Windows GPUI](https://github.com/yuyi919/custom-nsh-host/actions/runs/52597217412/job/162753691372) 构建和上传通过，未进行 GPUI 窗口测试。各自的覆盖范围以日志和实际导出为准。

### 应用侧安装、启动与权限

[9cc18eb 的验证构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52599631954)在打包后的窗口测试之外，增加了从 GitHub Actions 下载本次产物的检查。运行 `node playground setup --ci=52599631954` 将校验来源、提交与下载摘要，解压并生成导入入口。测试时需要产物仍在保留期内。过期后在相同提交或包含这些接口的分支重新构建，换用新的运行编号。

| 平台 | 原生检查 | 打包后的 Playground 和分发 |
| --- | --- | --- |
| [Linux Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52599631954/job/162762003529) | 64 项通过，包括 4 种压缩格式流在响应结束前的解码和 48 kHz 回录 | 9 项窗口检查全部通过。虚拟音频监视器记录到 863,006 个非静音采样值。上传后用 GitHub CLI 下载并生成绑定成功 |
| [Windows Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52599631954/job/162762003493) | 宿主 55 项、QuickSearch 3 项通过。托管机没有默认声卡，跳过 2 项设备测试 | 9 项窗口检查全部通过，包含 ConPTY、混音参数和无设备提示。上传后用 GitHub CLI 下载并生成绑定成功。尚未在 Windows 物理声卡试听 |

将两个平台的实际压缩包同时交给打包脚本，核对 SDK 中两个平台包的摘要、宿主二进制、图标源码和许可文件。比较注册表和 TypeScript 声明，Windows 仅多出 `QuickSearch` 及相关类型。安装旧版 SDK `0.0.3-dev.50217152568` 时，7 项窗口用例通过，文件导出和混音控制因缺少原生类显式跳过。

另在 Debian 13 x64、4 个可用逻辑处理器、Node.js 24.22.3 和 NSH CLI 0.10.0 上测试了 Linux Native。测试环境的 GitHub CLI 无法直连临时下载地址，通过 GitHub 连接器取得压缩包后，使用 Playground 的校验与解包逻辑填充缓存。

- **启动**。从已缓存的宿主运行 `node playground --ci=52599631954` 到 Xvfb 中首次检测到彩色窗口内容，三次分别为 3.17、2.97、3.48 秒。包括向 GitHub 查询元数据、TSX 构建、进程启动和截图检测，未运行 Cargo。再加 `--moonbit` 运行 check、build 和 test，9 个窗口用例全部通过。
- **独立消费应用**。使用 [pack_native.py](../ci/pack_native.py) 将 Linux 产物打成本地测试包，SDK 的 `nshPlatforms` 指向回环 HTTPS 服务器。新建应用离线安装 SDK，用真实 `nsh-host setup` 请求平台包。首次安装这份 37,288,001 字节的平台包用时 1.93 秒，关掉服务器后再次 setup 用时 0.12 秒。该计时不含公网下载。没有发布这些临时包。
- **权限**。同一应用只允许音频与两个测试目录的读取。使用[接口说明](../playground/NATIVE.md)中的四段代码，验证 UTF-8 分段的终端内容、本地预载和换曲、混音与目录检查。另验证了图标与 Wasm 调用。创建 PTY、查询 Git、越界读取、创建导出目录和 HTTP 请求均被拒绝。
- **目录规模**。在上述应用读取包含 20,100 个文件的目录，每页 60 项，枚举至 20,000 项并返回 `truncated`。对两个子目录共 50,150 个空文件按 50,000 项上限分析，三次均统计到 49,998 个文件与两个目录，耗时 163、132、144 毫秒。这是本机刚创建的目录，系统缓存会影响结果。

### 回录如何排除误判

[虚拟设备](../ci/virtual_audio.py)使用独立的 48 kHz 双声道 PulseAudio 空输出，关闭回卷，防止录音端重写起始帧。测试等待监视端真正写入数据，结束时等到尾部静音。双声道测试信号相差四分之一周期，两路不会同时过零。用 [monitor_loop_and_crossfade](../native/src/audio/tests.rs) 对每一帧检查左右相位与幅度。两份素材各 48,000 帧，前 4,800 帧回绕 5 次，结尾重叠 4,800 帧，应收到 115,200 帧。实际回绕次数取自时钟，调度较晚时按次数换算总量。

Linux 测试环境曾出现接近 100 毫秒的调度停顿。默认 ALSA 经 PulseAudio 的回调约 10.7 毫秒，出现过队列耗空和设备欠载。系统 `pacat` 在 50 毫秒延迟下也曾回录到多余静音。现在 Linux 优先请求 80 毫秒周期，驱动协商后的实际块大小用于预填。队列耗空后重新预填。上述 Linux 打包运行收到 115,200 帧，静音帧为 0。另一次对整个 Playground 的信号检测只确认有声音输出。波形边界、设备传输延迟和物理听感仍应在目标机器复核。

### 定速流的额外回归

[9cc18eb](https://github.com/yuyi919/custom-nsh-host/commit/9cc18ebd2a8c444864eda9fb6d5650b31454162e) 通过了响应结束前播放的检查。在发送速度降到实际播放速度后，短暂的缓冲提示和回录间隙暴露了另一个问题。设备队列可能在第一次填充时就用掉原先 200 毫秒预填的大部分。TASK-10 将门槛改为输出目标再加半秒解码余量。输出队列还有可播放帧时可直接补入迟到的数据。详见 [ADR 2](../backlog/decisions/decision-2%20-%20音频由同一个输出时钟驱动本地和网络播放.md)。

- [确定性测试](../native/src/audio/device.rs)使用 8 kHz 采样时钟，交叉验证三种设备块大小和两种到包间隔。另测解码先空但设备还有 150 毫秒音频、实际耗空后恢复和不足门槛的 17 帧尾部。复现命令为 `cargo test --manifest-path native/Cargo.toml --locked --lib audio::device::live::`。
- **真实回录**。用 FFmpeg 生成 44.1 kHz、128 kbps 的立体声 MP3，内容为 355 Hz 测试信号，关闭 Xing 头。在回环 HTTP 服务以每 100 毫秒 1,600 字节或每 250 毫秒 4,000 字节传输。独立 NSH 应用调用 `AudioDeck.playUrl`，播放到 20 秒时结束请求。以 48 kHz 监视设备左声道，取绝对值大于 0.0004 的样本，统计首尾之间间隔超过 2.5 毫秒的次数。此方法只适合这样的连续测试信号。
- **结果**。修正前两个分组各出现 5 次间隙。改用 [b6bfafb 的 Linux Native](https://github.com/yuyi919/custom-nsh-host/actions/runs/52604037333/job/162777188776) 后两组均为 0。另在第 12 秒停发 2 秒，只出现一次约 1.98 秒的间隙，数据恢复后继续播放。中间调试版本与编译任务并发时曾测到约 48 毫秒的间隙，系统调度和设备本身仍能造成欠载。
- **本机快速试听**。用[测试流入口](../playground/README.md)运行 `node playground --ci=RUN_ID --stream-demo`。它使用每 250 毫秒发送一段的 WAV，不需要 FFmpeg。窗口用例检查填入地址、启动、切回本地素材和离开页面，逐帧检查由原生用例负责。

连续播放的另一轮测试中，独立应用在第 5 秒暂停 6.6 秒。播放位置保持不变，解码队列达到 3 秒后停止增长。调整效果并恢复播放，到第 45 秒调用 `stop`，服务端在响应结束前观察到客户端断开。

### 0.10.0 测试流入口与产物

[afadb52 的两项 Native 构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52605421620)均通过了打包后的 9 项窗口用例和上传后的 GitHub CLI 下载、导入生成检查。使用 0.10.0 CLI 时可在产物保留期内运行 `node playground --ci=52605421620 --stream-demo`。

- [Linux](https://github.com/yuyi919/custom-nsh-host/actions/runs/52605421620/job/162781926487) 的 67 项原生测试全部通过。循环和交叉淡化回录为 115,200 帧，5 次回绕，0 个静音帧。宿主二进制和模块注册表与上述 `b6bfafb` 逐字节相同。另从全新克隆使用 Node.js 22 和已校验的缓存，实际打开在线页、填入测试流、播放、暂停和继续。
- [Windows](https://github.com/yuyi919/custom-nsh-host/actions/runs/52605421620/job/162781926370) 的 58 项宿主测试和 3 项 QuickSearch 测试通过。窗口验证了 ConPTY 和无设备提示。托管机没有默认音频设备，跳过 2 项设备测试，未验证实体声卡。[同一版原生代码的 Windows GPUI](https://github.com/yuyi919/custom-nsh-host/actions/runs/52604037333/job/162777188849) 只验证构建与归档。
- 两份 Native 产物重新打包为临时 SDK，核对了两端摘要、许可证、图标、9 个公共导出和示例所需的方法。Windows 另有 `QuickSearch`。独立 Linux 应用用新包通过了上述导入、文档示例、权限与目录规模检查。未发布临时包。

## 下一次如何复查

在独立参考副本中运行下列命令，取回默认分支，不改动现有工作树。把 BASE 换成上表对应的完整提交，按需调整路径。

```sh
git ls-remote --symref origin HEAD
git fetch --no-tags origin HEAD
git log -1 --format='%H %cI %s' FETCH_HEAD
git diff --stat "$BASE" FETCH_HEAD -- Cargo.toml Cargo.lock LICENSE LICENSE-APACHE NOTICE native src crates ext plugins
git diff "$BASE" FETCH_HEAD -- ext/quick-search/src/apps.rs ext/quick-search/src/matcher.rs ext/quick-search/src/pinyin_util.rs
```

同时检查 `Cargo.lock` 的包来源、发布 crate 的校验值和 VCS 提交。核对 `nsh-core` 和 `nsh-base` 是否解析到 [NSH_REV](../ci/upstream.py) 固定的同一份源码，确认没有为组件单独引入 GPU 栈。libghostty-vt 1.0.1 的源码及 Zig 依赖包均由 ghostty-vt-sys 的 `GHOSTTY.lock` 校验，Linux 和 Windows MSVC 上凡链接本库的构建都需要 Zig 0.17.0，包括 CLI、Native、GPUI 和独立测试。应用开发者只需预构建。升级时另行核对许可证、终端注册、流式读写与各平台打包。

## 构建和分发检查

- `nsh-ghostty` 0.10.0 的 crate 校验值为 `12febb1fc05f4a7d6f3a13e445cdb5475a9b061a741110d0a101bd8765fc8aac`。其 NOTICE 和 Apache-2.0 许可随包保留。以锁中 `ghostty-vt` 和 `ghostty-vt-sys` 的包元数据为准，这两份 0.9.0 绑定标为 Apache-2.0，底层 libghostty-vt 和 portable-pty 为 MIT。
- CPAL 为 Apache-2.0。Symphonia 0.5.5 系列为 MPL-2.0。发布时附许可和锁中实际使用的未修改源码下载地址。若改动 MPL 文件，需提供与发行版相符的源文件。
- 初次探针在 Linux x64 使用 Rust 1.100.1、Zig 0.17.0 和 0.10.0 的共享核心，打开上游 `pty` 做兼容对照。最终配置关闭上游的 `pty`，直接依赖 portable-pty。对照探针不构成宿主验收。

集成后，在仓库根目录核对实际链接配置。运行前安装本地构建所需的原生库，版本可对照 [CI](../.github/workflows/hosts.yml)。

```sh
python3 prepare.py
cargo tree --manifest-path native/Cargo.toml --locked -e normal -p nsh-ghostty --depth 1
cargo tree --manifest-path native/Cargo.toml --locked -e features -i portable-pty
cargo test --manifest-path native/Cargo.toml --locked
```

第一份依赖树应列出来自宿主源码的 nsh-core 与 nsh-base，同一层不应出现 wgpu 或 portable-pty。第二份应从宿主指向 portable-pty。最后还要用同一份构建的原生窗口测试真实导入、设备与权限，不能仅凭独立 crate 编译通过推断宿主运行结果。

升级到 0.11.1 后，独立依赖解析在 Linux x64、Windows x64 MSVC 和 macOS ARM64 均得到相同的直接依赖。关闭默认特性的 nsh-ghostty 0.10.0 使用 ghostty-vt 0.9.0+ghostty-vt.1.0.1、本仓同源的 nsh-core 与 nsh-base 0.11.1、serde_json 与 unicode-width。portable-pty 0.9.0 由宿主直接选择。这里是三种目标的 Cargo 解析结果，窗口验收按各功能任务另记。

独立审查要求保留以下检查。终端对照 NSH 子进程的环境变量白名单。网络启用单次读取超时，重定向必须逐跳验证或拒绝。Symphonia 启用 `enable_gapless` 时不再手动重复裁剪已经处理的 MP3 和 Vorbis 样本。在线流不注册 ISO MP4 读取器，避免长时间保留分片索引。M4A 仅验证本地读取。
