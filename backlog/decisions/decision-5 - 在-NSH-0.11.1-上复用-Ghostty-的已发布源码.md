---
id: decision-5
title: 在 NSH 0.11.1 上复用 Ghostty 的已发布源码
date: '2026-12-30T03:10:33Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-11 需要把预构建和官方工具链从 0.10.0 同步到 0.11.1。richerfu 的 nsh-ghostty 0.10.0 要求 nsh-base 和 nsh-core ^0.10.0。Cargo 的 [patch.crates-io] 不能跨越这一约束，两套核心也无法共用 Registry 和组件类型。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
固定 longbridge/nsh 的正式标签 v0.11.1 和提交 9b9260cd8ce04e797729e424c6188f79715bce85。prepare.py 按 ci/upstream.py 的 SHA-256 验证 crates.io 的 nsh-ghostty 0.10.0，在独立副本中仅把两个常规 NSH 依赖改为精确的 0.11.1。桌面、GPUI 和原生库各自用本地源码提供这两个包。延续 ADR 1 的 Canvas 和组件、会话、工具注册，关闭上游 GPU 与 PTY。由宿主用 portable-pty 按显式授权和用户操作启动固定 Shell，限制输入输出队列并在会话关闭时回收进程。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
不改共享 Cargo 缓存或上游 Rust 源文件。保留许可证、NOTICE 和本地清单改动说明。Linux、Windows 维护者仍需 Zig 0.17.0，预构建使用方无需编译。用三个工作区的锁和真实终端用例验证每次升级。应用按当前平台 native-modules.json 的 nsh 字段选择匹配的官方 CLI，旧包继续配对 0.10.0。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
等待上游发布会推迟宿主升级。维护完整分叉需要追踪额外源码。将 0.10 与 0.11 同时链接不能解决类型差异。若后续发行包已支持所用 NSH，优先恢复直接使用该包，移除清单适配并复测。
<!-- SECTION:ALTERNATIVES:END -->

