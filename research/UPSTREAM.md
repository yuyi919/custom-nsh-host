# 上游对照与维护

终端、Haiku、VeloFiles 与 NSH 的更新见[上游增量核对](NATIVE-MODULES.md)。播放控制与系统媒体键另见 [Spotish 调研](SPOTISH.md)。下表保留已复制源码的来源及历史比较点。

每轮先从目标分支的依赖、锁文件和工作流确认实际构建内容，再对照发布资产与应用安装的 SDK，核实各平台运行时和模块来源。下表是历史核对基线。按本轮差异从[调研结论](README.md)选择需要复查的模块。先区分直接依赖、复制改写的源码和仅供阅读的项目。升级一项时保持其他基线不变，以便定位回归。

## 对照表

以下链接指向本次读过的源码快照。实际发布以仓库锁文件、构建提交和产物清单为准。

| 上游和基线 | 本仓关系 | 优先核对 |
| --- | --- | --- |
| [longbridge/nsh · v0.11.1](https://github.com/longbridge/nsh/tree/9b9260cd8ce04e797729e424c6188f79715bce85) | [prepare.py](../prepare.py) 校验提交并修改生成目录 | nsh-cli 的 own_sets、runtime、rust_app；四个桌面入口的 registry；GPUI 工作区、字节码与运行时布局 |
| [dmtrKovalenko/fff · 0.12.1](https://github.com/dmtrKovalenko/fff/tree/a0ad633f6a2657752dab89b4819249a3115faaf6/crates/fff-core) | [native/Cargo.toml](../native/Cargo.toml) 精确锁定 fff-search | FilePicker、文件监听与取消、共享读锁、相对路径、溢出文件和删除标志 |
| [rusqlite · 0.44.0](https://github.com/rusqlite/rusqlite/tree/2bf39cdd95c32d5eb83dd98acda531ac9acbd1b4) | [SQLite 文档库](../native/src/storage/sqlite.rs) | bundled SQLite、FTS5、中文短语、BM25 权重和日志文件检查 |
| [heed · 0.23.1](https://github.com/meilisearch/heed/tree/342b29c6559baaff0230338b76869959ea091abf/heed) | [应用键值](../native/src/storage/kv.rs)和向量快照 | 对照 fff 的 heed 版本，核实 LMDB 只链接一次，检查关闭、重开与许可证 |
| [hannoy · 0.3.0](https://github.com/nnethercott/hannoy/tree/7d26c3c6a5f0a2c87c7f636484b1fdf9c3717a87) | [HNSW 及候选过滤](../native/src/storage/vectors.rs) | 检查候选阈值、余弦距离、取消与写事务，分别覆盖线性和图检索路径 |
| [roaring · 0.11.5](https://github.com/RoaringBitmap/roaring-rs/tree/0ce3fc8b55b193ce220253bfbc0c3e09bd171375/roaring) | [SDR 原生引用](../native/src/storage/sdr.rs)和倒排表 | 确认位图类型与 hannoy 兼容，验证空集、重复位和维度约束 |
| [native-shell/nsh-icon · 0.2.5](https://github.com/native-shell/nsh-icon/tree/e546129b6306c8b526b4b24d0364ed604eb6fad3) | 编译 nsh-icon，提取同版本 Lucide 的 TS 导出与两份许可证 | src/tsx.rs、sets/lucide 的 nsh.json、原生注册、tsx/index.ts、crate 发布内容和校验值 |
| [shixiaozhong/VeloFiles](https://github.com/shixiaozhong/VeloFiles/tree/ee527aaa246f99d773057d28cfbda32c8eba0fc8/ext) | [quick-search](../quick-search/README.md) 复制改写自这个历史快照，MIT。其余五类功能在 [FileTools](../native/src/files) 独立实现 | apps.rs、matcher.rs、pinyin_util.rs；另读 index.rs、lib.rs 判断初始化和权限变化 |
| [minifish-org/nsh-ghostty](https://github.com/minifish-org/nsh-ghostty/tree/43afd626f96de9f6bbfafe535898d2a0908afdac) | Rust 终端参考 | Cargo.toml、字节流、剪贴板约定、外部构建工具 |
| [richerfu/nsh-ghostty · 0.10.0](https://github.com/richerfu/nsh-ghostty/tree/1492f0ec0e0b9571fed60edb29b1f0e62c175d9f) | [本地适配](../backlog/decisions/decision-5%20-%20在-NSH-0.11.1-上复用-Ghostty-的已发布源码.md)两项 NSH 依赖，保留发行包内的 Rust 源码 | native/src、TSX 导出、gpu 和 pty 特性、NOTICE |
| [zsakvo/haiku](https://github.com/zsakvo/haiku/tree/2614c26c205f6ec45007bfa0fd05b1d7ee903c72/native) | 播放架构参考 | native/Cargo.toml、haiku-audio 的 player.rs 和 playback.rs，解码与设备错误如何分层 |
| [huacnlee/spotish · 0.1.11](https://github.com/huacnlee/spotish/tree/82c873818b560d1eacc6776d6e1281a18f5450f5) | [通用播放器交互与系统媒体控制参考](SPOTISH.md)，Apache-2.0，仅调研 | 播放状态与命令同步、托盘生命周期、媒体键注册和释放。核对 NSH 版本及各系统限制 |

## 如何比较两个上游版本

在宿主仓库之外准备参考副本。以下 Bash 示例读取 VeloFiles 默认分支，实际合入时记录解析出的完整提交。参考仓库已有本地修改时，使用独立副本或 git show，避免覆盖工作区。

```bash
git clone --filter=blob:none https://github.com/shixiaozhong/VeloFiles.git ../VeloFiles-review
cd ../VeloFiles-review
git fetch origin --tags
base=ee527aaa246f99d773057d28cfbda32c8eba0fc8
candidate=$(git rev-parse origin/HEAD)
git log --oneline "$base..$candidate" -- ext/quick-search
git diff --stat "$base" "$candidate" -- ext/quick-search LICENSE
git diff "$base" "$candidate" -- ext/quick-search/src/{apps,matcher,pinyin_util,index,lib}.rs
```

对 NSH 选择明确的发行标签，用 `git rev-parse 'v0.11.1^{commit}'` 解析提交。对 crates.io 包，先下载目标版本的 .crate，核对发布索引 checksum，再查看包内 .cargo_vcs_info.json 的 git.sha1 和 path_in_vcs。以实际发布内容复查生成文件，Git 工作树可能缺少这些文件。不要只看默认分支的最新 README。

### 复算依赖规模

以下复算针对历史提交。当前版本以 [NSH 固定版本](../ci/upstream.py)、[上游对照](NATIVE-MODULES.md)和 Cargo 锁文件为准。在历史快照下执行以下函数，参数为 Cargo.toml 路径。VeloFiles 的六个模块和 minifish-org 使用随仓库提交的锁文件。richerfu 此次解析到 nsh-core 0.7.2；若检出后没有 Cargo.lock，先在临时副本执行 cargo generate-lockfile 并保存生成文件，后续解析可能浮动。

```bash
set -o pipefail
count_windows_packages() {
  local manifest="$1"
  shift
  cargo tree --locked --manifest-path "$manifest" --target x86_64-pc-windows-msvc \
    --edges normal,build --prefix none "$@" |
    awk '{print $1, $2}' | LC_ALL=C sort -u | wc -l
}
# 在 VeloFiles 仓库根目录
for name in git os-shell disk-tree quick-search explorer-fs file-preview; do
  printf '%s ' "$name"
  count_windows_packages "ext/$name/Cargo.toml"
done
# 在各个 nsh-ghostty 仓库根目录分别运行第一行，第二行只用于 richerfu
# count_windows_packages Cargo.toml
# count_windows_packages Cargo.toml --no-default-features
```

### 移植 quick-search 修复

1. 对照上游旧版与新版，再对照旧版与本仓适配，区分上游修复和本仓有意删减的能力。应用枚举来自 apps.rs，评分来自 matcher.rs，拼音转换来自 pinyin_util.rs。缓存、异步桥接和排名融合分别维护在 [quick-search/src/lib.rs](../quick-search/src/lib.rs) 和 [native/src/quick.rs](../native/src/quick.rs)。
2. 按函数移植修复，保留 MIT 许可。不要覆盖整个 src 或恢复上游 registry、服务二进制、服务探测、提权、应用启动和全盘扫描。检查状态读取和空查询不会创建缓存，文件搜索不会枚举应用。
3. Windows 上用普通账户测试首次应用查询和重复查询、中文首字母与全拼、重复命中、删除文件、切换工作区和超过 50 项的截断。确认没有 UAC、服务启动或新建全盘监听。旧版 Fff.search 也应单独回归。
4. 同步修改本页和 [quick-search 来源说明](../quick-search/README.md) 的基线。记录移植的上游提交、保留的差异和未验证平台。

## 宿主升级和验证顺序

1. 在干净的宿主工作树升级。先保存已有 nsh/ 的人工修改，使用新工作树重新生成。只改生成目录会丢失修改。[prepare.py](../prepare.py) 对已有目录只校验 HEAD，且每次执行都会从 locks/ 恢复两个工作区的锁文件。
2. 在 [SDK 版本清单](../sdk/lib/toolchains.json) 更新当前版本、各平台官方 CLI、Web 和 GPUI 的归档摘要，在 [ci/upstream.py](../ci/upstream.py) 固定对应的 `NSH_REV`。核对 [prepare.py](../prepare.py) 的注册入口、[SDK 版本配对](../sdk/lib/toolchain.mjs)和旧预发布的可用性。0.11.1 已移除 macOS 原有的可选 Icon 注册分支，五个入口都应只注册一次。确认 Ghostty 能否直接支持目标版本。若仍需本地适配，核对上游校验值和两项依赖，确认三个工作区都只解析到同源的核心和组件库。更新图标时同步两份版本、两份校验和、许可证与 TS 路径。更新 FFF 时检查 native 对文件列表和监听器的假设。
3. 从仓库根目录运行以下检查。仅在有意改变依赖时执行中间的锁文件刷新步骤，先保存结果再重新执行 prepare.py。

```bash
python prepare.py
git -C nsh diff --stat
# 仅依赖升级时执行
for manifest in native quick-search nsh nsh/crates/gpui; do
  cargo metadata --manifest-path "$manifest/Cargo.toml" --format-version 1 >/dev/null
done
cp nsh/Cargo.lock locks/desktop.lock
cp nsh/crates/gpui/Cargo.lock locks/gpui.lock
git diff -- native/Cargo.lock quick-search/Cargo.lock locks/
```

```bash
cargo test --locked --manifest-path quick-search/Cargo.toml
cargo test --locked --manifest-path native/Cargo.toml
cargo test --locked --manifest-path native/Cargo.toml --no-default-features
cargo tree --locked --manifest-path native/Cargo.toml --target x86_64-pc-windows-msvc --depth 1
cargo tree --locked --manifest-path native/Cargo.toml --target x86_64-unknown-linux-gnu --depth 1
```

4. 先同步[仓库首页](../README.md)的版本与启动说明，`build.py` 会把它打包进每个归档。在真实目标机运行 [build.py](../build.py)。例如 Windows x64 上依次执行 `python build.py cli windows-x64` 和 `python build.py native windows-x64`。按需要替换后端。检查 TSX 导入、Native 窗口、GPUI 窗口、图标可见性、sidecar、打包文件及许可。Linux 上解析 Windows 依赖树只能核对条件依赖，不能验证 Windows 编译。
5. 对照 [hosts.yml](../.github/workflows/hosts.yml) 选择最低成本的验证。文档改动可在普通工作分支本地检查。只测 Windows Native 时按 [README](../README.md#开发构建) 手动选择一项。原生声明变化时，可通过 build_targets 选择同平台的 CLI 和宿主。参考[手动预发布](../README.md#手动预发布)，用 publish_targets 挑选子集，也能按原运行编号复用产物。推送 v 开头的标签将触发正式发布，不能用作试跑。
6. SDK 分发前分别记录发布工作流与 Native 构建提交，逐平台核对 SDK 的 nshPlatforms、校验值和模块清单。用已打包的 `nsh-host` 执行 `doctor --json`，测试自动准备后的裸导入、类型检查和桌面调用。验证 Windows 平台包内的 `tools/nsh-launch.exe` 和无 Cargo 浏览模式。手动配对时核验同提交的定制 CLI 和宿主、SHA256SUMS、平台及后端。当前 SDK 使用公开下载，不读取 `NSH_HOST_TOKEN`。若通过[复合 Action](../action.yml)读取私有发布，需允许消费仓库访问 Action，并通过其 `token` 输入提供具备 Contents 读取权限的凭据。
7. 在应用仓库核对锁定的 SDK、官方 CLI 回退、Web、GPUI、字节码、应用任务和开发文档。若试验定制宿主，在独立分支同时测纯 TSX 应用和有本地 Rust 依赖的应用。发现注册表错配时，SDK 路径先恢复已验证的 SDK 依赖和锁文件，手动配对路径再检查定制 CLI 与宿主是否来自同一提交，保留应用清单和锁文件以便复现。

每次升级在调研记录中追加一行，写明上游旧提交与新提交、宿主提交、平台、构建配置、缓存条件、计时边界、测试链接和剩余风险。记录可下载版本时另列标签与资产，避免把分支能力误写成已发布能力。

## 终端、音频与文件的回归检查

- Linux 与 Windows 维护者使用 Zig 0.17.0、NSH 0.11.1 和[构建工作流](../.github/workflows/hosts.yml)对应的系统库。应用使用者只需选择预构建的 Native。复查 [crate 许可证收集](../ci/notices.py)、`GHOSTTY.lock`、终端 NOTICE、Symphonia 的 MPL 和源码清单。
- 先运行 `python3 -m unittest discover -s ci` 和 `node --test sdk/test/*.test.mjs playground/ci.test.mjs`。按上文运行锁定依赖的 Rust 测试。真实窗口检查用 `node playground test --ci=RUN_ID`。测试目标和先决条件见 [Playground](../playground/README.md)。
- 在 Windows 验证 QuickSearch 懒加载、ConPTY 初始光标握手、退出时尾部文字和后台线程回收。没有默认音频设备的托管机器只验证缺少端点时的明确错误。在有扬声器的机器上设 `PLAYGROUND_REQUIRE_AUDIO=1`，分别听测本地、网络、循环和切换。
- 在 Linux 用打包完成的 `dist/dschat-native-linux-x64.tar.gz` 运行 `python3 ci/smoke_playground.py`。它校验官方 CLI，启动临时 PulseAudio 空输出，以 FFmpeg 生成测试素材，并在 Xvfb 运行窗口。需要 OpenSSL、ALSA 的 PulseAudio 插件、`pactl` 和 `parec`。只在独立测试声卡中运行回录测试。检查日志中的 `Captured … frames` 与 `Virtual audio captured` 两项。
- 文件测试以临时目录和应用数据目录为目标。核对 Git 不可用、权限拒绝、链接、超大目录、摘要不符、重名导出、损坏 ZIP 和缩略图加载。发布前核对 `native-modules.json` 里类名和方法完整，避免同名旧类只提供基础播放。

## 长期待办

- [ ] 每次升级 [NSH](https://github.com/longbridge/nsh) 时，复查官方 CLI 能否直接读取第三方预构建宿主的模块描述、类型和图标资源。重点跟踪 `own_sets`、`ui_sets`、`rust_app`、bundler 的模块解析及 `nsh check`。旧版的 `runtime_nshm` 和 `--describe-nshm` 在 0.11.1 CLI 中已移除。保留 SDK 的 `setup`，直到 Windows 和 Linux 用官方 CLI 均能直接导入 `baldron-nsh-native`、`nsh-icon` 与 `nsh-icon-lucide`，并在不生成本地 Rust 宿主、不写入应用的 `node_modules` 模块入口的情况下通过类型检查和真实桌面调用。验证 Windows 的 QuickSearch 不会在导入时建立索引，确认本地 Rust 依赖仍可独立构建后，再评估是否移除适配代码。
