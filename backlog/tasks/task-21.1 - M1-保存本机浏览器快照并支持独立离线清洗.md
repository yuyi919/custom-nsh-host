---
id: TASK-21.1
title: M1 保存本机浏览器快照并支持独立离线清洗
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:43Z'
updated_date: '2026-12-31T07:55:12Z'
labels: []
milestone: m-0
dependencies: []
documentation:
  - examples/bookmarks/DECISIONS.md
parent_task_id: TASK-21
priority: high
type: feature
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
只需一次性归档选项。站点变化、断网和清洗失败不应造成已归档的源数据丢失。Windows 启动浏览器和辅助程序须控制进程树和黑框。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 复用系统浏览器直连 CDP，默认额外等待为零。用隔离测试页复验全页 WebP、HTML、MHTML、隐藏图片、单次等待和仅 HTML。
- [ ] #2 内容寻址、元数据事务可重开。离线重新清洗且原件保持不变，重复内容安全回收，界面仅收到摘要与路径。
- [ ] #3 后台作业串行写入，有界排队与失败清理。Windows 使用 process-wrap、JobObject、CREATE_NO_WINDOW。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 隔离示例 Cargo 项目，固定 IPC、进程树、浏览器定位及写入边界。
2. 直连临时配置的浏览器，在本地测试长页面上验证选项、长图和源文件。
3. 先提交 SQLite 元数据与 CAS，再从归档 DOM 离线清洗和重试，测试重复内容、故障与资源释放。
<!-- SECTION:PLAN:END -->
