---
updated_date: '2026-12-29T19:29:25Z'
id: decision-4
title: 按解码采样帧执行循环和双轨等功率切换
date: '2026-12-29T18:57:58Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-8，延续 ADR-2。UI 轮询和独立播放器不能稳定对齐音频边界。硬件回调不应因为 UI 持锁而直接丢弃整块音频。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
采样率跟随设备。整曲和 A–B 以左闭右开的解码后 PCM 帧区间表示，定位到区间外会退出循环。循环优先于自动切换，显式切换可结束循环。下一首先完整解码，再按可用长度裁剪等功率交叉渐隐，零时长直接拼接。两路混合后应用立体声和效果、音量与限幅。混音线程提前生成有界的输出帧，设备回调只读取就绪帧。按实际回调帧数预留三块和 10 毫秒余量，总量限制在 20 至 500 毫秒。Linux 在驱动报告支持时优先请求 80 毫秒周期，驱动可以协商调整，打开失败则使用默认值。其他平台使用设备默认周期。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
循环和跨曲预载限于已解码的本地素材，每首 PCM 上限 256 MiB。在线流与长文件顺序模式仍可调整效果。未及时解码、设备欠载、编码器补帧或波形本身不连续可能影响听感。渲染时钟领先硬件播放，调参会在已提交音频之后生效。Linux 虚拟机上约 10 毫秒的默认回调周期出现过欠载，系统 pacat 在 50 毫秒目标延迟时也录到过间隙。选择更长周期降低抖动风险。用离线逐帧测试和独立虚拟声卡双声道回录共同验收，真实声卡仍需听测。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
JS 定时重播不适用于短区间。让硬件回调阻塞等待控制锁有丢块风险。以固定毫秒数修剪有损格式会误删素材，不能统一使用。
<!-- SECTION:ALTERNATIVES:END -->

