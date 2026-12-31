---
id: TASK-21.1
title: M1 保存本机浏览器快照并支持独立离线清洗
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T07:52:43Z'
updated_date: '2026-12-31T08:11:20Z'
labels: []
milestone: m-0
dependencies: []
documentation:
  - examples/bookmarks/DECISIONS.md
  - examples/bookmarks/README.md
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
- [x] #1 复用系统浏览器直连 CDP，默认额外等待为零。用隔离测试页复验全页 WebP、HTML、MHTML、隐藏图片、单次等待和仅 HTML。
- [x] #2 内容寻址、元数据事务可重开。离线重新清洗且原件保持不变，重复内容安全回收，界面仅收到摘要与路径。
- [x] #3 后台作业串行写入，有界排队与失败清理。Windows 使用 process-wrap、JobObject、CREATE_NO_WINDOW。
- [x] #4 CatalogStore 以 SQLite 为控制面，添加、派生、编辑和删除在同一事务推进单调 rev，断电重开后能追踪删除。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 隔离示例 Cargo 项目，固定 IPC、进程树、浏览器定位及写入边界。
2. 直连临时配置的浏览器，在本地测试长页面上验证选项、长图和源文件。
3. 先提交 SQLite 元数据与 CAS，再从归档 DOM 离线清洗和重试，测试重复内容、故障与资源释放。

4. 增加目录接口、库身份与逐 ID 水位，测试回滚与重开。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Linux、Chromium 156、NSH 0.11.1。13 项 Rust 测试全部通过，真实浏览器复验原响应、DOM、WebP 底部像素、隐藏、延迟及仅 HTML。断开源站重开库后离线清洗。独立审查后增加部分恢复保护、私有目录权限、读事务、KillOnDrop 和跨页面检测。子进程跳过析构退出，重开后保留已提交的删除并回滚未提交变更。

nsh check 与一次 Linux Native 实窗归档通过。cargo check --tests --locked --target x86_64-pc-windows-gnu 通过，未在 Windows 实际运行。尚未使用的变更读取由后续索引阶段接入。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
独立 sidecar 管理浏览器、CAS 和 SQLite。只传路径与元数据给原生阅读器，保留清洗重试所需的源文件。验证限定为本机测试页和异常进程退出，不包含物理断电或跨平台实机。
<!-- SECTION:FINAL_SUMMARY:END -->
