---
superseded_by: decision-20
updated_date: '2026-12-31T09:44:45Z'
title: 用内存 BM25、heed 位倒排和排名融合检索书签
id: decision-13
date: '2026-12-31T07:54:22Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.2、TASK-21.3。以文本分别查正文和画面，空闲时销毁 Tantivy 并释放 heed 映射，按 decision-16 追平两个索引。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Tantivy create_in_ram 使用无词典中日韩相邻字对和字母数字词。文本、视觉词、语义向量分别映射为不同位域的 Roaring 倒排，存入同一个可丢弃 heed Env。默认用截图像素提取颜色、明暗和布局，与中英文视觉词映射到同一稀疏空间。可选本机量化 CLIP 对图片与查询做共同投影。纯图像模式只查画面。文本 BM25 与稀疏特征按排名融合，稳定处理并列。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
默认离线提取不需要模型，识别范围限于可解释的画面属性。可选双编码器与分词器约 156 MB，另需 ONNX Runtime，本机 CPU 计算和冷启动成本更高，英文语义更可靠。没有权重或无截图时明确降级，不伪造语义结果。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
全量 charabia、强制模型下载、持久化全文或向量索引都增加部署成本。只用标题、alt 或 OCR 无法可靠区分同文异图。
<!-- SECTION:ALTERNATIVES:END -->

