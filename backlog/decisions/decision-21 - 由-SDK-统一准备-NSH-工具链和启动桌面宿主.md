---
id: decision-21
title: 由 SDK 统一准备 NSH 工具链和启动桌面宿主
date: '2027-01-01T17:51:03Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-23 及 Baldron OS TASK-76.1。Playground、Folio 和应用原先各自处理 CLI、预构建宿主和进程。CLI 与宿主的 NSH 版本必须匹配，Windows 的只读浏览还会为了启动 CLI 编译 Rust。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
应用锁定 GitHub Release 中的 @yuyi919/nsh-host，由 nsh-host 按实际 Native 清单选择官方 CLI。SDK 固定上游摘要并在独立缓存中安装 CLI、Web 和 GPUI。每次执行自行准备，setup 可提前准备，doctor 输出不含环境变量的诊断。显式 --require-host 和两个仓内示例缺少匹配 Native 时直接失败。--ci 仅作用于本次调用，不记住上次选取的实验版本。Windows Native 包附带独立预构建的 nsh-launch.exe，通过 Job Object 在 Node 或 CLI 消失时清理整棵子进程树。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
应用保留任务名称、项目依赖、业务工具和测试夹具，SDK 提供通用命令、子进程管理和校验，底层仍由上游 NSH 编译。首次在线需要 curl 和 tar，CI 产物才需要 gh。发布前用真实平台包和 SDK 共同验证。Windows 老的 0.11.1 Native 产物缺少启动器，需换新版归档。Windows 启动器独立锁定，不改变桌面和 GPUI 的依赖图。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
各仓维护下载与包装脚本会重复分发版本并容易漏测。把业务工具编译进宿主会让阅读器依赖浏览器和推理栈。固定系统 PATH 无法保证不同项目的 NSH 版本相容。
<!-- SECTION:ALTERNATIVES:END -->

