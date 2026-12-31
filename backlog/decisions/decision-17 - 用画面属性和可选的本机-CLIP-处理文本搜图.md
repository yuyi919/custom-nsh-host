---
updated_date: '2026-12-31T10:01:05Z'
id: decision-17
title: 用画面属性和可选的本机 CLIP 处理文本搜图
date: '2026-12-31T08:43:29Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.3。相同标题和正文的归档需要凭截图区分。用棋盘和纯色图试测量化 CLIP。查询棋盘图时，单靠投影重合只有 13 比 12，量化余弦重排后约为 0.345 比 0.227。查询纯色背景时模型仍将棋盘排在前面，明确颜色需要直接从像素验证。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
默认把截图缩至 72 × 72 采样，记录达到面积阈值的颜色、区域、明暗、对比和长宽特征。查询中的明确属性按位求交。可选 clip 功能在本地验证固定版本的 ONNX 权重，截取首中尾方形区域编码，与查询向量使用相同的稀疏随机投影，每个 512 维向量取 8192 位中的 192 位。候选先按位召回，再按 8 位量化分量计算余弦重排。量化分量仅在正向码内。混合描述先筛选属性再做语义排序。没有截图的条目不会出现在图像通道。

文本通道把每个词的三个位先求交，再按命中词数为 BM25 候选加权。两个通道按 RRF 融合，常数为 60。同分用书签编号稳定排序。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
默认零模型下载。可选文件共约 156 MB，另装 ONNX Runtime 1.24，CPU 编码延长归档时间。自 decision-18、20 起，图像及查询模型均随单次处理进程退出。未启用、文件校验失败或查询模型不可用时，界面说明可用的画面属性。原件与已计算的语义码保留。英文描述优先，语义相似度没有相关性保证。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
只用全文、网页标题或替代文字会混淆内容和画面。仅依赖大模型会增加首次成本，且无法稳定执行颜色筛选。只存稀疏投影会损失相关性顺序。
<!-- SECTION:ALTERNATIVES:END -->

