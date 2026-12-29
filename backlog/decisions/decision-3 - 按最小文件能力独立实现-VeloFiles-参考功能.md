---
updated_date: '2026-12-29T17:47:33Z'
id: decision-3
title: 按最小文件能力独立实现 VeloFiles 参考功能
date: '2026-12-29T17:43:48Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-5、TASK-9。VeloFiles 最新 ext 已依赖 NSH 0.11.1，Git 迁至官方插件。宿主与现有消费者依然固定 NSH 0.10.0。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
按功能使用 Rust 与平台接口实现稳定的小型绑定，避免引入插件宿主及后台服务。Git 只查询状态，工作区扫描和预览均由用户显式触发，有资源上限。写操作限制在获准目录并采用新建语义。沿用已裁剪 QuickSearch。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
需要自行维护平台差异和测试。对 Git 仅在获得进程授权后执行固定的只读查询，展示已实现的格式范围。禁止静默覆盖、删除、启动用户选中的文件或提权。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
直接接入新插件协议会强制引入第二套运行时。固定旧版完整模块也会捎带全盘搜索或非必要写入。
<!-- SECTION:ALTERNATIVES:END -->

