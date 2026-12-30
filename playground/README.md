# NSH Playground

在本仓库直接试用 Native 模块。修改 TSX 可以热更新，切换宿主后重启即可。无需克隆 Baldron OS，也不需要在本机运行 Cargo。

## 启动

在 Windows x64 或 Linux x64 桌面上安装 Node.js 22、npm 和对应版本的官方 NSH CLI。以下命令在仓库根目录运行。

| 选用的宿主 | CLI 版本 |
| --- | --- |
| 本分支的 0.11.1 构建 | [NSH 0.11.1](https://github.com/longbridge/nsh/releases/tag/v0.11.1) |
| 锁定的预发布和旧版 0.10.0 构建 | [NSH 0.10.0](https://github.com/longbridge/nsh/releases/tag/v0.10.0) |

先用 `node playground setup --ci=RUN_ID` 查看产物的 NSH 版本。此命令可单独下载、校验并生成绑定，无需安装 CLI。运行前用 `nsh --version` 核对正式版。

如果通过[官方脚本](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/website/docs/installation.md)安装，`nsh upgrade stable` 会升级到**最新稳定版**。需要固定版本时，安装脚本支持用 `NSH_VERSION` 指定标签（如 `v0.11.1`）。已有两个版本时可用 `NSH_BIN` 指向要运行的 CLI 可执行文件。如果 `NSH_HOST_DIR` 自带 `bin/nsh` 或 `bin/nsh.exe`，优先使用该文件。版本不符会在启动前退出。

Linux CI 使用 Ubuntu 24.04 x64。0.11.1 的 Native 二进制引用的最高非弱 glibc 符号版本为 `GLIBC_2.35`。运行还需 GTK 4.14 及以上版本和 ALSA 运行库。Ubuntu 24.04 对应 `libgtk-4-1` 和 `libasound2t64`。启动需要这些共享库，播放才需要实际输出设备。处理中文请安装相应字体。Git 状态依赖系统 Git。

**使用本仓库的 CI 构建**，先确认 [GitHub CLI](https://cli.github.com/) 已登录且有 Actions 读取权限。

```sh
node playground --ci=RUN_ID
```

把 `RUN_ID` 换成[一次构建](https://github.com/yuyi919/custom-nsh-host/actions/workflows/hosts.yml)的数字编号。试用分支上的检索、终端、音频和文件工具，选同一分支已上传 Native 的运行。只需跟随主分支时用 `node playground --ci`，它选择 main 上当前平台最近可用的 Native，版本可能与开发分支不同。启动后在「宿主信息」核对来源和导出。

**只用已发布的预构建**，无需登录 GitHub。

```sh
node playground
```

默认版本由 [package-lock.json](package-lock.json) 固定，需配对 0.10.0 CLI。首次启动自动安装 SDK、按平台下载 Native 并校验。当前的 `0.0.3-dev.50217152568` 可用图标和搜索，缺少 Wasm、Ghostty、AudioDeck 和 FileTools。对应页面会提示切换宿主。

![在 Linux Native 运行的图标工坊，可搜索 Lucide 图标、修改尺寸、线宽和颜色并复制 TSX](preview.png)

## 可以试什么

| 标签 | 操作 | 观察结果 |
| --- | --- | --- |
| 图标工坊 | 搜索 `star`，选中图标，调节尺寸、线宽、颜色并复制 TSX | 预览和代码同步更新，剪贴板中还包含两个 import |
| 文件搜索 | 在默认的 [native](../native) 目录点 `lib.rs`，或输入自己的目录绝对路径和关键词 | Fff 返回相对路径和耗时，可复制完整路径。首次提交建立目录索引，查询新目录时替换旧索引 |
| 混合检索 | 点「运行检索」后切换特征 | 对比全文命中、工作区过滤与向量排序 |
| Wasm 实验 | 选地址 0x07，调用两次 inc。再写入 255，调用 inc。运行 GC 探针 | 内存从 40 增至 42，255 回绕为 0。GC 探针通过结构体和函数引用返回输入的 i32 |
| Ghostty 终端 | 先在预览模式输入中文，读取屏幕、重置。点「启动本地 Shell」再输入 `echo hello` | 原生组件解析控制序列。Shell 使用 Windows 的 cmd.exe 或 Unix 的 /bin/sh，结束会话或切走标签时关闭 PTY |
| 音频播放 | 点「测试音 A」，暂停、定位、继续、调音量，切换「测试音 B」 | 看输出峰值和输出时钟。切页后继续播放，点停止释放设备 |
| Spotify | 粘贴 Spotify 分享链接或 URI，确认后点打开 | 官方客户端或浏览器接管播放 |
| 文件工具 | 点「示例目录」预览图像或表格，选「项目目录」查看 Git 状态、空间分析 | 按需读取目录和元数据，也能计算摘要、导出新文件、验证 ZIP |
| 宿主信息 | 查看构建来源、注册表和功能状态，复制诊断 | 可以核实本次真正选中的宿主。诊断不会包含搜索内容和工作区路径 |

Windows 构建提供 QuickSearch 时，文件搜索会多出两个选项。用「拼音增强」在示例目录搜索 `zwcs` 可找到 `中文测试.txt`。选择「Windows 应用」后，首次提交非空关键词才会枚举快捷方式。不会启动应用、安装索引服务或请求提权。

终端页需要包含 `GhosttyTerminal` 的 Native 构建。预览不执行命令。Playground 的 `process.execute` 显式允许启动系统 Shell，启动后输入的内容具有本地用户的执行权限，请只运行可信命令。自有应用若只需显示终端，可单独使用 `GhosttySession` 或 `GhosttyTerminal`，不必授予 Shell 权限。

![Ghostty 原生终端的中文、颜色与光标预览](images/terminal.png)

### 混合检索

选择带有 `SqliteStore`、`HeedStore`、`Sdr` 和 `VectorIndex` 的 Native 构建。在「混合检索」点「运行检索」。示例会写入五篇本地文档并保存上一次提交的关键词。输入「全文检索」或「检索」时，未筛选的最近邻为 4。限定工作区和特征后，向量重排得到 2、1。换成特征 404 看第 5 篇，换成 500 看空集。输入「音」试单字搜索。示例向量是固定数字，计算在本机进行。见[应用示例](NATIVE.md)和[验证记录](../research/LOCAL-SEARCH.md)。

### 关闭窗口和退出

首次进入「音频播放」后，同一播放器会保留到窗口真正卸载或退出应用。切换到其他标签、隐藏窗口和最小化不会中断播放。点停止可单独释放当前音频输出。

- Windows 和 Linux Native 首次使用时，先点一次托盘图标或菜单里的「显示窗口」，让应用确认托盘可用。之后关窗就会隐藏，点击图标或「显示窗口」可恢复。macOS Native 另有 Dock 的重新唤起入口。
- 托盘未确认时，关闭按钮会请求最小化到任务栏。Linux 桌面需要 StatusNotifierItem 支持，GNOME 可能需要 AppIndicator 扩展。缺少窗口管理器时，最小化可能没有效果。GPUI 后端也采用最小化策略，本仓启动器当前使用 Native。
- 需要结束后台进程时，选托盘菜单「退出」或侧栏的「退出应用」。窄窗口下侧栏只显示电源图标。`nsh dev` 的开发服务器由启动它的终端管理。

### Spotify

在独立页面粘贴 `https://open.spotify.com/…` 分享链接或 `spotify:track:…` 等 URI。支持歌曲、专辑、歌手、歌单、节目和单集。核对去掉分享参数的预览，再点打开按钮。由系统浏览器或 Spotify 客户端处理登录、播放和订阅条件，失败时可以复制链接。

本入口没有窗口内 Spotify 解码或设备控制。切换标签或按回车不打开链接。它与 `AudioDeck` 分开，不提供 Spotify 混音或交叉渐隐。详情见[官方播放边界与窗口策略](../research/PLAYBACK-AND-TRAY.md)。

### 播放文件和直链

需要在「宿主信息」看到 `AudioDeck`。两份测试音由启动器在本地生成，未点击播放前不会打开设备。可拖入音频文件或粘贴绝对路径，再点「载入播放」。本地支持 MP3、FLAC、PCM WAV、Ogg Vorbis、ADTS AAC 和 AAC M4A。完整解码后可定位，每首限制 256 MiB 双声道 f32 PCM，48 kHz 下约 11 分 39 秒。较长录音可切换为「顺序播放」。

在「在线流媒体」输入 HTTP(S) 音频直链。播放时按需读取，解码队列最多 3 秒，设备回调前的输出队列最多 0.5 秒。协议、容器、解码器和系统声卡另有缓冲。顺序播放和网络流没有定位功能，未知时长显示为 `–:––`。使用直链，重定向、HLS、DASH、在线 MP4 和 DRM 不在支持范围。卡住的网络读取设有 5 秒超时，停止和切换立即丢弃旧音源，遇到错误可重新载入。

**本机模拟直播**。没有现成直链时，可用以下命令启动。需要支持 `AudioDeck` 的运行编号。

```sh
node playground --ci=RUN_ID --stream-demo
```

打开「音频播放」→「在线流媒体」→「填入测试流」，再点「载入播放」。启动器只在本机回环地址监听临时端口，每 250 毫秒发送一段合成 WAV，共 30 秒。可以暂停后观察缓冲量，再恢复或直接切回测试音。为确保流量留在本机，启动器只在带测试流的子进程中为 `127.0.0.1` 补充 `NO_PROXY` 例外。退出开发进程时服务关闭。普通开发启动不会开设这个音频服务，窗口测试会自动使用它。

### 试听循环、切换与效果

1. 点「测试音 A」，打开「循环与切换」。使用默认的 2 到 4 秒区间，点「循环 A–B」，观察回绕次数。也可以用「取当前」定位边界或选「整曲循环」。
2. 点「预载 B」，等到「下一首已就绪」。调节重叠时长后点「立即切换」，或者先「退出循环」等待自动衔接。设为 0 秒可听到直接拼接的效果。
3. 进入「混音台」切换「柔和」「空间」预设，调节声像、宽度、低通、延迟、反馈和效果量。此处也适用于长文件和在线流。切换三个播放面板或其他标签会保留播放。

![混音台的双声道效果和六个参数](images/mixer.png)

### 查看文件与导出

在「文件工具」选择「示例目录」或输入任意有读取权限的本机目录。选中文件后点「预览」或「SHA-256」。输入预期摘要可比对。点「导出」后给副本、目录或 ZIP 起一个新名字，结果位于应用数据的 `exports` 子目录。可以打开「导出目录」再验证 ZIP。重名时保留原文件。预览 Office 文件显示 ZIP 目录，OBJ 显示顶点和面的统计。

「Git 状态」依赖系统 Git，在子目录运行时显示仓库根和变更。如果源码副本上层有无法读取或不完整的 `.git`，宿主会报告仓库不可用。要验证本仓库的状态，建议使用 `git clone` 取得独立工作树。未安装 Git 仍可使用文件功能。「空间分析」按文件逻辑长度统计，遇到链接、不可读项或扫描上限会报告跳过和截断。

### 本地权限

[示例配置](nsh.json)允许音频、剪贴板、窗口和托盘管理、系统打开 HTTPS 链接、系统位置、全盘读取、写入 `${dataDir}/exports` 和 `${dataDir}/baldron-search`、对任意站点的 HTTP(S) GET，以及运行系统 Shell 和 Git。只在可信环境使用。Shell 中的命令具有当前用户权限。接入自有应用时按[模块说明](NATIVE.md)缩小授权。

### 试用 MoonBit 解析器

可选安装 [MoonBit](https://www.moonbitlang.com/download/) 后运行以下命令。普通启动不会调用 MoonBit。

```sh
node playground --ci=RUN_ID --moonbit
```

在 Wasm 实验中打开「MoonBit AST」。对同一个中文表达式切换 `wasm` 和 `wasm-gc`，比较首次解析与复用实例的耗时。输入 `1 + )` 可查看错误位置。样例将 UTF-8 写入线性内存，读取模块生成的 JSON，最多接受 4096 字节输入。离开页面会释放实例。编译的[解析器源代码](../research/wasm/ast/parse.mbt)和[测量说明](../research/WASMTIME.md)均在本仓库。

## 切换宿主和复现问题

- `--ci` 按平台选择本仓库 `hosts.yml` 最近可用的 `main` 推送产物，核对提交与 SHA-256，缓存到 `target/playground/`。其他平台还在构建或失败时也可以使用。每次启动会向 GitHub 查询元数据。Linux 解压需要 `unzip` 和 `tar`，Windows 使用系统自带的 `tar`。
- `node playground --ci=RUN_ID` 可试用指定构建，替换为本仓库 **NSH desktop binaries** 的数字运行编号。仅接受本仓分支的 push 或手动运行，拒绝 PR、fork 和其他工作流。请确认信任该提交后再运行。
- 默认发布包使用 `npm ci` 和 SDK 的 `curl`、`tar` 下载逻辑。宿主缓存位于 `playground/node_modules/.cache/nsh-host/`。
- 复现指定构建时用 `NSH_HOST_DIR` 指向已解压的 **Native 根目录**，与 `--ci` 互斥。该目录应同时包含 `runtime/`、`native-modules.json` 和 `icons/lucide.ts`。这种方式也适合离线或开发分支的产物。

```powershell
$env:NSH_HOST_DIR = 'D:\builds\my-native'
node playground
Remove-Item Env:NSH_HOST_DIR
```

```sh
NSH_HOST_DIR=/path/to/my-native node playground
```

## 开发与验证

保存 TSX 后，窗口顶部会提示 `Update ready · Reload`。点击提示或按 `Ctrl+R` 应用更新。要在每次重建后立即应用，启动前设置 `NSH_AUTO_RELOAD=1`，例如在 PowerShell 里执行 `$env:NSH_AUTO_RELOAD = '1'`。重载会重新挂载应用，正在试听时可以保留默认的手动确认。

以下命令使用同一次构建。把 `RUN_ID` 替换为实际编号。

```sh
node playground setup --ci=RUN_ID
node playground check --ci=RUN_ID
node playground test --ci=RUN_ID
node playground build --ci=RUN_ID
node --test playground/ci.test.mjs
```

前四个命令依次准备宿主和绑定、检查类型、在真实桌面窗口运行交互测试、生成本地应用包。可加 `--moonbit`。去掉 `--ci=RUN_ID` 会使用指定的 `NSH_HOST_DIR` 或锁定的预发布。测试需要图形会话，Linux 无头环境可用 Xvfb。Windows 用例会主动搜索一次 Command Prompt，确认仅在提交查询后加载应用列表，全程不启动任何匹配项。最后一项测试产物选择、校验和版本配对，无需桌面。应用包包含示例目录的本机路径，仅用于开发。

从仓库根运行 `node playground test --ci=RUN_ID --filter=HybridSearch` 可单测混合检索。也可按 `Spotify` 或 `Tray` 筛选。Spotify 测试由 NSH 测试代理拦截系统打开请求，不连接真实服务。进入 `playground` 运行 `nsh test Tray.test.tsx` 可模拟三种桌面系统的关闭、唤起和退出。真实托盘仍需通过桌面图标检查。

音频窗口测试通过本机临时 HTTP 服务验证响应结束前已播放。可单独运行 `node playground test --ci=RUN_ID --filter=AudioDeck` 或 `--filter=AudioStudio`。设 `PLAYGROUND_REQUIRE_AUDIO=1` 会将缺少输出设备视为失败。设 `PLAYGROUND_REQUIRE_GIT=1` 会要求 Git 能识别当前仓库。旧宿主会验证缺失时的提示。缺少文件导出或全部音频能力时，对应的进阶测试会报告跳过。仅有基础播放的版本还会验证混音和切换面板隐藏。

增加新演示时，在 [src](src) 编写页面，向 [App.tsx](App.tsx) 添加标签和页面分支，在 [Playground.test.tsx](Playground.test.tsx) 补一条可操作的检查。可选能力参照 [native.ts](src/native.ts) 检查后再调用，保留旧宿主和其他平台的可用页面。

[启动脚本](run.mjs) 使用本仓 SDK 生成模块入口和类型声明，并将目标信息、[测试模块](../native/tests/fixtures)和可选的 MoonBit 产物写入 `generated/host.ts`。不要手改这些生成物。此应用只引用 Native 预构建，新增 Rust 绑定应在宿主内注册并重新构建对应平台。
