---
id: TASK-15.4
title: 同步声明、预构建检查与 Playground 检索示例
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-30T19:04:50Z'
updated_date: '2026-12-30T19:05:22Z'
labels: []
dependencies: []
parent_task_id: TASK-15
priority: high
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
经由交付给使用方的入口验证，展示文字匹配、特征集合和向量距离的不同作用。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 注册和分发契约覆盖新能力，打包后可导入
- [ ] #2 可交互演示能复现过滤并释放对象，冒烟检查覆盖实际调用
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 增加本地检索交互和新旧宿主能力探测。
2. 串联导出检查、SDK、TS 类型与 Native 冒烟。
3. 分开记录无界面测试、Native 和 GPUI 的结果。
<!-- SECTION:PLAN:END -->
