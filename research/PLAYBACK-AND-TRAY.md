# 桌面播放与窗口生命周期

TASK-14、TASK-16、TASK-17 的决策见 Backlog 的 decision-8 和 decision-9。NSH 基线为 0.11.1。更新时先复核官方约束和所选后端的实际行为。

## 通用播放器优先

当前的音频页负责播放，托盘只负责恢复窗口和退出。下一步优先让两个入口控制同一播放会话（TASK-19）。[Spotish 调研](SPOTISH.md)记录了可借鉴的状态同步、托盘菜单和系统媒体键设计。下文的关窗测试只覆盖已实现的行为。

## 托盘和退出

[NSH 桌面文档](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/website/modules/nsh-desktop.md)区分窗口关闭、隐藏、应用退出。`Tray.set` 把命令发给平台，返回值无法证明图标已显示。

- Windows Native 的 Shell_NotifyIconW 结果留在平台层。Linux 的 StatusNotifierItem 依赖桌面面板，GNOME 可能需要扩展。首次托盘交互前保留任务栏入口，点击图标或「显示窗口」后允许关窗隐藏。macOS 普通窗口还有 Dock 的重新唤起入口。
- GPUI 的 SetTray 命令当前没有实现。Linux GPUI 也可能不回报最小化，超时退出会导致错误停播。此时只发最小化请求，保留可访问的窗口和显式退出命令。
- 主窗口保留首次打开的音频页。切换标签或隐藏不释放设备。菜单退出、侧栏退出和卸载都能走到幂等清理。打包时启用单实例，用再次启动恢复焦点。开发模式不依靠单实例保活。

`nsh test Tray.test.tsx` 从 Playground 目录运行六种无界面组合，检查关闭、保留状态、重新唤起及退出。它模拟平台，无法证明真实系统托盘可用。实际 Native 验证还需在有面板的桌面播放本地测试音，分别通过菜单和图标恢复，确认进度继续推进，再从菜单退出。检查进程、图标和音频流均已消失。没有托盘的环境需确认最小化后能从任务栏恢复。

### Linux Native 复核记录

TASK-17 在隔离的 Xvfb 和 xfwm4 桌面启动 0.11.1 Native 宿主，用会话 D-Bus 上的测试面板读取真实 StatusNotifierItem 和菜单事件。面板可读到三档图标、「显示窗口」及「退出」。用本地测试音和 PulseAudio 虚拟输出验证以下行为。

- 触发托盘后关闭主窗口，在进度第 1 秒隐藏，选择菜单恢复时到第 4 秒。切到图标页再关闭，点击托盘图标恢复后回到音频页，进度达到第 9 秒。两次隐藏期间共 41 次采样，每次只有一条未暂停的输出流。
- 另起进程播放，点击标题栏关闭，再从托盘选择「退出」。退出码 0，托盘注册消失，音频流归零。
- 在没有 StatusNotifierWatcher 的新会话中先播放再第一次关窗。窗口管理器回报 Iconic，18 次采样均只有一条未暂停的流。通过窗口管理器恢复后，原窗口从第 1 秒推进到第 4 秒。

这是对 Linux 宿主和系统协议的测试，面板由脚本模拟。它不验证所有桌面环境、Windows 通知区域、macOS 菜单栏或无缝听感。

## Spotify 的可行路径

现有入口仅打开官方链接（TASK-16）。进一步集成的评估为最低优先级（TASK-20）。下表列出备选路径及其限制，通用播放器不依赖这些服务。

| 路径 | 必要条件与输出 |
| --- | --- |
| [官方内容链接](https://developer.spotify.com/documentation/web-api/concepts/spotify-uris-ids) | 用户点击后通过系统打开 Spotify 客户端或官方页面。登录、地区、订阅与播放均由 Spotify 处理 |
| [Spotify Connect 控制](https://developer.spotify.com/documentation/web-api/reference/start-a-users-playback) | 注册应用、[PKCE 授权](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow)、Premium 用户及可用设备。音频由目标设备播放。控制接口不提供 PCM |
| [官方 Embed](https://developer.spotify.com/documentation/embeds/tutorials/troubleshooting) | 在支持加密媒体的浏览器里评估。能力不足时可能只能播放不足 30 秒的试听片段 |
| [Web Playback SDK](https://developer.spotify.com/documentation/web-playback-sdk) | 在受支持的浏览器中创建本地播放器。NSH 的 QuickJS 没有浏览器媒体栈。各端 WebView 的能力仍需实测 |

在 Linux Native 0.11.1 和 WebKitGTK 6 的隔离环境里，使用禁止外网的本地页面确认 `window.isSecureContext` 为真、`MediaSource` 可用、`navigator.requestMediaKeySystemAccess` 缺失。结果仅代表该测试环境。它不能证明 Windows WebView2 的行为。未登录 Spotify，也未加载歌曲。

[Spotify 开发者政策](https://developer.spotify.com/policy)有内容展示、跨服务、混音和叠播限制。此入口只接收用户主动提交的链接，移除分享参数。不会给 `AudioDeck` 传 Spotify 页面、凭证或媒体。升级时重新核对官方政策生效版本、账户条件和浏览器支持。
