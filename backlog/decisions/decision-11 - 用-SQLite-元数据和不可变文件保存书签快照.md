---
id: decision-11
title: 用 SQLite 元数据和不可变文件保存书签快照
date: '2026-12-31T07:54:21Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.1。HTML、MHTML 和截图体积较大。断网后必须仍能重做清洗，Windows 不宜预留很大的映射文件。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
L0 选 bundled SQLite。存放元数据、虚拟路径、清洗结果、派生状态、限尺寸缩略图和稀疏特征。原始响应正文、渲染后的 HTML、MHTML 和 WebP 按 BLAKE3 摘要在各自的文件目录中去重，临时文件与成品同卷。单写者先完成文件再提交记录，之后独立从存档 DOM 清洗和编码。删除先提交，再按仍被引用的文件做标记清扫。只清理受管对象和残留的私有暂存文件，启动可重试。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
文件与 SQLite 无跨资源事务，异常时可能暂留无引用文件。使用实例锁避免并发清扫，备份应在关闭应用后复制整个目录。数据未加密，快照可能包含个人信息。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
heed 或 heed3 需要额外决定映射大小与环境生命周期。大块 BLOB 影响备份和内存传输。文件夹直接表达标签无法自然支持一条收藏多条路径。
<!-- SECTION:ALTERNATIVES:END -->

