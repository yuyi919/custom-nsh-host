---
updated_date: '2026-12-31T08:01:52Z'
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
M1 是 TASK-21.1，用本地页验收原件、选项、取消、断网清洗、目录和 rev。M2 是 TASK-21.2，在 NSH 上核对虚拟路径、原生阅读及纯内存全文。M3 是 TASK-21.3，用同文异图、同图异文和无图测试三模式、两种水位、删除、回收、重开和重建。每段记录证据与未实测平台。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
三个里程碑共用一套本地夹具。最终复核宿主目录、锁文件及独立构建，不把 Linux 的结果外推到 Windows 或 macOS。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
先完成界面或一次打通全部链路，出现空结果时很难区分抓取、清洗与检索失败。
<!-- SECTION:ALTERNATIVES:END -->

