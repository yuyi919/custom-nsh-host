---
id: decision-13
title: 书签以纯内存 BM25、稀疏位倒排和排名融合检索
date: '2026-12-31T07:54:22Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.2、TASK-21.3。只输入文本，需要分别识别正文和画面。空闲时回收全部温索引，归档后可断网检索。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Tantivy create_in_ram 使用无词典中日韩相邻字对和字母数字词。正文和图片各有独立的 Roaring 位到文档倒排。默认把截图像素的颜色、明暗和布局映射到中英文视觉词对应的稀疏位。显式启用本机量化 CLIP 时，把文本与图像投影到相同的稀疏空间，保留独立特征版本。纯图像不读取标题作为召回依据。文本 BM25 和 SDR、视觉通道按排名融合，稳定处理并列。查询时懒建，变更后失效，空闲定时释放。后端接口隔离未来磁盘或 hannoy 实现。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
默认离线提取不需要模型，识别范围限于可解释的画面属性。可选双编码器与分词器约 156 MB，另需 ONNX Runtime，本机 CPU 计算和冷启动成本更高，英文语义更可靠。没有权重或无截图时明确降级，不伪造语义结果。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
全量 charabia、强制模型下载、持久化全文或向量索引都增加部署成本。只用标题、alt 或 OCR 无法可靠区分同文异图。
<!-- SECTION:ALTERNATIVES:END -->

