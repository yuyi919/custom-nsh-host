# Folio · 本地书签

用本机 Chrome、Edge 或 Chromium 存一份可断网阅读的网页。界面是 NSH 原生桌面应用，数据保存在本地。三阶段记录见 [架构决策与验收索引](DECISIONS.md)。

## 启动

安装 Rust 1.92+、平台 C 工具链、NSH 0.11.1 桌面 CLI 和一个兼容浏览器。Windows 使用 Visual Studio 的 C++ 桌面工作负载。首次构建需要获取 Cargo 依赖。

```sh
cd examples/bookmarks
cargo run --locked
```

启动器调用本机 `nsh run`，并在临时工程内只授权本次会话的回环端口和图片目录。开发时修改 TSX 后重启即可。只从 `ui/` 运行 NSH 没有本地服务。无需编译宿主、安装 npm 包或提供浏览器登录态。

- `NSH_BIN` 可指定 NSH 可执行文件的绝对路径。默认从 PATH 找 `nsh`。
- `BOOKMARK_BROWSER` 可指定浏览器可执行文件的绝对路径。Windows 也会查找常用安装位置，macOS 查找 Applications，Linux 查找 PATH。
- 浏览器只在新增归档时启动，使用全新临时配置。不要把需要登录才能访问的页面当作已登录的浏览器标签使用。

## 归档边界

输入完整的 HTTP(S) 地址，可写多个虚拟分类，如 `dev/rust/lmdb, design/ui`。每次归档独立选择隐藏图片、截图等待（0–60000 毫秒）或仅 HTML。等待从主页面加载完成后开始，默认为 0。普通归档包含 CDP 返回的 HTML 响应正文、当前 DOM、MHTML 和 WebP。HTTP 内容编码已由浏览器解码，响应正文不含传输头。仅 HTML 时保留前两项，不额外等待或采图。

隐藏图片通过样式保留页面布局，原始响应和 MHTML 可能仍携带图片，不能用来脱敏。登录墙、跨域框架、严格的页面样式策略和未加载的懒加载内容会影响结果。全页截图超过 16000 像素单边或 2400 万像素时等比缩放。任一 HTML 上限为 16 MiB，MHTML 上限为 64 MiB，清洗后的正文上限为 4 MiB。等待期间跨文档跳转会中止本次保存。

## 阅读和管理

左侧「分类目录」展开各级路径，点叶子阅读。一个书签可同时出现在多条路径下，按时间浏览时只出现一次。「归档信息」可调整分类、查看原件位置和确认删除。仅在最后一条引用移除后回收共享对象。

正文由 NSH 0.11.1 的 `TextView` 读取 Markdown，禁用外部图片和自动打开链接。每页最多 12000 个 Unicode 字符，超长代码块在分页处可能断开。「网页长图」使用原生 `Image` 按宽度显示本地 WebP，纵向滚动查看。「重新清洗」只读取已有文件。页面损坏时保留上次成功的正文。

全文搜索框支持标题、分类和正文。按回车或「搜索」提交，左侧显示前 200 条，点击「返回目录」退出检索。Tantivy 仅在内存建索引。中日韩文字按相邻两字匹配，也可单字查询，英文忽略大小写。输入按字词解析，不执行查询语法。设置 `BOOKMARK_TTL_SECONDS` 可调整无查询时释放检索资源的间隔，默认 120 秒，可设 1–3600 秒。

## 备份与隐私

数据目录位于 Windows 的 `%LOCALAPPDATA%\dev.baldron.bookmarks`、macOS 的 `~/Library/Application Support/dev.baldron.bookmarks`、Linux 的 `$XDG_DATA_HOME/dev.baldron.bookmarks`（默认 `~/.local/share/dev.baldron.bookmarks`）。个人存档未加密，仅保存自己有权归档的内容。

退出应用后整体复制目录。保留配套的 `library.id`、`library.sqlite` 及其 WAL、`pages/` 和 `images/`。遇到库身份不匹配时先恢复同一备份，禁止用空库覆盖旧目录。不要在浏览器直接打开不可信的原始归档。

## 开发验证

```sh
cargo test --locked
# 下列命令会启动真实浏览器，仅访问测试用回环页面
cargo test --locked --lib -- --include-ignored
cargo run --locked -- --test-ui
(cd ui && nsh check)
```

窗口测试需要真实桌面或带图形支持的隔离显示环境。测试专用库位于临时目录，不会写入个人书签库。
