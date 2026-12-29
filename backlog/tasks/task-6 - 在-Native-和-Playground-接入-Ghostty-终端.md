---
id: TASK-6
title: 在 Native 和 Playground 接入 Ghostty 终端
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T17:37:07Z'
updated_date: '2026-12-29T18:55:56Z'
labels:
  - P0
  - ghostty
dependencies:
  - TASK-5
references:
  - playground/README.md
  - https://github.com/yuyi919/custom-nsh-host/actions/runs/52585842384
documentation:
  - research/NATIVE-MODULES.md
  - backlog/decisions/decision-1 - 保留-NSH-0.10-并按组件集成-Ghostty.md
priority: high
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户需要独立于 Baldron OS 验证原生终端。从两份上游实现及官方 NSH 的能力确定兼容的分层，避免重复终端和默认拉起进程。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 真实 Ghostty 处理终端字节流、样式、光标与尺寸，Playground 演示可输入、收发输出和重置。
- [x] #2 显式启动和关闭本地 PTY，验证资源释放、错误、非 ASCII 输出、旧宿主降级以及预构建加载。
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
使用已研究的 nsh-ghostty 0.10 Canvas、GhosttySession 和独立受限 PTY。将核心和基础组件解析到本地 NSH，更新三套锁与构建许可。为 Playground 增加终端标签，测试转义序列、UTF-8、键入、尺寸、错误和关闭。运行 Linux 窗口与 Windows CI，提交独立审查后再验收。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Linux 独立 Rust 实测 3 项通过，覆盖拆开 UTF-8、VT 样式与光标、resize、权限限制、真实 Shell 收发与 wait。命令包含平台转义，只在执行结果中出现完整标记。锁定旧 SDK 的 5 项真实窗口测试通过。新宿主与 Windows 待验证。

独立审查发现 Unix writer 析构补换行、ConPTY 关闭卡死与尾部输出风险，现已使用可取消的 fd 和后台回收，新增高输出和未提交输入回归、键盘路径及严格类型检查。Actions 52580748094 Linux Native 成功，Windows 运行到 PTY 测试后空屏；按 ConPTY 初始 DSR 请求增加握手，等待修订版验证。

Windows 52583750312 的第二次回报已由空屏变为 cmd 语法错误，找出 cmd.exe 参数中路径分隔符的影响，改用平台路径逐段拼接。第二次独立审查确认两个 P1 已处理，并追加修复迟到的握手和持续输出情况下的退出检查。

87b1e6e 的 Windows Native 在 52585842384 的原生测试、实际打包、NSH Playground 窗口测试和产物上传均成功。Linux 在 52580748094 已跑通预构建 PTY，最新版本在本地 NSH 0.10 下与其余功能一同通过 6/6。旧 SDK 只显示缺失提示，不启动 shell。独立审查覆盖输入、握手、阻塞与关闭。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
已接入真实 Ghostty VT 和可关闭本地 PTY。用户主动启停，Linux 与 Windows 均有打包宿主验证，回归覆盖 Unicode、样式、尺寸、关闭与旧宿主兼容。
<!-- SECTION:FINAL_SUMMARY:END -->
