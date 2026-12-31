---
superseded_by: decision-18
updated_date: '2026-12-31T09:44:38Z'
id: decision-10
title: 用独立 Rust sidecar 驱动书签示例和本机浏览器
date: '2026-12-31T07:54:20Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21。宿主保留 NSH 0.11.1、Fff、QuickSearch 和 WasmInstance，Windows GPUI 的 wgpu-hal 与 gpu-allocator 依赖已有独立锁定。用户希望示例可单独迭代。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
examples/bookmarks 使用独立 Cargo.toml、Cargo.lock 和 NSH 应用。Rust 启动器管理 NSH CLI 与浏览器。只在 127.0.0.1 随机端口接收限长 POST，校验每次启动生成的口令。NSH 通过被授权的进程环境取得地址和口令，只能读取归档图片目录。请求交给有界后台队列，写操作逐项执行。

所有直接子进程由 process-wrap 启动。Windows 使用 JobObject、KillOnDrop 和 CREATE_NO_WINDOW。Unix 为每个子进程建立独立进程组。Linux 上的 Chromium 可能把辅助进程分离到其他进程组，容器的 PID 1 未必代为回收。独立 sidecar 在可用时用 PR_SET_CHILD_SUBREAPER 接管退出的孤儿进程，用 WNOWAIT 核对进程号，保留 process-wrap 对直接子进程退出状态的所有权。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
主宿主不新增依赖、编译工作或导出。示例首编和升级单独承担 Cargo 成本。回环接口仅服务当前窗口，退出要结束进程树。NSH 开发模式只应用于可信本机。Linux 子进程回收是整个进程的行为，所有直接子进程必须经过同一启动入口。已有回收器、系统限制 prctl 或不支持该功能时，沿用进程组和操作系统的回收机制。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
可选原生 feature 也会牵动依赖解析和多平台锁，随桌面矩阵反复编译。由 TSX 启动浏览器还会扩大脚本权限。
<!-- SECTION:ALTERNATIVES:END -->

