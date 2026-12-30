---
superseded_by: decision-5
updated_date: '2026-12-30T03:10:34Z'
id: decision-1
title: 保留 NSH 0.10 并按组件集成 Ghostty
date: '2026-12-29T17:43:46Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-5、TASK-6。两个上游已适配 0.10。当前预构建的 SDK 按单层包名从原生注册表生成声明。richerfu 的组件使用 nsh-base 的 term，完整 GPU 会额外带入 wgpu。其可选 PTY 直接接受可执行文件和参数，读队列无界。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
固定 richerfu 发布的 nsh-ghostty 0.10.0，关闭默认 GPU 和上游 PTY。按类型将组件、会话、工具注册到 baldron-nsh-native。三个 Cargo 根均复用宿主源码的 nsh-core 和 nsh-base。用 portable-pty 单独绑定本地交互 shell，只允许显式授予的固定命令，显式操作才启动。限制读写队列，关闭时回收进程。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
链接组件的 Windows 与 Linux CLI、Native、GPUI 和测试需要 Zig 0.17.0，预构建消费者无需安装。使用 Canvas。SDK 沿用生成的导入入口和类型，保留 NOTICE。配置 PTY 权限等同于允许用户在本地 shell 执行所输入的命令。只启动固定 shell，不自动继承宿主的全部环境，也不转发剪贴板请求。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
minifish-org 更侧重 Rust 和自有界面。内置 Terminal 使用 vte。直接打包上游 PTY 不满足本项目的权限与背压约束。
<!-- SECTION:ALTERNATIVES:END -->

