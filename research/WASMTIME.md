# 在 NSH 0.10 原生宿主对比 Wasmtime 和 Wasmi

两份原生宿主都能运行普通 MoonBit 模块。**Wasmtime 还支持同源 wasm-gc，代价是可执行文件增加约 8 MiB，首次编译耗时明显增加。** Linux 上从开始构造到验证首棵中文 AST，普通 wasm 的中位时间由 11.8 ms 增至 215.6 ms。复用同一实例后，9 例 AST 整组从 22.39 ms 降至 1.03 ms。偶尔调用的场景应关注首次加载时间，持续解析时可复用实例。

[Wasmi 基线](https://github.com/yuyi919/custom-nsh-host/actions/runs/52487849977) 为 `89f74a9`。后续 `0483d2f` 只改了说明和冒烟验证。Wasmtime [Windows 构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52491401586/job/162390313072)和 [Linux 构建](https://github.com/yuyi919/custom-nsh-host/actions/runs/52493988257)均为 `8059611`。两套宿主都沿用 NSH 0.10.0 和相同的 [SDK 入口](../sdk/lib/wasm.mjs)。

实验完成后，主分支在 [75bcd33](https://github.com/yuyi919/custom-nsh-host/commit/75bcd3347771b1600877adc574955681c06433cd) 合入 Wasmtime。这次合并没有发布 SDK 或修改 Baldron OS。选择宿主时请核对[实际导出与版本](../README.md#wasm-实验接口)。

## 原生宿主与 FFI

- [原生类](../native/src/wasm.rs) 只加载无导入的核心 Wasm 二进制。Wasmtime 51.0.2 仅显式选择 `runtime`、`cranelift` 和 `gc-copying`，支持 SIMD、函数引用和 GC。没有链接 WASI、组件模型、并行编译或磁盘缓存，关闭了多内存和 memory64。每进程惰性初始化一个 Engine，每次构造重新验证和编译，Store 和内存各自独立。Wasmi 2.0.6 基线使用 portable-dispatch 和 SIMD，每次构造新引擎，默认首次调用才翻译对应函数。
- SDK 通过 `nativeModule("baldron-nsh-native").WasmInstance` 传递 i32、f32、f64 和字节副本。GC 引用只在模块内部使用。原生限制为 8 MiB 模块和单次拷贝、一个 64 MiB 线性内存、一张 65,536 项表。Wasmtime 的 GC 堆另限 64 MiB。每个启动函数和每次调用分别配给 500 万 fuel。Wasmtime 的 JIT 编译不受此限制，Wasmi 的延迟翻译可能消耗调用预算，两套计数与耗时均无固定换算关系。此接口同步执行，只适合可信模块。进程内 JIT 还需运行环境允许分配可执行内存。
- [同一 MoonBit 解析器](wasm/ast/parse.mbt) 用 0.1.20261218 编成普通 wasm（25,035 B）和 wasm-gc（30,727 B）。编译结果与[上一轮](WASM.md)逐字节一致。输入是 UTF-8，`prepare()` 返回 65,536，`parse(n)` 将 JSON 放在 131,072 并返回长度。JS 读出副本再调用 `JSON.parse`。这两个偏移和缓冲区是样本私有约定。

| 实测环境 | 计数器 | XXH32 | 普通 MoonBit | MoonBit GC |
| --- | ---: | ---: | ---: | ---: |
| Linux x64，Wasmi 2.0.6 | 通过 | 4/4 | 270/270 | 加载时拒绝 |
| Linux x64，Wasmtime 51.0.2 | 通过 | 4/4 | 270/270 | 270/270 |
| Windows x64，Wasmtime 51.0.2 | 通过 | 未测 | 270/270 | 270/270 |
| Chromium 156.0.8078.79，Web | 上轮通过 | 4/4 | 270/270 | 270/270 |

Linux 和 Windows 每个平台的 `native-modules.json` 都与对应 Wasmi 版逐字节相同。Linux 实际运行两个宿主的 `--describe-custom-nsh`，输出的注册表也一致。Linux 额外完成 18 项 TSX 检查，覆盖数值、内存增长与上限、导入限制、GC 引用、启动和调用燃料耗尽及恢复等。浏览器用本轮打包的 SDK 复测了 XXH32 和两种 AST。

[Windows 窗口验证](https://github.com/yuyi919/custom-nsh-host/actions/runs/52497218764) 使用官方 NSH 0.10.0 x64 CLI 和已构建的 Native，校验 CLI、归档、可执行文件和两份 MoonBit 样本的 SHA-256。首次测试暴露 Python 在 Windows 找不到 npm 的问题，修正为 `npm.cmd` 后，打包 SDK、计数器、两种 AST、拒绝直接传出 GC 引用和耗尽燃料后重新调用均通过。`3a892db` 已移除临时验证入口，工作流恢复原样。

## 宿主体积与构建

比较去符号的完整 Native 可执行文件与随附声明和资源的 tar.gz。按 1 MiB = 1,048,576 B 计算。

| 平台 | 内容 | Wasmi | Wasmtime | 增量 |
| --- | --- | ---: | ---: | ---: |
| Windows x64 | 可执行文件 | 82.33 MiB | 90.43 MiB | +8.10 MiB（9.84%） |
| Windows x64 | tar.gz | 28.97 MiB | 31.55 MiB | +2.58 MiB（8.91%） |
| Linux x64 | 可执行文件 | 76.73 MiB | 84.79 MiB | +8.06 MiB（10.50%） |
| Linux x64 | tar.gz | 29.20 MiB | 31.95 MiB | +2.75 MiB（9.42%） |

| 构建任务 | 整个 job | Windows 测试 | build.py | Rust 缓存恢复 | sccache 命中 / 未命中 |
| --- | ---: | ---: | ---: | --- | ---: |
| Windows，Wasmi | 692 s | 109 s | 468 s | 无 | 656 / 47 |
| Windows，Wasmtime | 1,892 s | 608 s | 1,106 s | 无 | 0 / 770 |
| Linux，Wasmi | 128 s | — | 43 s | 有 | 12 / 6 |
| Linux，Wasmtime | 683 s | — | 600 s | 无 | 110 / 641 |

Windows 测试步骤含依赖编译。Wasmtime 在 Windows 上通过 quick-search 3 项、原生模块 release 8 项，其中 6 项覆盖 Wasm。sccache 取首组统计，缓存情况和执行机器有差异，不能直接用 CI 耗时差估计引擎增量。原双平台运行 `52491401586` 中 Windows 任务成功，Linux 安装系统依赖时停滞，之后取消了这项冗余任务。因此整轮显示取消。表中 Linux 的 Wasmtime 数据来自同一提交成功的单平台运行 `52493988257`。

### 同机单独构建引擎

[复测脚本](wasm/engine_cost.py) 沿用两个提交各自的 feature 组合与锁定版本，分别生成只重新导出对应引擎的最小 Rust 库。两轮结果如下。

| 引擎 | Linux 普通依赖与构建依赖总数 | 空目录第一次 | 另一个空目录 | 各自无改动复跑 |
| --- | ---: | ---: | ---: | ---: |
| Wasmi | 8 | 46.48 s | 44.64 s | 0.070、0.038 s |
| Wasmtime | 82 | 262.75 s | 237.30 s | 0.358、0.252 s |

两轮 Wasmtime 构建耗时分别为 Wasmi 的 5.65 倍与 5.32 倍。机器和配置相同，Rust 1.100.1 stable，Linux x64，release，2 jobs，LTO 关闭，16 份代码生成单元，strip symbols。使用内存文件系统，依赖源码预取，计时范围为离线 cargo build。依赖按包名和版本去重，含引擎自身。此测量不含完整宿主编译、可执行文件链接或打包，宿主中已有的通用依赖会复用。

## Linux 运行时

同一台 x86-64 Linux 虚拟机，Intel Xeon Platinum 8573C，4 核 CPU 配额，16 GiB 内存上限。官方 NSH CLI 0.10.0，GTK4、Xvfb、D-Bus 和 Cairo。比较同一份 TSX、同一份字节码输入和两组 Actions 产出的 Native 二进制。

### 模块构造与复用

| 构造时间 | Wasmi | Wasmtime |
| --- | ---: | ---: |
| 普通 wasm，进程首次构造 | 1.770 ms | 215.058 ms |
| 普通 wasm，首次构造至中文 AST 校验通过 | 11.787 ms | 215.589 ms |
| 普通 wasm，同进程重建 | 0.632 ms | 202.485 ms |
| wasm-gc，同进程重建 | 不支持 | 353.457 ms |
| XXH32，同进程重建 | 0.039 ms | 15.117 ms |

| 复用同一实例 | Wasmi | Wasmtime |
| --- | ---: | ---: |
| 普通 wasm，9 例 AST 全流程 | 22.388 ms | 1.025 ms |
| wasm-gc，9 例 AST 全流程 | 不支持 | 0.711 ms |
| 普通 wasm，驻留输入解析一次 | 7.569 ms | 0.202 ms |
| wasm-gc，驻留输入解析一次 | 不支持 | 0.273 ms |
| XXH32，分块写入完整输入 | 4.914 ms | 0.318 ms |
| XXH32，复用已写入的重复片段 | 4.954 ms | 0.173 ms |
| XXH32，单次标量取址 | 1.848 µs | 2.792 µs |

Wasmtime 运行普通 wasm，复用实例后的 AST 整组吞吐约为 Wasmi 的 21.8 倍，完整写入的 XXH32 约为 15.5 倍。极短的取址调用耗时反而增加约 0.94 µs。两种引擎的首棵普通 AST 总时间范围分别为 7.2–13.5 ms 与 184.3–276.9 ms。

[模块脚本](wasm/bench.py) 将本地 SDK 打包并解压到临时目录，先执行 `nsh check`，再用 `nsh test --target linux --release` 运行[相同 TSX](wasm/App.tsx)。每种宿主先运行一个预热进程，随后交替先后顺序运行 8 轮。计时使用窗口内的 `performance.now()`，不含 CLI、进程启动和 TS 数据生成。

- 每进程先构造普通 MoonBit 实例，首次包含引擎初始化。随后对同一模块再构造 5 次，计时包含 SDK、传入字节、编译和实例化，释放在计时外。重建时间取 40 次的中位数。为纳入 Wasmi 的延迟翻译，另测从开始构造到第一棵中文 AST 核对完毕的总时间。XXH32 和 GC 在同一进程稍后加载。
- 复用第一个实例，每项先预热一次，再计算每进程的平均时间，表中报告 8 个平均值的中位数。一组 AST 含 9 项，重复 30 轮，包含 UTF-8 编解码、读写、解析、JSON 反序列化和整树比对。驻留输入为 2,048 个 ASCII 字节，连续 60 次 `parse`，包含桥调用、模块内部 JSON 编码与返回长度校验。
- XXH32 对 122,880 个已编码字节按 4,093 字节分块，重复 60 次，计入每次初始化、写入、更新、读回及校验。另用相同逻辑输入，将 15 字节短语的 273 个副本放在模块内，重复更新 30 次 4,095 字节加一次 30 字节。每轮仅补写上次摘要覆盖的 8 字节，验证输出不变。另连续调用 3,000 次 `Hash_GetBuffer` 观察极短的标量调用开销。各组都通过 SDK，不能由这些数字推算纯引擎指令吞吐。

### 进程启动和内存

| 进程与场景 | P50 | P95 | RSS 中位数 | PSS 中位数 |
| --- | ---: | ---: | ---: | ---: |
| Wasmi，空窗口 | 253.09 ms | 349.84 ms | 96.23 MiB | 84.33 MiB |
| Wasmtime，空窗口 | 270.61 ms | 498.69 ms | 100.39 MiB | 88.49 MiB |
| Wasmi，普通 AST | 281.79 ms | 428.50 ms | 100.35 MiB | 88.25 MiB |
| Wasmtime，普通 AST | 464.21 ms | 673.45 ms | 111.79 MiB | 99.68 MiB |
| Wasmtime，GC AST | 641.98 ms | 956.54 ms | 115.32 MiB | 103.21 MiB |

普通 AST 的 30 对进程中 Wasmtime 每轮都需要更长时间，同轮差的中位数为 +185.2 ms，四分位数为 +141.9 与 +244.0 ms。空窗口只有 17 对出现正差，四分位数为 −56.0 与 +91.1 ms。空窗口的差异受环境波动影响较大。各组采样时均未使用交换空间。

[进程脚本](wasm/launch_compare.py) 预先构建 release bundle，直接运行宿主。按空窗口脚本和完成一次中文表达式 AST 解析及断言两种场景，取创建进程到收到 JS 就绪日志的时间，不测首帧上屏。每组先预热两次，再以固定随机种子打乱组内次序，共 30 轮。P95 取升序第 29 个样本。在信号后约 150 ms 读取宿主进程 `/proc/PID/smaps_rollup`，500 ms 后再读一次模块输出以确认采样时实例仍存活。RSS 包含共享页，PSS 按共享比例折算。两者均为单进程快照，未测峰值。

### 能否复用编译结果

独立的 Python Wasmtime 51.0.0 小实验复用同一 Engine，关闭并行编译，每次建立新的 Store 和 Instance。预热 2 轮后交替测 20 对。普通 wasm 每次重新编译并构造的中位耗时为 122.77 ms，改为复用已编译 Module 后为 0.054 ms。包含中文 AST 校验时分别为 124.64 与 0.339 ms。GC 版含校验分别为 222.65 与 0.281 ms。并存的两个实例各自写入线性内存，互不影响。

首次加载仍然需要编译。该实验没有经过 NSH 或 SDK，绑定和版本也有差异。当前宿主只复用 Engine。若需要频繁新建隔离实例，可继续评估容量受限的进程内 Module 缓存和编译时的 UI 阻塞。

## 复现

以下脚本只用于本实验，不进入 SDK、应用依赖或宿主构建。需要 Linux 图形会话、官方 NSH CLI 0.10.0、Python 3.12、npm、MoonBit 0.1.20261218、两个已解压的 Native 产物。先把 `WASMI`、`WASMTIME` 设为两份解压目录下的 `runtime` 绝对路径。仓库根目录执行以下命令。

```sh
(cd research/wasm/ast && moon build --target wasm,wasm-gc --release)
mkdir -p target/bench
npm pack hash-wasm@4.13.0 --ignore-scripts --pack-destination target/bench
python3 ci/smoke_wasm.py linux --runtime "$WASMTIME"
python3 research/wasm/bench.py --wasmi "$WASMI" --wasmtime "$WASMTIME" \
  --hash-wasm target/bench/hash-wasm-4.13.0.tgz --jsonl target/bench/modules.jsonl
python3 research/wasm/launch_compare.py --wasmi "$WASMI" --wasmtime "$WASMTIME" \
  --jsonl target/bench/launch.jsonl
```

`bench.py` 从 npm 归档读取 XXH32 内嵌模块并检查 SHA-256，输出三个模块的摘要。MoonBit 和 npm 的生成物无需提交。要复测引擎依赖构建，在包含上述提交的完整仓库执行 `python3 research/wasm/engine_cost.py`。如已缓存全部 crate，可加 `--offline`。本机复测时将 `TMPDIR` 指向可执行的 tmpfs。不要同时运行编译和运行时计时。

**范围限制**　计时仅覆盖此 Linux 环境、这些小模块和固定输入。Windows 只验证了功能。未测 macOS、GPUI、定制 CLI、生产签名环境或对不可信模块的隔离能力。
