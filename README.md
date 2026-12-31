# Baldron OS 桌面宿主

本仓固定 [NSH v0.11.1](https://github.com/longbridge/nsh/tree/9b9260cd8ce04e797729e424c6188f79715bce85) 和 fff-search 0.12.1。[调研与计时](research/README.md) · [上游对照与维护](research/UPSTREAM.md)

## 试用宿主

试用本分支的 Windows 或 Linux x64 Native，请安装 Node.js 22、npm 和[官方 NSH 0.11.1 CLI](https://github.com/longbridge/nsh/releases/tag/v0.11.1)，并登录 GitHub CLI。在仓库根目录执行下列命令，把 `RUN_ID` 换成[本分支已上传 Native 的运行编号](https://github.com/yuyi919/custom-nsh-host/actions/workflows/hosts.yml)。无需本地编译。

```sh
node playground --ci=RUN_ID
```

`node playground --ci` 跟随主分支，可能与开发分支版本不同。`node playground` 使用锁定的旧预发布，仍需 0.10.0 CLI。在「宿主信息」核对来源和可用能力。详见 [Playground 启动、截图与测试](playground/README.md)。

[Folio 书签示例](examples/bookmarks/README.md) 使用同一个自定义 Native 宿主。选择导出 `LocalCatalog` 的构建，执行 `node examples/bookmarks setup --ci=RUN_ID` 后用 `node examples/bookmarks` 启动。首次归档需本机 Chrome、Edge 或 Chromium，`setup` 会用 Rust 构建示例工具。只需浏览已有库时，两条命令都可加 `--no-tool`，Windows 首次仍需编译小型启动器。

## 应用使用的 SDK

应用实际使用的版本以其 `package.json` 和锁文件为准。[v0.0.3-dev.50217152568](https://github.com/yuyi919/custom-nsh-host/releases/tag/v0.0.3-dev.50217152568) 的 `nsh-host.tgz` 与 Windows、Linux x64 Native 来自[同一轮构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/50217152568)，支持从 `baldron-nsh-native` 导入。该轮未发布 CLI、GPUI 或 macOS 构建。**这份预发布需要官方 NSH 0.10.0 CLI**。部分发布会沿用其他平台的旧包。切换版本时，按当前平台 `native-modules.json` 的 `nsh` 字段匹配 CLI，再生成类型和字节码。

安装应用依赖后，在应用仓库根目录运行 `vp run nsh:setup`（SDK 命令为 `pnpm exec nsh-host setup`）。默认本地 Native 路径按 SDK 的 `package.json#nshPlatforms` 下载当前平台包，校验 SHA-256，缓存在 `node_modules/.cache/nsh-host`。应用启动脚本通过 `@yuyi919/nsh-host/runtime` 的 `selectHost()?.environment()` 取得 `NSH_RUNTIME` 并传给 CLI。单独执行 setup 不会修改父 shell。

- [build.py](build.py) 调用 Native 的 `--describe-custom-nsh` 导出 `native-modules.json`。[setup](sdk/lib/bindings.mjs) 据此在应用 `node_modules` 写入 `baldron-nsh-native` 和 `nsh-icon` 的 JS 桥接入口与类型声明，另将 `icons/lucide.ts` 写为 `nsh-icon-lucide/index.ts`。只有历史版本 `0.0.0-dev.50134851153` 缺清单时可使用内置兼容声明。旧宿主注册名为 `dschat-native` 时，SDK 仍生成 `baldron-nsh-native` 入口并调用旧注册表。清理依赖后须重新 setup。
- 应用可按包名直接导入上述模块。官方 CLI 不会自动从定制宿主生成这些入口。类型检查通过后仍需在对应 Native 实测调用，Windows 才提供 QuickSearch。
- [选择逻辑](sdk/lib/runtime.mjs) 遇到显式 `NSH_BIN`、`NSH_BACKEND=cli`、需本地 Rust 构建的应用或依赖锁信息不足时跳过适配。自动下载仅适用于索引内的 Native 平台，CI 需设 `NSH_USE_PREBUILT=1`。显式 `NSH_HOST_DIR` 使用本地布局，跳过下载和入口生成，GPUI 还需目录内有 CLI。

## 本地检索、终端、音频和文件工具

用包含对应导出的 Native 构建运行 [Playground](playground/README.md)。能力由所选二进制的 `native-modules.json` 决定。上面的 `0.0.3-dev.50217152568` 尚未包含以下功能。具体接口、授权和资源上限见[原生模块使用说明](playground/NATIVE.md)。

- `baldron-nsh-native` 提供 Ghostty 原生组件、离屏 VT 和显式授权的 `LocalPty`。只显示终端时无需启动 Shell。用户请求本地会话后用 `await LocalPty.open(cols, rows)` 在后台启动。参考 [Terminal.tsx](playground/src/Terminal.tsx)。
- `SqliteStore` 提供持久文档和 FTS5 BM25 全文搜索，`HeedStore` 保存应用键值。`Sdr` 在 Rust 内持有稀疏特征，`VectorIndex` 用 hannoy 搜索应用提供的向量。`LocalCatalog` 为 [Folio 书签示例](examples/bookmarks/README.md) 和其他应用提供可追溯目录、显式关联、内存全文和可重建的位倒排。见[本地检索与过滤](research/LOCAL-SEARCH.md)。
- `AudioDeck` 按需使用 Symphonia 解码、CPAL 输出，分别用 `await deck.playFileAsync(path)`、`await deck.streamFileAsync(path)`、`await deck.playUrlAsync(url)` 打开完整本地素材、长录音和 HTTP(S) 音频流。本地完整解码后支持整曲与区间循环、预载和等功率交叉渐隐。三种音源均可调声像、声场宽度、低通和延迟。结束时调用 `dispose()`。参考 [Audio.tsx](playground/src/Audio.tsx)。
- `FileTools` 提供系统位置、目录分页与自然排序、Git 状态、空间分析、多格式预览、摘要和 ZIP 校验。新建、复制和归档只写入应用导出目录，重名会失败。参考 [Workbench.tsx](playground/src/Workbench.tsx)。
- [上游版本与接入边界](research/NATIVE-MODULES.md)记录了选型依据。构建时通过 Zig 0.17.x 编译 libghostty-vt，使用预构建产物不需要安装 Zig。

Playground 的播放器支持切页和关窗继续播放。首次点托盘图标后可以关窗隐藏，从菜单「退出」结束进程。Spotify 通过官方页面或客户端打开。见[后台播放说明](playground/README.md#关闭窗口和退出)。

## Wasm 实验接口

主分支的 Native 使用 Wasmtime。示例需要本仓库的 SDK 源码和导出 `WasmInstance` 的宿主。预发布 `0.0.3-dev.50217152568` 缺少这两个 Wasm 入口。Web 仅需支持该入口的 SDK 和浏览器的 WebAssembly。两个目标可以共用同一份 TSX，示例使用 [counter.wasm](native/tests/fixtures/counter.wasm) 的 `inc` 函数。

```ts
import { nativeModule } from "nsh";
import { instantiateWasm } from "@yuyi919/nsh-host/wasm";

async function increment(bytes: Uint8Array) {
  const vm = await instantiateWasm(bytes, nativeModule);
  try {
    vm.write(7, new Uint8Array([40]));
    vm.call("inc", 7);
    return vm.read(7, 1)[0]; // 41
  } finally {
    vm.dispose();
  }
}
```

- Web 使用浏览器内置引擎，不调用原生注册表。普通浏览器项目可以省略第二个参数。NSH Native 通过 `nativeModule("baldron-nsh-native")` 使用 Wasmtime 51.0.2。进程复用引擎，每次构造都会重新编译，实例独立持有状态。释放后再次调用会报错。
- 模块内部可用 SIMD、函数引用和 WasmGC。MoonBit 的普通 `wasm` 可兼容[上一版 Wasmi 实验](research/WASM.md)。使用 `wasm-gc` 时还需确认浏览器支持，GC 对象保留在模块内部。见[两种宿主的实测与复现](research/WASMTIME.md)。
- 共同接口面向无 imports 的核心 Wasm。使用 i32、f32、f64 参数，允许无返回值或一个数值结果。读写要求模块导出名为 `memory` 的线性内存，按字节寻址并复制。暂不提供 WASI、JS 回调、i64、多返回值和 wasm-bindgen 胶水层。模块和单次读写分别限制为 8 MiB。
- `await instantiateWasm(bytes, nativeModule)` 在支持 `WasmInstance.instantiate` 的 Native 上把编译和启动函数交给工作线程。旧宿主回退到同步构造器。Web 继续使用浏览器的异步编译和实例化。复用实例能省去重复编译。具体测量和各模块分工见[线程与响应性](research/THREADING.md)。
- 仅运行可信的小型计算模块。实例的 `call`、`read`、`write` 同步执行，长计算或大块复制仍可能拖慢交互。原生每实例最多一张 65,536 项表。一个线性内存和独立的 GC 堆各有 64 MiB 上限，编译器、机器码和宿主开销另计。启动函数及每次调用分别有 500 万 Wasmtime fuel，编译期间不计 fuel。浏览器遵循自身资源限制，没有等价的 fuel 保护。不要把此接口用作不可信代码的隔离工作区。
- 使用与宿主配套的官方 CLI（本分支为 NSH 0.11.1）、Python 3.12 和 npm 验证。执行 `python ci/smoke_wasm.py web --out target/wasm-web` 后用 HTTP 服务打开输出中的 WasmProbe，预期显示 `Wasm result 41 42 42`。解压 Native 构建包后执行 `python ci/smoke_wasm.py linux --runtime <解压目录>/runtime`，Windows 将 linux 换成 windows。示例打包本地 SDK，无需发布。

## 可构建目标

| 平台 | CLI | 原生宿主 | GPUI 宿主 |
| --- | --- | --- | --- |
| Windows x64 | nsh.exe | nsh-windows-host.exe | nsh-gpui-host.exe |
| Linux x64 | nsh | nsh-linux-host | nsh-gpui-host |
| macOS ARM64 | nsh | nsh-macos-host | nsh-gpui-host |

定制 CLI、Native 和 GPUI 静态注册 `nsh-icon@0.2.5` 的 Icon。各 tar.gz 附带同版本 Lucide TS 源码和许可证。定制 CLI 的[冒烟样例](smoke/App.tsx) 使用相对导入 `./lucide`，与 SDK 生成的包名入口分开验证。应用另行声明 Rust 模块可能触发专属宿主构建，丢失预编译注册。

## 开发构建

推送到 `main` 或 `dev/**`、提交 PR 时，默认只构建 Windows x64 Native、Windows x64 GPUI 和 Linux x64 Native。Actions 运行页的每个目标产物包含一份 tar.gz，npm 包在发布阶段生成。默认只保存构建产物。手动运行可以另选预发布。

在 **Actions → NSH desktop binaries → Run workflow** 选择分支，勾选需要的目标。也可在仓库中用 GitHub CLI 单独构建 Windows Native。

```sh
gh workflow run hosts.yml --ref main -f windows_native=true -f windows_gpui=false -f linux_native=false
```

需要其他组合时，填写 `build_targets` 覆盖三个默认勾选项。`full` 的优先级最高，勾选后构建全部九项。每个 CLI 任务运行搜索和 TSX 冒烟测试，Windows Native 任务另跑 quick-search 和原生模块测试。Windows 和 Linux Native 默认使用官方 CLI 检查、打包并运行 Playground。Linux 还用独立的虚拟声卡验证输出、运行含解码器和网络的集成测试。在本仓库手动调度时，上传后还会用 GitHub CLI 下载本次 Native 并检查绑定生成。可用 `playground_smoke=false` 跳过窗口、下载验证和这组 Linux 集成测试。

手动勾选 `bookmarks_smoke` 会在所选的 Windows 和 Linux x64 Native 上独立验证 [Folio](examples/bookmarks/README.md#开发验证)。这一步使用当次的打包产物，覆盖无工具授权下的浏览和本机浏览器归档，不下载模型。默认关闭。

## 手动预发布

进入 [NSH desktop binaries](https://github.com/yuyi919/custom-nsh-host/actions/workflows/hosts.yml)，点击 **Run workflow**，选择包含本流程的分支，勾选 `prerelease`。支持两种来源。

- **本轮构建完成后发布**。留空 `source_run_id`，选择构建目标。只有整轮构建成功才会进入发布步骤。
- **直接发布已有产物**。填写 `source_run_id`，取自 Actions 运行页 URL 中 `/runs/` 后的数字。此模式跳过编译，忽略所有构建选项。只能选择同仓库、同分支、同工作流、成功的 push 或手动运行，不能选 PR 或已失效的产物。发布标签指向原始构建提交，SDK 由本次发布工作流的代码打包。

两种模式都可以在 `publish_targets` 填写要发布的产物名，用英文逗号分隔。留空将发布来源中全部可用的目标。每个产物独立选择，不会自动捎带其他组件。使用 SDK 时，更新原生模块只需重新构建并发布受影响的 Native 目标。若使用下文的手动配对方式，再选入同一提交的定制 CLI。

| 平台 | Native | GPUI | CLI |
| --- | --- | --- | --- |
| Windows | `windows-x64-native` | `windows-x64-gpui` | `windows-x64-cli` |
| Linux | `linux-x64-native` | `linux-x64-gpui` | `linux-x64-cli` |
| macOS | `macos-arm64-native` | `macos-arm64-gpui` | `macos-arm64-cli` |

`prerelease_tag` 可以指定新标签，如 `v0.0.3-windows.3`，留空生成 `v0.0.3-dev.<本次运行编号>`。已有标签、重复目标或不存在的目标会被拒绝。流程验证每份 Actions 压缩包的 SHA-256，上传选中的 tar.gz 和 SHA256SUMS。选择 Native 时还会发布对应平台的 npm 包及统一 SDK `nsh-host.tgz`，未选平台按发布时间沿用最近有 SHA-256 的平台包（含预发布），找不到则省略。只选 CLI 或 GPUI 不生成 SDK。预发布保留现有 Latest。应用仓库的 SDK 依赖需单独更新。

例如，构建三项，只发布其中两项。

```sh
gh workflow run hosts.yml --ref main \
  -f build_targets=windows-x64-native,windows-x64-gpui,linux-x64-native \
  -f prerelease=true -f publish_targets=windows-x64-native,linux-x64-native
```

已有成功运行时，以下命令只发布指定目标。将 RUN_ID 替换为原始运行编号，`--ref` 必须与原运行分支一致。若原分支已删除，请从当前分支重新构建。

```sh
gh workflow run hosts.yml --ref main \
  -f source_run_id=RUN_ID -f prerelease=true \
  -f publish_targets=windows-x64-native
```

本地运行 `python3 -m unittest discover -s ci` 和 `node --test sdk/test/*.test.mjs playground/ci.test.mjs` 检查发布与 SDK 逻辑，测试不会实际发布。使用 Python 3.11 或更新版本。

## 完整发布与手动运行

工作流监听所有 `v*` 标签推送，正式发布请使用 `vX.Y.Z`。九项成功后发布九个 tar.gz、三个 Native 平台 tgz、SDK 和 SHA256SUMS。部分预发布以实际资产为准。

以下路径适用于同时提供定制 CLI 和对应宿主的版本。[复合 Action](action.yml) 按 `version` 和 `backend` 下载并校验这两份 tar.gz。仅有 Native 的预发布请走上面的 SDK 路径。

```ts
import { Fff } from "baldron-nsh-native";

export async function searchFiles(workspace: string, query: string) {
  return await Fff.search(workspace, query);
}
```

将同一标签的两个 tar.gz 解压到同一目录，把 bin 加到 PATH。项目目录中运行以下命令，按平台替换最后一行的宿主名。

```sh
nsh check
nsh build --release -o .nsh/out
/path/to/host/runtime/gpui/nsh-gpui-host --bundle .nsh/out/bundle.nshc
```

CLI 与宿主静态注册相同模块。无需在应用的 nsh.json 声明该模块或安装 Cargo。保留输出目录中的 app.json 和资源。宿主按 NSH 的 runtime/<后端> 目录布局存放。开发时可用配套 CLI 执行 nsh run --target gpui，或将 gpui 换成已安装的 linux、macos、windows。若机器上设置过 NSH_RUNTIME，请将它指向解压后的 runtime 目录。首次 check 仍可能下载 TypeScript 检查工具。

Fff.search 接收可信的绝对工作区目录和模糊查询，返回最多 50 个相对文件路径。首次查询在后台建立索引，等待上限 30 秒。进程复用最近一个目录的索引和文件监听，切换目录时替换。当前只做文件名和路径匹配，未开放全文 grep。原生文件访问绕过 JS 沙箱，仅加载可信 bundle，只把用户选择的目录交给搜索模块。Linux Native 直接依赖 GTK 4.14 及以上版本和 ALSA，使用 WebView 时才动态加载 WebKitGTK 6。GPUI 的图形和媒体依赖见[构建工作流](.github/workflows/hosts.yml)。产物是上游开发宿主，未签名，未公证。

## 新增模块与类型声明

- 给 `baldron-nsh-native` 增加导出时，在 [native/Cargo.toml](native/Cargo.toml) 加入需要的依赖，在 [native/src/lib.rs](native/src/lib.rs) 注册模块。平台条件也会影响该平台生成的类型。
- 引入拥有独立注册表的 crate 时，按 [prepare.py](prepare.py) 中的 `nsh-icon` 接入方式同步添加构建依赖和注册表，核对运行时与 `--describe-custom-nsh` 使用的集合一致。额外的 TS 资源要单独打包并提供入口，Lucide 就是一个例子。
- [describe_host](native/src/lib.rs) 使用 NSH 的 `Description::of` 生成各模块的 `exports` 和 `declarations`。检查 Native 归档内的 `native-modules.json`，然后用发布的 SDK 执行 setup，核对生成的 `index.d.ts`，不要手改生成文件。用 `nsh check` 检查类型，再从桌面 TSX 直接导入并实际调用新接口。

## 维护宿主

详见[维护与升级检查清单](research/UPSTREAM.md)。使用稳定版 Rust、Python 3.12、Git、curl、Linux 与 Windows 上的 Zig 0.17.0 和对应平台的构建依赖，详见 .github/workflows/hosts.yml。在仓库根目录执行以下命令。

```sh
python prepare.py
cargo test --locked --manifest-path native/Cargo.toml
python build.py cli linux-x64
python build.py native linux-x64
python build.py gpui linux-x64
```

`prepare.py` 校验[固定版本和来源](ci/upstream.py)，向 CLI 和四个宿主入口加入同一个 registry，再恢复两个工作区锁文件。若 `nsh/` 仍是旧版，先把该目录移到其他位置再重新执行。`.nsh-deps/` 中的 Ghostty 由已校验的发行包生成，只调整两项 NSH 依赖版本。

依赖变化后，先运行一次 prepare.py，分别对 native、nsh、nsh/crates/gpui 的 Cargo.toml 执行 cargo metadata --format-version 1，保存 native/Cargo.lock 并将后两个 Cargo.lock 分别复制到 locks/desktop.lock 和 locks/gpui.lock。再次运行 prepare.py 前先保存锁文件。升级 NSH 时同时核对官方 CLI 归档摘要、注册位置和 Playground 支持的版本。应用升级需配合对应平台已发布的宿主。

CI 在 CLI 任务中运行 Rust 搜索测试、TSX 打包和无界面搜索测试。Windows 和 Linux Native 的窗口验证使用本次打包的二进制。GPUI 目前检查构建与打包。发布前请在目标机器实测窗口、图形驱动、系统依赖和 sidecar。NSH 按 Apache-2.0 发布，FFF 按 MIT 发布，分发时请保留相关许可并核查其余依赖许可。

## Windows 按需搜索

Windows 版默认启用 `baldron-nsh-native` 的 `quick-search` feature。它使用 [VeloFiles 的只读子集](quick-search/README.md)。其他平台不链接该依赖。该搜索模块不包含索引服务、服务通信、提权、MFT、USN 监听或启动应用的代码路径。即使以管理员身份运行也使用相同路径。

在 Windows 定制 Native 配合 SDK 或配套定制 CLI 时可从 `baldron-nsh-native` 导入 `Fff` 和 `QuickSearch`。跨平台应用请将仅限 Windows 的导入放在平台专用入口中。

| 调用 | 行为 |
| --- | --- |
| `Fff.search(root, query)` | 原有项目搜索，返回最多 50 个相对路径，不枚举应用 |
| `QuickSearch.files(root, query)` | 复用同一个 FFF 工作区，交替合并普通匹配和中文文件名拼音匹配，去重后最多 50 个相对路径 |
| `QuickSearch.appsReady()` | 只读缓存状态，不触发扫描 |
| `QuickSearch.apps(query)` | 首次非空查询扫描开始菜单和桌面快捷方式，并加入系统工具。返回最多 50 个含 name 和 path 的对象，不执行结果 |

两个文件接口共享一个活动根目录和 FFF 的文件监听器。切换根目录会替换旧索引。拼音补充匹配会遍历内存中的文件名，适合显式查询。应用列表在进程内缓存至退出，安装新程序后需重启宿主才能刷新。没有全盘后台索引。
