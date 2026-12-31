---
id: TASK-22.3
title: 核验自定义宿主、锁文件与 Folio 跨平台链路
status: Done
assignee:
  - '@codex'
created_date: '2026-12-31T09:42:10Z'
updated_date: '2026-12-31T10:50:48Z'
labels: []
dependencies: []
references:
  - .github/workflows/hosts.yml
parent_task_id: TASK-22
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
接入共享宿主后必须同时验证现有消费者与真实应用，避免只跑示例独立单测。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 导出、类型、打包、声明、依赖许可及两份锁文件与宿主实现一致。
- [x] #2 运行原生、锁和 SDK 测试，用真实自定义宿主冒烟并明列每个平台的实测范围。
- [x] #3 更新使用说明、决策索引和维护边界，复查工作树。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. 核对跨平台依赖、导出、SDK、通知与测试，扩展宿主构建的可选 Folio 冒烟。
2. 在真实 Linux 自定义桌面宿主和 Windows CI 验证启动、归档、检索与离线使用，逐项记录实测范围。
3. 更新决策索引与维护文档，执行 Backlog 和变更复查。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Linux x64 本机验证（e8fa994）。锁定 Cargo 图可解析，wgpu-hal / gpu-allocator / process-wrap 在 Windows 图均使用 windows 0.62.2。native / desktop / gpui 许可分别核对 96 / 104 / 112 项。Python CI 14 项（ci.test_locks 4）与 Node 15 项通过，宿主和示例 Clippy -D warnings 通过，原生 112 项含虚拟音频、TLS、FFmpeg 全部通过。使用实际宿主、临时安装的 npm SDK 与 NSH 0.11.1 检查、构建和驱动原生窗口。原 smoke 的 Fff + Lucide 与 Wasm 读写通过。慢 CDP 握手取消后验证进程与目录被回收。通过 --attach 在无 process、无网络授权的 dev 窗口中实测重启后读旧文、检索、看图、推荐、建链、反向查看和移除。384 条跨页样本验证仅增量更新 2 条，TTL 后全文重建且持久位表零重放。CI 52947847875 启用 bookmarks_smoke，未请求发布。

手动运行 https://github.com/yuyi919/custom-nsh-host/actions/runs/52947847875 对应 e8fa994。Windows 和 Linux x64 Native 均通过导出校验、Playground 13 项、Folio 无工具与完整流程各 2 项，以及上传后的 GitHub CLI 下载与绑定检查。Windows 原生 102 通过、2 项需要输出设备的音频测试跳过、QuickSearch 3 通过、示例工具 8 通过。Linux 原生 112、工具 9 通过。Windows x64 GPUI 构建与打包通过，未运行窗口。macOS 未测。两种发布均跳过。

本机 gh 访问产物的重定向受限，通过 GitHub 连接器下载同一轮三份归档并逐份校验 SHA-256、可执行文件架构和锁定许可。两份 Native 的 LocalCatalog 类型一致，Windows 另含 QuickSearch。用仓库 pack 和 pack_sdk 在本地打包，离线安装临时消费者，生成绑定并通过真实窗口验证。Linux 以同一校验后的 CI 产物运行 Folio setup --ci、check、build、test --clip 两项通过。另验证了两库同号数据和 16,385 次关联更新后的恢复、跨库四任务并发限制与 221 条双向边分页。实测范围见 examples/bookmarks/README.md 和 research/LOCAL-SEARCH.md。已检查六份说明的 105 个仓库内链接。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
宿主导出、三份锁、许可与 SDK 入口已同步。三目标 CI、两端 Native 自定义窗口和 Linux 本地 SDK 安装验证通过。GPUI 只验证构建产物，CLIP 只在 Linux 验证。保留手动 bookmarks_smoke 开关，常规构建无需引入浏览器或模型。
<!-- SECTION:FINAL_SUMMARY:END -->
