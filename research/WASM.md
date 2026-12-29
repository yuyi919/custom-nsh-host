# Wasmi 2.0.6 跨端实验

本文记录 `experiment/wasm-runtime` 的历史基线。当前实验分支已改用 Wasmtime，参见[宿主对照与复现](WASMTIME.md)。

要求同一份模块在 NSH Native 和 Web 运行时，使用普通 `wasm` 目标。模块内部可用 SIMD，导出接口仍用标量和线性内存。这版 Wasmi 不支持 WasmGC。若需要 GC，可以用同一份 MoonBit 源码构建两种产物，在确认浏览器支持后再选 GC 版。没有必要为了传递字符串或返回树形结构引入 GC 引擎。

## 实测范围

[宿主构建 52487849977](https://github.com/yuyi919/custom-nsh-host/actions/runs/52487849977) 对应 89f74a9。Linux x64 通过 NSH 0.10.0 的真实窗口和 SDK 跑 TSX，Web 使用同一应用打包后在 Chromium 156 中断言输出。Wasmtime 51.0.0 通过独立 Python 程序对照，没有链接进宿主。Windows x64 的 CI 验证 Rust 测试和构建，未运行下列 TSX 用例。

| 模块 | Linux Native，Wasmi 2.0.6 | Chromium | 独立 Wasmtime |
| --- | --- | --- | --- |
| 计数器，跨调用保持状态并检查读出的副本 | 41、42、42 | 41、42、42 | 未测 |
| hash-wasm 4.13.0 的 XXH32 | 4/4 | 4/4 | 未测 |
| MoonBit 普通 wasm | 270/270 | 270/270 | 270/270 |
| MoonBit wasm-gc | 加载时拒绝 GC 子类型 | 270/270 | 270/270 |

计数器见[可复现的 SDK 测试](../README.md#wasm-实验接口)。其余为临时实验，未引入 npm、MoonBit 或 Wasmtime 构建依赖。

- XXH32 从 npm 包的 xxhash32.umd.min.js 取内嵌模块，使用 Hash_GetBuffer、Hash_Init、Hash_Update、Hash_Final。种子为 0，按 4093 字节分块。空串、abc、`报价 + 2 * (数量 - 3)`、重复 8192 次的 `hello世界🌍`（122880 字节）分别得到 02cc5d05、32d153ff、8f8d8b9f、e463b09f，与系统 libxxhash 逐一核对。
- MoonBit 0.1.20261218 的同一解析器编译为两种 release 产物。每个实例重复 30 轮，每轮校验 9 棵完整 JSON 树或错误对象，涵盖中文、emoji、优先级、括号、左结合、2048 字符标识符与三种语法错误。独立 Wasmtime 每轮还对 GC 版主动执行回收。
- TSX 把 UTF-8 字节写入 prepare() 返回的输入区，调用 parse(字节数)，从约定的输出区读取返回长度，解码后执行 JSON.parse。比如上述中文表达式的根为加法，右子树为乘法，其右侧才是括号中的减法。对象留在模块内部，跨边界只传数字和字节。没有测试宿主回调、直接交换 GC 引用或 WASI。
- 解析器缓存一次 String.code_units() 后，2048 字符输入在 Wasmtime GC 版的单次消耗从 63,558,892 降至 529,612 fuel。缓存前 512、1024、2048 字符的消耗约为 410 万、1605 万、6356 万，缓存后约为 14 万、27 万、53 万。此结果受编译器和具体代码影响，不能用来推算耗时、比较引擎速度或调整 Wasmi 的预算。
