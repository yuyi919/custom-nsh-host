# custom-nsh-host 工程协作约定

每次对话在仓库根先读一次 `backlog instructions overview`。缺少兼容命令时将 `backlog` 替换为 `pnpm --silent dlx backlog.md@1.57.4`。官方指令见文末。

即使没有编号，规划、修复或交接前也先按[任务工作流](.agents/skills/backlog-workflow/SKILL.md)查重。有编号先查看，复用匹配任务，开工后先记录实施与验证计划。问答和只读评审不改任务。所有 Backlog 写入均用 CLI，禁止手改生成文件。交付前回读 `backlog task view TASK-N --plain`，核对生成文件的差异，报告实际编号、状态、验证结果与未完成项。CLI 失败时说明未同步项，未完成的任务保持开放。

新增 NSH 模块接入、演示和实验优先在本仓库的 [Playground](playground/README.md) 验证。涉及应用集成时再改动 Baldron OS。

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
