---
id: TASK-22
title: 让 Folio 直接运行在自定义宿主并共享本机检索栈
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T09:41:51Z'
updated_date: '2026-12-31T10:51:09Z'
labels: []
dependencies: []
references:
  - research/LOCAL-SEARCH.md
  - playground/NATIVE.md
documentation:
  - examples/bookmarks/DECISIONS.md
  - examples/bookmarks/README.md
priority: high
type: feature
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-21 为隔离构建采用独立服务。现解除禁止修改宿主和锁文件的限制，统一存储与检索实现，保留既有归档和原生阅读体验。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 自定义桌面宿主通过 baldron-nsh-native 提供 Folio 日常存取、分层检索和显式链接，示例无平行存储服务。
- [x] #2 说明宿主边界、存储演进、全文取舍并标明失效决策，保留可复验的原生体验。
- [x] #3 按目标平台记录原生、锁、导出、打包及自定义宿主端到端验收结果。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 对照 decision-7 与书签实现，记录宿主、外围工具、冷热分层和全文取舍。
2. 先实现可复用目录与增量索引并校验 SDK，再让 Folio 接入和替换服务。
3. 在自定义桌面宿主上端到端验证，按平台核对锁、打包、导出、回归和审查结果。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TASK-22.1、TASK-22.2 和 TASK-22.3 逐项验证并完成。db12eec 提供共享存储、索引、生命周期、SDK 与锁文件，e8fa994 接入 Folio、旧库导入与手动 CI。独立审查的问题已覆盖取消、权限、附件范围、密集码、分页、资源回收与限流。决策 18、19、20 分别记录边界、SQLite 和 heed 设计、内存 FTS5 选型，决策 10、11、13、16 已标注正式替代。决策 17 保留本地画面和可选 CLIP 语义。

https://github.com/yuyi919/custom-nsh-host/actions/runs/52947847875 首次运行通过。两个 Native 产物均实测归档、阅读、标签、手动双链、推荐、检索、重建与删除，也覆盖无工具模式。原生声明、打包、安装和分平台范围详见 TASK-22.3。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Folio 日常操作由自定义 Native 宿主中的 LocalCatalog 提供，移除示例平行存储和常驻服务。示例仅按需启动浏览器抓取、离线清洗和可选推理。应用可复用有版本的 SDR、可追溯对象和组织关系。Windows 和 Linux x64 Native 端到端通过，Windows GPUI 构建通过。未验证 GPUI 窗口、macOS 或 Windows CLIP。旧库需显式导入。
<!-- SECTION:FINAL_SUMMARY:END -->
