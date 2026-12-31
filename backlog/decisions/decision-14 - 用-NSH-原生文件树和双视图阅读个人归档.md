---
id: decision-14
title: 用 NSH 原生文件树和双视图阅读个人归档
date: '2026-12-31T07:54:22Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.2。核对 NSH v0.11.1 的 nsh/base 声明和 website/elements/image.md，TextView 支持 Markdown，Image 可读取 fs.read 允许的文件，Tree 支持分支展开。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
手写 slug 是虚拟分类，按段合并并允许同一收藏出现在多个分支。原生树负责导航，正文交给 TextView 的 markdown，图片由 Image 从受权本地路径读取，按原比例放入滚动容器。正文禁止拉取远程图片和自动打开链接。无图、未清洗和读取失败提供显式状态。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
阅读器聚焦正文和长图，不还原网页交互。跨平台解码和单张纹理大小仍受系统制约，必要时通过本机预览文件适配。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
WebView 加载存档增加脚本和远程请求风险。将整页截图传入 JS 会放大内存占用。文件路径直接作为目录名还会混入系统路径语义。
<!-- SECTION:ALTERNATIVES:END -->

