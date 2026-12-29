---
id: TASK-7.2
title: 在线流媒体边收边播与中断恢复
status: To Do
assignee: []
created_date: '2026-12-29T17:37:26Z'
labels:
  - P0
  - audio
dependencies:
  - TASK-5
references:
  - playground/README.md
parent_task_id: TASK-7
priority: high
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
网络音频可能没有文件长度或结束时间。用户需要在完整下载前开始播放，随时停止或切换。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 支持 HTTP 与 HTTPS 渐进输入及无长度流，缓冲有界，直播不伪报可跳转。
- [ ] #2 可复现慢流、无效响应、切换和中止，Playground 显示缓冲与错误，释放后台任务。
<!-- AC:END -->
