---
updated_date: '2026-12-30T05:15:24Z'
id: decision-6
title: 耗时启动放入有界工作线程，交互控制保留同步语义
date: '2026-12-30T05:07:22Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-12 与 TASK-13。在 NSH 0.11.1 中，async fn 由引擎轮询。原生 Wasm 编译、打开 PTY 和音频设备可能阻塞输入、布局与计时器。文件分析、音频解码、PTY 读写已有后台路径。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
通过 NSH blocking 在共享池运行阻塞任务。Wasm 编译、PTY 启动和音频设备初始化分别同时允许 2 个，文件工具保持 6 个。超限返回 busy，不累积等待中的工作。只转交拥有所有权的原生数据，权限、JS 实例及界面更新留在引擎。用 Later 在 JS 调用时记录播放顺序，确认仍有效再连接设备、启动解码。页面释放迟到的实例。保留同步构造与播放入口，新 SDK 和 Playground 根据宿主能力选择异步路径。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
降低引擎线程的连续占用，实际总耗时取决于设备和调度。短 Wasm 调用、内存复制、权限与本地路径检查、即时状态及显式停止仍同步。撤销不强行中断系统调用，已开始的工作正常结束，结果不再接入已关闭页面。继续遵循 ADR-2 和 ADR-4 的同一混音时钟。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
所有方法一律返回 Promise 会改变短调用的顺序，且不能保证计算离开引擎。为每次请求创建独立常驻线程会增加空闲开销。音频回调、解码和终端管道保留各自必要的常驻线程。
<!-- SECTION:ALTERNATIVES:END -->

