---
id: decision-12
title: 将 CDP 单次抓取与断网清洗分开
date: '2026-12-31T07:54:21Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-21.1。需要控制单次等待、图片可见性及仅 HTML 三种选项，不能影响用户正在使用的浏览器或复用个人登录状态。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
用已安装 Chrome、Edge 或兼容 Chromium 的可执行文件启动私有临时配置，在回环随机调试端口直连 CDP。仅导航用户指定的 HTTP(S) 页面。等主文档 load 完成，额外等待默认 0 毫秒。保存原响应及可清洗的 DOM。隐藏选项只改变呈现，保留源响应。默认另存 MHTML 和整页 WebP，超出尺寸上限时等比缩放。仅 HTML 时省略图、MHTML 与截图等待。CDP 的图像编码只在 Rust 内解码，不交给 TSX。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
需本机已安装浏览器，首次访问有启动耗时。登录墙、动态懒加载、跨域子框架及站点样式限制可能影响完整度。隐藏图片不等于删除隐私内容。默认不执行存档脚本或重新请求资源。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
接管现有用户配置会混用登录态和标签页。打包浏览器或引入单独驱动会增加体积和版本耦合。只保存 Markdown 无法离线重做清洗。
<!-- SECTION:ALTERNATIVES:END -->

