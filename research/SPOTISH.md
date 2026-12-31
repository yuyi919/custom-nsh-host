# 从 Spotish 看通用播放器

**先让音频页和托盘控制同一个播放器。** 用户播放本地文件后切到其他页面，从托盘暂停。回到音频页时，用户应能看到原曲目，从刚才暂停的位置继续播放。整个过程无需浏览器或音乐服务账户。

2026-12-31 · TASK-18 · 源码调研。对照 [Spotish 0.1.11 · 82c8738](https://github.com/huacnlee/spotish/tree/82c873818b560d1eacc6776d6e1281a18f5450f5) 与 [custom-nsh-host · 459c3e6](https://github.com/yuyi919/custom-nsh-host/tree/459c3e64080f1750546ed81bcc86deac5524778b)。本次未运行 Spotish、登录 Spotify 或播放在线内容。

| 后续工作 | 优先级 | 范围 |
| --- | --- | --- |
| [TASK-19](../backlog/tasks/task-19%20-%20让通用播放器在页面与托盘间共用播放状态和控制.md) 通用播放器 | **High** | 先用本地文件和顺序流验证音频页与托盘共用状态和命令。系统媒体键和迷你视图留作后续候选 |
| [TASK-20](../backlog/tasks/task-20%20-%20评估-Spotify-官方播放集成的可行性.md) Spotify 专属评估 | **Low，最低** | 保留现有官方链接入口。后续再评估官方播放和设备控制的适用条件，通用播放器无需等待这一项 |

## 当前宿主还缺什么

[Haiku 的音频实现](NATIVE-MODULES.md#从历史基线到当时的快照)可供对照解码和输出。[本仓的 AudioDeck](../native/src/audio/mod.rs) 已支持本地文件、流式播放、循环、预载切换和混音。播放时钟、采样帧和后台初始化的依据分别见 [decision-2](../backlog/decisions/decision-2%20-%20音频由同一个输出时钟驱动本地和网络播放.md)、[decision-4](../backlog/decisions/decision-4%20-%20按解码采样帧执行循环和双轨等功率切换.md)、[decision-6](../backlog/decisions/decision-6%20-%20耗时启动放入有界工作线程，交互控制保留同步语义.md)。

[Playground](../playground/App.tsx) 首次打开音频页后保留该组件。[音频页](../playground/src/Audio.tsx) 持有 `AudioDeck`，读取 `status()` 并处理播放命令。[托盘](../playground/src/Tray.ts) 只提供「显示窗口」和「退出」。关窗续播已有[验证记录](PLAYBACK-AND-TRAY.md)，从托盘控制同一播放器仍待实现。

## 最值得参考的分工

[Spotish 应用入口](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/App.tsx#L50-L122) 将同一组播放状态和操作交给托盘、应用菜单和系统媒体控件。下表右列是后续设计建议，具体接口留到开工时结合宿主版本确认。

| 源码入口 | Spotish 的做法 | 对本仓的启发 |
| --- | --- | --- |
| [Backend](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/backend/types.ts#L215-L259) 与 [后端选择](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/state/engine.ts#L43-L62) | 界面从同一接口取得状态并发送命令，桌面引擎和演示数据各有实现 | 抽取播放状态与命令即可。曲库、账户和推荐留给具体应用。测试时可以用离线演示后端模拟延迟和失败 |
| [播放状态](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/state/player.ts#L1-L18) 与 [播放命令](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/state/player.ts#L253-L281) | 在两次状态报告间推算进度，先反馈操作，再依据后端结果校正 | 以当前音源的实测状态为准。暂停、缓冲时不推进进度，换源后忽略旧请求的迟到结果。分别处理播放和暂停，避免重复命令反向切换 |
| [桌面托盘](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/platform/desktop.ts#L153-L203) | 托盘跟随曲名和播放状态显示菜单，恢复窗口与退出分开 | 沿用 [decision-9](../backlog/decisions/decision-9%20-%20保持音频会话并按桌面托盘能力处理窗口关闭.md) 的关窗策略，确保用户能找回窗口。优先显示曲名和暂停或继续，只有队列支持切歌时才提供上下曲。现有的快进、快退只调整曲内位置，每次 5 秒 |
| [系统媒体控制](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/platform/media.ts#L82-L129) | 曲目信息变化时更新元数据，播放、暂停或进度明显跳变时同步位置，系统命令回到同一播放器 | 避免每次刷新进度都向系统发布元数据。`AudioStatus` 以秒计，Spotish 的 `positionMs` 以毫秒计。转换时保留未知时长和 `seekable` 的含义 |
| [迷你播放器](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/src/workspace/mini.tsx#L1-L13) 与 [电平表](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/ext/spotish-native/src/audio.rs#L1-L4) | 小窗口聚焦当前曲目与控制，电平和频谱服务于可视化 | 迷你视图可以共享同一播放会话。现有 `peak` 只表示峰值，频谱分析另行评估 |

### 系统媒体键的兼容性

Spotish 通过 [Rust MediaControls](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/ext/spotish-native/src/media.rs#L1-L20) 连接系统，使用 [souvlaki 0.9](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/ext/spotish-native/Cargo.toml#L34-L39)。该模块接收元数据和播放状态，把系统命令交还给应用，可以独立于 Spotify 引擎研究。[本仓原生模块](../native/src/lib.rs)尚未注册这个类。

- **Windows** 使用 SMTC。上游需要进程自己的顶层窗口句柄。先验证窗口创建后注册、关窗隐藏后响应按键、恢复时不重复注册。
- **Linux** 使用 MPRIS 和会话 D-Bus。分别检查服务名冲突、缺少会话总线和没有托盘面板的环境。媒体键与托盘可用性应分开判断。
- **macOS** 通过 Now Playing 和应用事件循环接收控制。需要在实际桌面验证控制中心、媒体键与退出清理。

[上游清单](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/ext/spotish-native/Cargo.toml#L1-L16) 使用 NSH 0.12.0，[本仓基线](../ci/upstream.py) 为 0.11.1。后续先查目标分支的 CLI、锁文件、原生导出和官方桌面接口。本轮保留现有版本和依赖。

## 怎么验证通用部分

1. **没有账号和网络也能测。** 用 [Playground 本地测试音](../playground/README.md#播放文件和直链) 及回环地址上的限速流，分别验证可定位和不可定位来源。让模拟后端延迟回应或报告失败，期间连续暂停或切换音源，检查界面与托盘最终一致。
2. **真实桌面验证后台控制。** 播放后切页、关窗、从托盘暂停和继续。恢复原窗口时核对进度和活跃输出数量。没有可用托盘时仍可从任务栏返回。若接入媒体键，重复同一流程，检查一次按键只执行一次。
3. **验证退出和降级。** 没有媒体控件时窗口操作仍可用。显式退出应撤销系统监听、移除托盘并释放音频设备。分别报告模拟测试、真实桌面和音频设备的覆盖范围。

## Spotify 的边界与成本

Spotish 是非官方客户端。[上游说明](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/README.md#L80-L107) 描述了原生 NSH 界面与独立桌面浏览器的分工。实际播放由浏览器中的 Spotify 网页播放器承担。据作者说明，Windows 使用 Edge，Web、iOS 和 Android 使用演示数据。NSH 的 Windows WebView2 能否完整播放仍待验证。上游资料也未表明 `AudioDeck` 可以获得 Spotify 的音频流。

[作者的 Linux 内存测量](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/README.md#L144-L159) 覆盖 x86_64 机器上使用 Chromium 播放时的整个进程树。按共享内存比例分摊后，作者报告的 PSS 总计为 381 MB，Spotish 本体占 77 MB。多数开销来自浏览器。这组数字只适用于该测量环境。通用播放器应能单独启动。

网页版的交互细节可能随上游变化。[Spotish 维护说明](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/CONTRIBUTING.md#L150-L159) 也把相关改动列为维护点。本仓沿用 [decision-8](../backlog/decisions/decision-8%20-%20由-Spotify-官方客户端或浏览器接管用户发起的播放.md)，由用户主动打开官方链接，不把 Spotify 接入本地解码、混音或交叉渐隐。若以后评估新途径，从[官方能力与实测限制](PLAYBACK-AND-TRAY.md#spotify-的可行路径)和当时的开发者政策开始。

## 跟踪上游

按[上游对照步骤](UPSTREAM.md)比较固定提交和新版本。先看 `src/state/player.ts`、`src/platform/desktop.ts`、`src/platform/media.ts` 和 `ext/spotish-native/src/media.rs`，再核对依赖、版本与平台测试。Spotish 的网页播放器变化不应触发通用播放器升级。

本轮仅参考设计。若未来选用上游代码，应核对 [Apache-2.0 许可](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/LICENSE-APACHE)和 [NOTICE](https://github.com/huacnlee/spotish/blob/82c873818b560d1eacc6776d6e1281a18f5450f5/NOTICE.md)，保留适用的声明并标注修改。源码许可不授予音乐、封面或第三方服务的使用权。
