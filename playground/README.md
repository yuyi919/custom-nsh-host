# NSH Playground

在本仓库直接试用 Native 模块。改 TSX 可以热更新，切换宿主后重启即可。无需克隆 Baldron OS，也不需要在本机运行 Cargo。

## 启动

在 Windows x64 或 Linux x64 桌面上安装 Node.js 22、npm 和 [NSH CLI 0.10.0](https://github.com/longbridge/nsh/releases/tag/v0.10.0)。用 `nsh --version` 核对版本。以下命令在仓库根目录运行。

**体验主分支的 Wasm 和搜索**，先确认 [GitHub CLI](https://cli.github.com/) 已登录且有 Actions 读取权限。

```sh
node playground --ci
```

**只用已发布的预构建**，无需登录 GitHub。

```sh
node playground
```

默认版本由 [package-lock.json](package-lock.json) 固定。首次启动自动安装 SDK、按平台下载 Native 并校验。当前的 `0.0.3-dev.50217152568` 可用图标和搜索，缺少 `WasmInstance`，Wasm 标签会显示切换说明。

![在 Linux Native 运行的图标工坊，可搜索 Lucide 图标、修改尺寸、线宽和颜色并复制 TSX](preview.png)

## 可以试什么

| 标签 | 操作 | 观察结果 |
| --- | --- | --- |
| 图标工坊 | 搜索 `star`，选中图标，调节尺寸、线宽、颜色并复制 TSX | 预览和代码同步更新，剪贴板中还包含两个 import |
| 文件搜索 | 在默认的 [native](../native) 目录点 `lib.rs`，或输入自己的目录绝对路径和关键词 | Fff 返回相对路径和耗时，可复制完整路径。首次提交建立目录索引，查询新目录时替换旧索引 |
| Wasm 实验 | 选地址 0x07，调用两次 inc。再写入 255，调用 inc。运行 GC 探针 | 内存从 40 增至 42，255 回绕为 0。GC 探针通过结构体和函数引用返回输入的 i32 |
| Ghostty 终端 | 先在预览模式输入中文，读取屏幕、重置。点「启动本地 Shell」再输入 `echo hello` | 原生组件解析控制序列。Shell 使用 Windows 的 cmd.exe 或 Unix 的 /bin/sh，结束会话或切走标签时关闭 PTY |
| 音频播放 | 点「测试音 A」，暂停、定位、继续、调音量，切换「测试音 B」 | 看输出峰值和输出时钟。停止或切走标签会释放设备 |
| 宿主信息 | 查看构建来源、注册表和功能状态，复制诊断 | 可以核实本次真正选中的宿主。诊断不会包含搜索内容和工作区路径 |

Windows 构建提供 QuickSearch 时，文件搜索会多出两个选项。用「拼音增强」在示例目录搜索 `zwcs` 可找到 `中文测试.txt`。选择「Windows 应用」后，首次提交非空关键词才会枚举快捷方式。不会启动应用、安装索引服务或请求提权。

终端页需要包含 `GhosttyTerminal` 的 Native 构建。预览不执行命令。Playground 的 `process.execute` 显式允许启动系统 Shell，启动后输入的内容具有本地用户的执行权限，请只运行可信命令。自有应用若只需显示终端，可单独使用 `GhosttySession` 或 `GhosttyTerminal`，不必授予 Shell 权限。

### 播放文件和直链

需要在「宿主信息」看到 `AudioDeck`。两份测试音由启动器在本地生成，未点击播放前不会打开设备。可拖入音频文件或粘贴绝对路径，再点「载入播放」。本地支持 MP3、FLAC、PCM WAV、Ogg Vorbis、ADTS AAC 和 AAC M4A。完整解码后可定位，每首限制 256 MiB 双声道 f32 PCM，48 kHz 下约 11 分 39 秒。较长录音可切换为「顺序播放」。

在「在线流媒体」输入 HTTP(S) 音频直链。播放时按需读取，待播 PCM 最多 3 秒，另有协议、容器与解码器工作内存。顺序播放和网络流没有定位功能，未知时长显示为 `–:––`。使用直链，重定向、HLS、DASH、在线 MP4 和 DRM 不在支持范围。卡住的网络读取设有 5 秒超时，停止和切换立即丢弃旧音源，遇到错误可重新载入。

Playground 为本地开发明确允许音频、读取本地文件、对任意站点的 HTTP(S) GET 和启动 Shell。只在可信工作区运行。自有应用可按实际需要缩小 `fs.read`、`network.http` 和 `process.execute`。运行 `node playground test --ci=RUN_ID --filter=AudioDeck` 时，启动器只给该项测试开一个临时本机流，不需要对外访问音乐站点。设 `PLAYGROUND_REQUIRE_AUDIO=1` 使无输出端点也算作测试失败。

### 试用 MoonBit 解析器

可选安装 [MoonBit](https://www.moonbitlang.com/download/) 后运行以下命令。普通启动不会调用 MoonBit。

```sh
node playground --ci --moonbit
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

```sh
node playground setup --ci
node playground check --ci
node playground test --ci
node playground build --ci
node --test playground/ci.test.mjs
```

四个子命令依次用于只生成绑定、检查类型、在真实桌面窗口运行交互测试、生成本地应用包。都可去掉 `--ci` 或加 `--moonbit`。测试需要图形会话，Linux 无头环境可用 Xvfb。Windows 用例会主动搜索一次 Command Prompt，确认仅在提交查询后加载应用列表，全程不启动任何匹配项。最后一项只测试产物选择和校验，无需桌面。应用包包含示例目录的本机路径，仅用于开发。

增加新演示时，在 [src](src) 编写页面，向 [App.tsx](App.tsx) 添加标签和页面分支，在 [Playground.test.tsx](Playground.test.tsx) 补一条可操作的检查。可选能力参照 [native.ts](src/native.ts) 检查后再调用，保留旧宿主和其他平台的可用页面。

[启动脚本](run.mjs) 使用本仓 SDK 生成模块入口和类型声明，并将目标信息、[测试模块](../native/tests/fixtures)和可选的 MoonBit 产物写入 `generated/host.ts`。不要手改这些生成物。此应用只引用 Native 预构建，新增 Rust 绑定应在宿主内注册并重新构建对应平台。
