---
updated_date: '2026-12-31T10:19:39Z'
id: decision-18
title: 由自定义桌面宿主管理目录，外部工具只做按需转换
date: '2026-12-31T09:44:23Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-22 解除 TASK-21 的宿主隔离限制。Folio 需要直接使用 baldron-nsh-native，日常阅读不应依赖 HTTP 服务、浏览器或模型。保留 decision-6、12、14 的线程、快照和原生阅读要求。
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
通过 SDK 的宿主选择、声明和导入映射启动 NSH 0.11.1。只接受导出 LocalCatalog 的自定义桌面宿主。LocalCatalog 使用应用数据授权、受限后台队列与单写者，负责目录、CAS、词法与画面特征、检索及显式关系。每次导入或再处理可调用启动器配置且获 process.execute 精确授权的本机工具。主机和工具通过私有临时目录交换有界清单和文件。只把受控元数据、分页正文和本机路径交给 TSX。先提交原件，再离线清洗。可选本机模型只返回稠密向量，稀疏投影和排序留在宿主。
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
普通操作没有端口、会话令牌或常驻子进程。CDP、dom_smoothie、htmd 和可选 ONNX 由独立工具承担。宿主只复制选定且通过校验的附件，清洗取 DOM，补算特征取 photo。保留原始正文及旧库来源标识。首次导入 v1/v2 时由启动器只读打开明确指定的库，逐条核对哈希，坏记录单独报告，重复导入跳过已存在的来源。运行期用 process-wrap 管理工具与浏览器，Windows 配置 JobObject、KillOnDrop 和 CREATE_NO_WINDOW。宿主锁定 11.0.0，以使用标准库 KillOnDrop 并保留与现有 Windows 依赖图的兼容。外部工具使用自己的 Cargo 锁。信任边界包括获准执行的本地工具。取消检查覆盖提交点，原件先落库，后续转换可独立重试。
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
常驻 sidecar 需重复实现权限、存储和检索并维护本机协议。把 CDP 或推理编入共享宿主会增加所有平台的构建与分发成本。
<!-- SECTION:ALTERNATIVES:END -->

