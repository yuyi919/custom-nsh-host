# Native 的线程分工与交互延迟

NSH 0.11.1 把 QuickJS、输入回调、响应式更新和布局放在引擎线程，平台主线程接收更新并操作原生视图。引擎线程被占用时，系统窗口可能仍可移动，应用自己的按钮和计时器却要等待。[上游架构](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/docs/dev/architecture.md)和[任务执行器](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-core/src/element/ambient.rs#L1941)是升级时的核对入口。

## 哪些工作放到后台

| 操作 | 后台工作 | 引擎线程保留的工作 |
| --- | --- | --- |
| [Wasm](../native/src/wasm.rs) | `WasmInstance.instantiate` 编译、创建实例和运行启动函数 | 传递字节、复用实例、调用导出、内存读写和释放 |
| [终端](../native/src/terminal.rs) | `LocalPty.open` 构造命令、打开 PTY、创建进程。读写和回收各有独立线程 | 校验授权和尺寸，收发有限大小的队列数据，更新网格与 Ghostty 画面 |
| [音频](../native/src/audio/mod.rs) | `playFileAsync`、`streamFileAsync`、`playUrlAsync` 按需打开设备。独立解码线程读取本地或网络数据，混音线程填充队列，设备回调只消费已准备的帧 | 授权、路径解析、确认当前请求、提交音源、查询状态、控制播放和显式停止 |
| [文件工具](../native/src/files/mod.rs) | 文件系统操作、Git、预览、归档和校验 | 提取授权范围，转换参数和结果 |
| [本地检索](LOCAL-SEARCH.md) | SQLite、heed、SDR 运算和向量读写共用 4 个后台名额。建图单独限 1 项，使用 2 个 Rayon 线程。KV 和向量引用在工作线程回收 | 复制输入与返回值，读取 SDR 的宽度和位数，发出取消请求 |
| [Fff](../native/src/lib.rs) 与 [Windows QuickSearch](../native/src/quick.rs) | 索引、匹配、枚举快捷方式。共用 Fff 索引的文件查询在后台串行访问 | 发起查询、接收结果和更新界面 |

`async fn` 提供 Promise，NSH 仍在引擎线程轮询任务。耗时的同步操作要显式交给 `blocking` 或已有的专用线程。Wasm、PTY、音频设备各有 2 个并发启动名额，文件任务有 6 个。[工作线程限制](../native/src/background.rs)在工作结束时归还名额，超额时返回 `busy`。这是进程内的并发数，已打开的会话、活跃解码器、搜索索引各有自己的生命周期。音频解码器最多同时运行 6 个。

[SDK](../sdk/lib/wasm.mjs) 和 [Playground](../playground/NATIVE.md) 逐项探测新入口。旧宿主仍可使用同步构造器与播放命令。Web 使用浏览器的 WebAssembly API。重计算的导出函数、大块内存复制、远程文件系统上的本地路径检查、设备显式关闭仍可能耗时。高频操作优先复用 Wasm 实例、PTY 和音频设备。

## 新增原生能力时

1. 先区分需要立即返回的状态、一次性启动、持续 I/O 和 CPU 密集工作。测量调用返回时间和整个操作时间，观察等待期间定时器是否前进。
2. 在引擎线程处理 VM 权限与实例借用。`System` 含有 VM 局部授权，尤其是拖入文件的许可。不要为移动路径检查而重建一个权限不同的 `System`。送入线程池的闭包只持有可跨线程传递的原生数据。
3. 给排队和缓存设置上限。播放、停止这类关乎顺序的请求可以用 [Later](https://github.com/longbridge/nsh/blob/9b9260cd8ce04e797729e424c6188f79715bce85/crates/nsh-core/src/element/system.rs#L529) 在 JS 发起时登记，再异步完成。结果回到引擎后核对请求是否仍有效，释放切页后才完成的实例。
4. 用真实宿主验证授权失败、用户快速重复操作、资源释放以及声明与运行时一致性。决策背景见 [ADR 6](../backlog/decisions/decision-6%20-%20耗时启动放入有界工作线程，交互控制保留同步语义.md)。

## 测量方法

基线为 [run 52672550119](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119)。在 Linux x64 Native 的独立窗口中运行 7 轮，使用 Xvfb 与 PulseAudio 虚拟设备。每轮依次实例化普通、GC、GC、普通四个 [MoonBit 解析器](wasm/ast/parse.mbt)，各执行两次 `报价 + 2 * (数量 - 3)` 并校验 JSON 结果。两种模块各有 14 次实例化，包含已初始化的 Wasmtime 引擎。其余操作各 7 次。文件树含 5 万余项，终端只检查授权 Shell 是否存活，播放使用合成 WAV。

围绕一次调用记录三个时间点，分别为调用前、得到返回值或 Promise 时、`await` 之后。同时记录 5 ms 定时器在等待期间触发的次数。对短于一个周期的操作，触发 0 次很正常。这里测的是引擎响应性，不能据此推算物理音频延迟、屏幕帧率或其他平台的启动速度。

```ts
async function measure<T>(operation: () => T | Promise<T>) {
  let ticks = 0;
  const timer = setInterval(() => { ticks++; }, 5);
  try {
    const start = performance.now();
    const pending = operation();
    const returned = performance.now() - start;
    const result = await pending;
    return { result, returned, elapsed: performance.now() - start, ticks };
  } finally {
    clearInterval(timer);
  }
}
```

基线中 5 万项目录分析和 Fff 首搜的总耗时中位数分别为 160 和 248 ms，期间计时器分别触发 32 和 45 次。复用实例解析的耗时中位数为普通 0.22 ms、GC 0.24 ms。音频状态查询为 0.065 ms。优先处理首次加载，热调用仍保留同步、顺序可见的 API。

## Linux x64 优化构建结果

使用同一版 NSH CLI 及上述方法，比较[旧构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52672550119)和[后台启动构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52685623819)。表中为中位数，时间单位为毫秒。「返回」仅计 JS 调用到获得返回值或 Promise 的时间。「完成」计到 `await` 恢复，音频以解码请求已提交为准。

| 操作 | 返回，旧 | 返回，新 | 完成，旧 | 完成，新 | 等待时的计时器次数，旧 → 新 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 普通 Wasm 加载 | 126.52 | 0.08 | 126.57 | 139.85 | 0 → 27.5 |
| WasmGC 加载 | 234.23 | 0.08 | 234.25 | 264.15 | 0 → 52.5 |
| 打开 PTY | 10.88 | 0.03 | 11.85 | 11.76 | 0 → 1 |
| 本地音频首播 | 16.12 | 0.26 | 16.14 | 12.72 | 0 → 2 |

两种 Wasm 的加载总时间在这两批样本中都有增加。后台执行让加载期间的输入和计时器能继续处理。新包中，普通和 GC 模块等待第一个 5 ms 计时器的中位数均为 5.14 ms，复用实例解析分别为 0.22 和 0.23 ms。

再用同一个新二进制做交替对照。在每个窗口内对每种模块依次使用旧 SDK、新 SDK、新 SDK、旧 SDK，7 个窗口每组各 14 次。普通 Wasm 同步与后台加载总耗时中位数为 127 和 124 ms，GC 为 237 和 225 ms。不同批次的总耗时差异方向发生了变化，不能由这些样本断言编译加速或变慢。仅替换二进制仍会让旧 SDK 调用同步构造器。要启用后台编译，需要更新 SDK 或直接使用 `WasmInstance.instantiate`。

### 混合负载下的输入响应

预先启动已授权的 Shell 和 0.4 秒循环的音频。在同一轮 JS 中发起两个 WasmGC 加载、5 万项目录分析和 Fff 首搜。用 10 ms 定时器在经过 25 ms 后的第一次回调中向 Shell 写入一行，轮询实际命令输出。旧版与新版分别跑 7 个独立窗口。下表均从发起组合操作时计时，最后一行统计每一轮中最长的计时器间隔。

| 里程碑 | 旧中位数 | 新中位数 |
| --- | ---: | ---: |
| 发出 Shell 输入 | 576 ms | 30 ms |
| 读到 Shell 输出 | 586 ms | 48 ms |
| 组合操作全部完成 | 877 ms | 448 ms |
| 最长计时器间隔 | 576 ms | 32 ms |

新包 7 轮均在第一个 WasmGC 实例就绪前收到 Shell 输出，两批样本的音频循环计数均在前进。多个后台任务仍会竞争 CPU。以上数据用于定位阻塞点，不设置跨平台耗时断言。另一次并发测试同时请求 8 个 GC 实例，2 个成功、6 个返回 `busy`，随后可重新创建。
