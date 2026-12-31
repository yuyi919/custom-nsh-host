---
id: decision-15
title: 书签示例按归档、阅读、图文检索分阶段验收
date: '2026-12-31T07:54:22Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21。先证明真实快照能断网复用，后续才能独立判断清洗、渲染和搜索质量。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
M1 对应 TASK-21.1，用本地测试页覆盖原件落盘、选项、取消和离线重做。M2 对应 TASK-21.2，用 NSH 核对手写路径、原生阅读和纯内存全文检索。M3 对应 TASK-21.3，用相同正文不同画面、相同画面不同正文及无图样本验证三模式、排名、重建和 TTL。每段记录证据及未实测平台。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
三个里程碑共用一套本地夹具。最终复核宿主目录、锁文件及独立构建，不把 Linux 的结果外推到 Windows 或 macOS。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
先完成界面或一次打通全部链路，出现空结果时很难区分抓取、清洗与检索失败。
<!-- SECTION:ALTERNATIVES:END -->

