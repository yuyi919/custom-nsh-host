---
updated_date: '2026-12-29T20:09:33Z'
id: decision-2
title: 音频由同一个输出时钟驱动本地和网络播放
date: '2026-12-29T17:43:47Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-5、TASK-7、TASK-8。NSH 内建播放器可用于常规单源播放。区间循环、两路重叠和可调混音需要可验证的样本级控制。Haiku 使用 GPLv3，仅作分层参考。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
独立编写 Rust 播放链。用 Symphonia 解码，CPAL 驱动播放，网络读取和重采样离开设备回调。在同一输出采样率混合两路，给实时流设置有界缓冲。NSH 在发起操作时校验权限。用人工构造的脉冲、斜坡与静音验证样本，不依赖外部音乐。

TASK-10。顺序音源在起播和输出已耗空后的恢复阶段，先准备设备目标帧数和半秒解码余量。两者共同使用三秒解码队列。设备队列尚能连续出声时，允许直接补入迟到的帧。遇到正常 EOF，剩余可播放帧直接排空。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
本地可定位素材可设置区间和预载。无长度直播只报告真实已消费进度，不能承诺任意跳转。明确区分解码验证、虚拟设备输出与硬件听感。

按 ADR-4 的设备目标，预填所需的解码内容为 520–1000 毫秒。实时流首播会等待对应的数据，实际延迟还取决于分包、网络、解码和硬件。这样可以避免设备首次预填耗尽解码余量，并在短暂的网络停顿后继续使用已生成的帧。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
直接用平台播放器难以逐帧断言重叠区间。独立 rodio Sink 的切换由各自时钟驱动。先下载完整网络内容不适合持续直播。
<!-- SECTION:ALTERNATIVES:END -->

