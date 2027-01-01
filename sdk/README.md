# nsh-host

将 [Playground 依赖](../playground/package.json)里的 `@yuyi919/nsh-host` 地址放进应用的 `devDependencies`，提交锁文件。需要 Node.js 22.13+、curl 和 tar。Windows 自带的 bsdtar 可以解压上游 ZIP。首次准备需联网，之后复用本机缓存。无需全局安装 NSH、手填哈希、配置 PATH 或设置 GitHub 令牌。

在包含 `nsh.json` 的项目根目录执行。以下示例使用 pnpm，也可从 npm scripts 或 Vite+ 任务直接调用 `nsh-host`。

```sh
pnpm exec nsh-host doctor --json
pnpm exec nsh-host dev
pnpm exec nsh-host check
pnpm exec nsh-host test app
pnpm exec nsh-host build --release
pnpm exec nsh-host dev --target gpui
pnpm exec nsh-host package --target web
```

## 选择运行方式

| 需要 | 选择方式 |
| --- | --- |
| 默认桌面开发 | 本地优先下载当前平台的自定义 Native，按其清单选择上游编译器。Windows、Linux x64 有预构建 |
| 确保使用自定义 Native | 命令加 `--require-host` 或设置 `NSH_REQUIRE_HOST=1`。不支持的平台、需要本地 Rust 的应用或不匹配的后端会报错 |
| CI | 默认使用官方工具链。允许自动选择预构建时，给需要的步骤设置 `NSH_USE_PREBUILT=1`。必须使用 Native 时直接选严格模式 |
| 官方运行时 | `NSH_BACKEND=cli`。也可用 `NSH_BIN` 指定匹配 SDK 的官方 CLI。严格模式下 `NSH_BIN` 只替换编译器 |
| GPUI、Web | 使用上游 `--target gpui` 或 `--target web`。`NSH_BACKEND=gpui` 会给 dev、test、run 补目标。官方组件没有定制 Native 导出 |
| 本地构建 | `NSH_HOST_DIR` 指向完整解压目录。Native 需要 `native-modules.json`、`icons/lucide.ts` 和 `runtime/<系统>/`。Windows 0.11.1 需要 `tools/nsh-launch.exe`。本地 GPUI 还需配套 `bin/nsh[.exe]` |
| 开发中的 Native | 单次使用 `--ci` 跟随本仓 main，或加 `--ci=RUN_ID` 选定本仓构建。需要已登录的 gh，Unix 还需 unzip。禁止同时指定 `NSH_HOST_DIR` |
| 业务子进程 | 用 `NSH_HOST_PREPEND_PATH=packages/sidecar/dist` 把项目相对路径加到子进程 PATH 前面。进程授权和可执行文件名由项目决定 |

默认模式下，如果 `nsh.json` 声明本地 Rust、依赖需要 Rust 或 `nsh.lock` 无法证明可以使用预构建，SDK 交给官方 CLI 处理。明确选定的产物下载失败、摘要错误、版本不一致或已有同名依赖冲突时会停止。切换平台前用 `doctor --json` 查看实际 CLI、来源、版本、运行目录与模块，输出不含环境变量。

## 准备和输出

- `setup` 可以提前准备工具和编辑器声明。所有命令都会独立准备依赖。它不会修改父进程的 PATH，也不向其他 CI 步骤写入环境变量。
- 平台包由 `package.json#nshPlatforms` 记录 URL 和 SHA-256。上游工具由 [toolchains.json](lib/toolchains.json) 固定正式版摘要。仅在首次下载时校验归档，解压成功后才移入缓存。默认缓存在 `node_modules/.cache/nsh-host`，仅上游工具目录可由 `NSH_TOOLCHAIN_CACHE` 指定。损坏的缓存可关闭程序后删除重建。
- `test app` 使用上游测试发现，默认无窗口。要验证真实原生导入，必须使用支持该能力的运行时，例如在 Linux 桌面运行 `nsh-host test Native.test.tsx --target linux --require-host`。
- `bytecode` 生成并校验 `.nsh/out/ci-bundle/bundle.nshc`。`web` 先检查再打包，验证 HTML、JS 和 Wasm，输出扁平的 `dist/`。`web --no-jekyll` 另加 `.nojekyll`。需要其他输出布局时直接用上游 `build` 或 `package`。
- Windows Native 包附带 [nsh-launch](../launcher/src/main.rs)，以 Job Object 和 `CREATE_NO_WINDOW` 启动 CLI。CLI 结束、调用方退出或任务取消时回收子进程。

需要生成测试夹具或临时应用时，可以调用 [`@yuyi919/nsh-host/launcher`](lib/launcher.mjs) 的 `prepare`、`invoke` 和 `execute`。`prepare({ requireHost: true, verify: true })` 还会读取实际二进制的导出，适合原生冒烟验证。`invoke` 用于短时探测，`execute` 等待前台命令并返回退出码。仓内示例仅在[共享入口](../examples/launch.mjs)指定开发中的 SDK 源码与锁定的预构建，业务逻辑见 [Playground](../playground/run.mjs) 和 [Folio](../examples/bookmarks/run.mjs)。
