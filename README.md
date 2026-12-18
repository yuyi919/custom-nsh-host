# DSChat 桌面宿主

这个模板独立于 dschat。它固定 [NSH v0.10.0](https://github.com/longbridge/nsh/tree/138a434c038b0d7604eb8eaf82719aeb882629b2) 和 fff-search 0.12.1。完整发布生成九个压缩包和 SHA256SUMS，部分平台的预发布以实际资产为准。每台机器取同一版本的 CLI 和一个宿主即可。

[调研与计时](research/README.md) · [上游对照与维护](research/UPSTREAM.md)

`main` 维护 NSH 0.10.0 的预构建宿主。dschat 的官方 NSH 0.10.0 路径可以独立使用。下文涉及定制宿主的步骤仅适用于已接入该宿主的应用。

| 平台 | CLI | 原生宿主 | GPUI 宿主 |
| --- | --- | --- | --- |
| Windows x64 | nsh.exe | nsh-windows-host.exe | nsh-gpui-host.exe |
| Linux x64 | nsh | nsh-linux-host | nsh-gpui-host |
| macOS ARM64 | nsh | nsh-macos-host | nsh-gpui-host |

## 图标实验

宿主项目在编译器、Native 和 GPUI 中注册 `nsh-icon@0.2.5` 的 `Icon`。每个压缩包还附带 `nsh-icon-lucide@0.2.5` 的 `icons/lucide.ts` 和两个包的许可证。Lucide 的 Rust 注册函数为空，TSX 实际使用的是这份文件中的 SVG 常量。构建时按 crates.io 的 SHA-256 校验两个包。

`build.py` 的 CLI 测试把图标文件复制到临时应用，使用 `import { Icon } from "nsh-icon"` 和 `import { Search } from "./lucide"`。应用不声明这两个 Rust 依赖。在 Windows 上，NSH 0.10 可能因应用的 Rust 依赖另建宿主，导致预编译的模块缺失。需使用同一构建的编译器和宿主，旧预览版不含此功能。dschat 尚未自动接入图标文件。

## 开发构建

推送到 `main` 或 `dev/**`、提交 PR 时，默认只构建 Windows x64 Native、Windows x64 GPUI 和 Linux x64 Native。产物在 Actions 运行页的 Artifacts，名称和目录布局与发布包一致。默认只保存构建产物。手动运行可以另选预发布。

在 **Actions → NSH desktop binaries → Run workflow** 选择分支，勾选需要的目标。也可在仓库中用 GitHub CLI 单独构建 Windows Native。

```sh
gh workflow run hosts.yml --ref main -f windows_native=true -f windows_gpui=false -f linux_native=false
```

需要其他组合时，填写 `build_targets` 覆盖三个默认勾选项。`full` 的优先级最高，勾选后构建全部九项。每个 CLI 任务运行搜索和 TSX 冒烟测试，Windows Native 任务另跑 quick-search 和原生模块测试。

## 手动预发布

进入 [NSH desktop binaries](https://github.com/yuyi919/custom-nsh-host/actions/workflows/hosts.yml)，点击 **Run workflow**，选择包含本流程的分支，勾选 `prerelease`。支持两种来源。

- **本轮构建完成后发布**。留空 `source_run_id`，选择构建目标。只有整轮构建成功才会进入发布步骤。
- **直接发布已有产物**。填写 `source_run_id`，取自 Actions 运行页 URL 中 `/runs/` 后的数字。此模式跳过编译，忽略所有构建选项。只能选择同仓库、同分支、同工作流、成功的 push 或手动运行，不能选 PR 或已失效的产物。发布标签指向原始构建提交。

两种模式都可以在 `publish_targets` 填写要发布的产物名，用英文逗号分隔。留空将发布来源中全部可用的目标。每个产物独立选择，不会自动捎带其他组件。若改过原生模块声明，建议选入同一提交的编译器和运行时。

| 平台 | Native | GPUI | CLI |
| --- | --- | --- | --- |
| Windows | `windows-x64-native` | `windows-x64-gpui` | `windows-x64-cli` |
| Linux | `linux-x64-native` | `linux-x64-gpui` | `linux-x64-cli` |
| macOS | `macos-arm64-native` | `macos-arm64-gpui` | `macos-arm64-cli` |

`prerelease_tag` 可以指定新标签，如 `v0.0.2-windows.3`，留空生成 `v0.0.3-dev.<本次运行编号>`。已有标签、重复目标或不存在的目标会被拒绝。流程验证每份 Actions 压缩包的 SHA-256，上传选中的 tar.gz 和 SHA256SUMS。选择 Native 时还会发布对应平台的 npm 包及统一 SDK `nsh-host.tgz`，SDK 会沿用本次未选平台已发布的最近版本，保留现有 Latest。预发布不改 dschat 的版本清单。

例如，构建三项，只发布其中两项。

```sh
gh workflow run hosts.yml --ref main \
  -f build_targets=windows-x64-native,windows-x64-gpui,linux-x64-native \
  -f prerelease=true -f publish_targets=windows-x64-native,linux-x64-native
```

已有成功运行时，以下命令只发布指定目标。将 RUN_ID 替换为原始运行编号，`--ref` 必须与原运行分支一致。合并前在 `experiment/nsh-0.10` 上构建的产物仍需从该分支发布。

```sh
gh workflow run hosts.yml --ref main \
  -f source_run_id=RUN_ID -f prerelease=true \
  -f publish_targets=windows-x64-native
```

本地运行 `python3 -m unittest discover -s ci` 检查选择与校验逻辑，测试不会实际发布。使用 Python 3.11 或更新版本。

## 首次发布

将模板根目录完整提交到新的 GitHub 仓库，保留隐藏的 .github 目录。推送 v 开头的版本标签会构建并在九个任务全成功后生成 Release。首次可用以下命令。

```sh
git tag v0.1.0
git push origin v0.1.0
```

## 在 dschat 的 Windows 打包工作流使用

以下片段放在已有的 checkout、Node、pnpm、Bun 和依赖安装之后，替换官方 NSH 安装、GPUI 组件下载和 Rust 构建步骤。将 OWNER/REPO 换成宿主仓库，保持 Action 引用和 version 一致。私有仓库还需在 Actions 设置里允许 dschat 使用此 Action，并通过 token 输入传入对宿主仓库有 Contents 只读权限的令牌。

```yaml
- uses: OWNER/REPO@v0.1.0
  id: desktop
  with:
    version: v0.1.0
    backend: gpui
    token: ${{ secrets.NSH_HOST_TOKEN }}
- shell: pwsh
  run: ./scripts/package-windows-gpui.ps1 -Mode prebuilt
```

Action 调用 GitHub CLI 下载并校验两份压缩包，把 bin 加到 PATH。Windows GPUI 模式还会设置 NSH_INSTALL_DIR，兼容 dschat 的 prebuilt 查找路径。该脚本生成便携包，原有 standalone 安装程序仍需要单独构建。其他平台可将 backend 设为 native 或 gpui，用 steps.desktop.outputs.host 取得路径。

## 前端和本地运行

```ts
import { Fff } from "dschat-native";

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

Fff.search 接收可信的绝对工作区目录和模糊查询，返回最多 50 个相对文件路径。首次查询在后台建立索引，等待上限 30 秒。进程复用最近一个目录的索引和文件监听，切换目录时替换。当前只做文件名和路径匹配，未开放全文 grep。原生文件访问绕过 JS 沙箱，仅加载可信 bundle，只把用户选择的目录交给搜索模块。Linux 原生宿主依赖 GTK4 和 WebKitGTK 6，GPUI 依赖 GPU、GTK3、WebKitGTK 4.1 和 GStreamer。产物是上游开发宿主，未签名，未公证。

## 维护宿主

详见[维护与升级检查清单](research/UPSTREAM.md)。使用稳定版 Rust、Python 3.12、Git、curl 和对应平台的构建依赖，详见 .github/workflows/hosts.yml。在模板根目录执行以下命令。

```sh
python prepare.py
cargo test --locked --manifest-path native/Cargo.toml
python build.py cli linux-x64
python build.py native linux-x64
python build.py gpui linux-x64
```

prepare.py 校验上游提交，向 CLI 和四个宿主入口加入同一个 registry，再恢复两个工作区锁文件。nsh/ 是可再生成的源码目录。增加模块时在 native/src/lib.rs 注册，在 native/Cargo.toml 添加依赖。依赖变化后，先运行一次 prepare.py，分别对 native、nsh、nsh/crates/gpui 的 Cargo.toml 执行 cargo metadata --format-version 1，保存 native/Cargo.lock 并将后两个 Cargo.lock 分别复制到 locks/desktop.lock 和 locks/gpui.lock。再次运行 prepare.py 前先保存锁文件。升级 NSH 时还需更新标签、提交校验和注册位置，并同步应用版本。

CI 在 CLI 任务中运行 Rust 搜索测试、TSX 打包和无界面搜索测试。宿主任务编译对应二进制。发布前请在目标机器实测窗口、图形驱动、系统依赖和 sidecar。NSH 按 Apache-2.0 发布，FFF 按 MIT 发布，分发时请保留相关许可并核查其余依赖许可。

## Windows 按需搜索

Windows 版默认启用 `dschat-native` 的 `quick-search` feature。它使用 [VeloFiles 的只读子集](quick-search/README.md)。其他平台不链接该依赖。该搜索模块不包含索引服务、服务通信、提权、MFT、USN 监听或启动应用的代码路径。即使以管理员身份运行也使用相同路径。

在 Windows 同版本编译器和宿主中可从 `dschat-native` 导入 `Fff` 和 `QuickSearch`。跨平台应用请将仅限 Windows 的导入放在平台专用入口中。

| 调用 | 行为 |
| --- | --- |
| `Fff.search(root, query)` | 原有项目搜索，返回最多 50 个相对路径，不枚举应用 |
| `QuickSearch.files(root, query)` | 复用同一个 FFF 工作区，交替合并普通匹配和中文文件名拼音匹配，去重后最多 50 个相对路径 |
| `QuickSearch.appsReady()` | 只读缓存状态，不触发扫描 |
| `QuickSearch.apps(query)` | 首次非空查询扫描开始菜单和桌面快捷方式，并加入系统工具。返回最多 50 个含 name 和 path 的对象，不执行结果 |

两个文件接口共享一个活动根目录和 FFF 的文件监听器。切换根目录会替换旧索引。拼音补充匹配会遍历内存中的文件名，适合显式查询。应用列表在进程内缓存至退出，安装新程序后需重启宿主才能刷新。没有全盘后台索引。
