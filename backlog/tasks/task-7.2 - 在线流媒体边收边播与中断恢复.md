---
id: TASK-7.2
title: 在线流媒体边收边播与中断恢复
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:26Z'
updated_date: '2026-12-29T18:27:50Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
HTTP(S) 经 NSH 权限检查和不自动跟随重定向的客户端，用有界缓冲按需解码。通过本机临时服务器测试慢速、断开、取消、切换和错误，检查状态和网络线程回收。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
本地限流 HTTP chunked 测试已验证 EOF 前解码、3 秒上限、取消、切换、拒绝重定向及错误不带 URL。设备联测待复测。

复审修正 HTTP 截断误判、错误后残余输出、慢请求的设备回滚及测试网络选项。验证先发 4 秒 PCM 不结束响应、后台缓冲满时换源、读阻塞时取消、Content-Length 截断报错并可切换。在线不接入可持续扩张索引的 MP4 解析器，限制指待播 PCM。
<!-- SECTION:NOTES:END -->
