# 在 NSH 里使用本地数据、终端、音频和文件工具

这些接口注册在 `baldron-nsh-native`。先按[启动说明](README.md)选择 Native，检查「宿主信息」。开发分支可在仓库根目录运行 `node playground setup --ci=RUN_ID`，从对应宿主生成 `playground/node_modules/baldron-nsh-native/index.d.ts`。类型声明来自该平台的 `native-modules.json`。按其中的 `nsh` 字段选择相同版本的官方 CLI。切换版本或清理依赖后重新生成，旧版宿主可能只支持其中一部分。

下方示例面向已确认导出的宿主。需要兼容旧版时参考 [Playground](src/native.ts)，用命名空间导入并检查成员。`AudioDeck` 等类要在卸载时调用 `dispose()`，`FileTools` 是提供异步方法的模块。

## 最小授权

按功能在应用 `nsh.json` 的 `capabilities` 中授权。[Playground 配置](nsh.json)供可信桌面开发使用，读取范围和可访问站点较宽。

| 操作 | 应用授权与运行条件 |
| --- | --- |
| SQLite、heed、向量索引 | `fs.read` 和 `fs.write` 均包含 `${dataDir}/baldron-search`。SDR 运算无需文件授权 |
| 显示终端、解析控制序列 | 无需进程授权。处理外部输出时关闭终端剪贴板读写 |
| 打开本地 Shell | `process.execute` 包含 Windows 的 `cmd.exe` 或 Unix 的 `/bin/sh`。启动后用户可执行本机命令 |
| 本地音频 | `audio` 和源文件的 `fs.read`。需要可用的系统默认输出设备 |
| HTTP(S) 直链 | `audio`、`network.http` 允许目标主机、协议和 GET，连接还需通过宿主检查 |
| 浏览、预览、分析与校验 | 对应目录或文件的 `fs.read`。列出用户常用位置另需 `homeDir` |
| Git 状态 | 可读取的仓库路径，`process.execute` 含 `git`，系统装有 Git |
| 导出 | `fs.write` 允许 `${dataDir}/exports`。复制和归档另需读取源文件，校验导出的结果也需要读取权限 |

## SQLite、键值和混合检索

[混合检索示例](src/searchDemo.ts)会先检测四个类是否可用。只需要全文搜索时可以直接使用 `SqliteStore`。两个持久化库和临时向量索引都需要显式授权。已有其它路径时合并到原有列表。

```json
{
  "capabilities": {
    "fs": {
      "read": ["${dataDir}/baldron-search"],
      "write": ["${dataDir}/baldron-search"]
    }
  }
}
```

```tsx
import { HeedStore, Sdr, SqliteStore, VectorIndex } from "baldron-nsh-native";

export async function example() {
  const owned: { dispose(): void }[] = [];
  function keep<T extends { dispose(): void }>(item: T) {
    owned.push(item);
    return item;
  }
  try {
    const docs = keep(await SqliteStore.open("articles"));
    await docs.put(42, "全文检索", "中文与 SQLite");
    const hits = await docs.search("检索", 10);
    const kv = keep(await HeedStore.open("preferences"));
    await kv.put("sort", "distance");

    const tags = keep(await Sdr.create(512, [101, 207]));
    const wanted = keep(await Sdr.create(512, [101, 311]));
    const similarity = await tags.jaccard(wanted);
    const index = keep(await VectorIndex.create(3, 512));
    await index.add(42, [0.9, 0.1, 0], tags);
    await index.build();
    const ranked = await index.searchFiltered([1, 0, 0], 5, hits.map(hit => hit.id), wanted);
    return { similarity, ranked, sort: await kv.get("sort") };
  } finally {
    for (const handle of owned.reverse()) handle.dispose();
  }
}
```

- **命名与生命周期**。库名以小写字母开头，最多 32 个小写字母、数字或连字符。以本机应用目录为根，使用 `db-库名` 子目录。只在本地文件系统使用，不要在库打开时移动、同步或改写数据库、日志和锁文件。持久化值由应用自己维护。释放句柄不会删除持久化数据。
- **文档**。`put(id, title, body)` 用同一个事务更新文档和全文索引。`get(id)` 返回原文或空值，`remove(id)` 返回是否已删除。`search(query, limit)` 匹配字面短语，返回 `{ id, title, score }[]`，BM25 越低越相关。同分按 ID 升序。标题、正文、查询上限分别为 4 KiB、1 MiB、1 KiB，返回上限为 1 至 100。中文按字切分，英文按词切分。接口只开放规定的操作，应用无需拼接 SQL。
- **键值**。`HeedStore` 的 `put/get/remove` 接收 UTF-8 字符串。键为 1 至 480 字节，值最大 1 MiB。缺失返回空值，空串是有效值。每个库的 LMDB 映射为 64 MiB，空间还包括页表及索引。
- **特征**。`Sdr.create(width, indices)` 使用从零开始的特征编号。位置必须小于宽度，重复位只算一次，输入和结果各最多 65,536 个位置。`width` 和 `count` 可同步读取。`overlap` 返回共同激活位数，`jaccard` 在两个空集时返回空值。`intersect/union/difference` 返回独立新引用。只比较相同宽度、同一特征编码的 SDR。
- **向量**。`VectorIndex.create(dimensions, width)` 接收稠密维度和 SDR 宽度。逐个等待 `add`，使用不重复的 u32 文档 ID、有限非零向量及相同宽度的特征引用。`build()` 一次封存，换数据时建立新快照。`search(vector, limit)` 搜全库，`searchFiltered` 只搜索清单内且至少命中一个特征的文档。空清单或无激活位返回空数组。结果含 `id` 和 `distance`，距离越低越近。应用提供向量，不自动产生嵌入或扫描目录。
- **容量与线程**。每个快照最多 16,384 篇文档、每篇 1 至 4,096 维，合计最多 4,194,304 个浮点数和 524,288 个活跃特征。候选清单最多 16,384 项，每次返回 1 至 100 项。每次只允许一次建图，普通后台操作最多并行 4 项。HeedStore 和 VectorIndex 共用 32 个存活及待释放句柄配额。请等待前一个操作结束，处理忙碌或超限错误，在卸载和主动结束时调用 `dispose()`。会话快照释放时会清除其临时目录；异常中止时可能留下临时文件。

## LocalCatalog

需要稳定修订、层级标签、双链和多通道检索时，复用上面的文件授权，另在数据目录中按名字打开目录。详见 [Folio](../examples/bookmarks/README.md) 和[存储设计](../research/LOCAL-SEARCH.md)。先检查当前产物中有 `LocalCatalog` 导出。普通文档与自定义特征无需处理器权限。

```ts
import { LocalCatalog, Sdr } from "baldron-nsh-native";

export async function addNote() {
  const db = await LocalCatalog.open("notes", 0);
  try {
    const id = await db.insert("索引笔记", "全文检索", JSON.stringify({ source: "local" }), ["dev/search"]);
    const code = await Sdr.create(1024, [3, 5, 21]);
    try {
      await db.setSdr(id, "topic", 1, code);
      return {
        exact: await db.search("检索", "text", false, 20),
        overlap: await db.recall("topic", 1, code, 20),
      };
    } finally { code.dispose(); }
  } finally { db.dispose(); }
}
```

- 同一命名空间仅打开一次，界面内共享句柄。第二个参数以秒计，0 选用默认 120 秒。卸载时调用 `dispose()`。任务繁忙时可稍后重试。
- `list(0, 100)` 按 ID 降序分页，下一页传上页末项 ID。SDK 的 `@yuyi919/nsh-host/catalog` 入口提供 `openCatalog(LocalCatalog, name)` 和自动处理跨页修订变化的 `readCatalog(db)`。正文使用 `get(id, 0)`，每页 12,000 个字符。业务属性为不超过 32 KiB 的 JSON 对象字符串。
- `retag`、`link` 和 `unlink` 都需要明确来源与操作者。`links(id, 0, 100)` 可按偏移量分页，查看同一条边的 srcId 和 dstId 判断方向。`recommend(id, 10)` 只返回候选 ID。删除文档同时移除活跃关联。
- `setSdr` 和 `recall` 参数中的空间名、正整数编码版本和 SDR 宽度必须一致。空间名为 1–64 个 ASCII 字母、数字、连字符或下划线。每篇文档最多 32 个应用特征槽，共 65,536 个激活位。同槽写入空 SDR 可移除旧码。
- `search` 的模式为 `text`、`image` 或 `hybrid`，第三个参数控制语义查询工具。全文和视觉词都在宿主运行。查询、推荐、召回与列表每次最多返回 200 项。`indexInfo()` 只读缓存状态，`resetIndex()` 清理派生索引，保留真值。

- 外围处理器可选。启动器设置 `BALDRON_CATALOG_TOOL` 绝对路径并在 `process.execute` 精确授权。用 `importFromTool(JSON.stringify(parameters))` 提交快照。后续可以调用 `transformWithTool(id, ["dom"], false)` 单独清洗，或传 `["photo"], true` 补算语义向量。每次只复制所选且哈希校验通过的附件。应用自行决定支持哪些角色和转换。用 `cancelTool()` 请求取消，已提交的快照保持可读。

## Ghostty 终端

`GhosttySession` 可以脱离窗口解析 UTF-8 字节和 VT 序列。把分块数据交给 `writeBytes`，避免把跨块字符分别解码。

```ts
import { GhosttySession } from "baldron-nsh-native";

export function visibleText(chunks: Uint8Array[]) {
  const session = new GhosttySession(80, 24, 500);
  try {
    for (const chunk of chunks) session.writeBytes(chunk);
    return session.screenText();
  } finally {
    session.dispose();
  }
}
```

[Terminal.tsx](src/Terminal.tsx) 用 `GhosttyTerminal` 绘制窗口。预览模式只写入终端。点击启动后才调用 `await LocalPty.open(cols, rows)`，把 `onData` 交给 `pty.write`，将 `pty.read()` 的原始字节交给组件引用的 `writeRaw`。网格变化时同步 `resize`。组件的 `clipboardRead` 和 `clipboardWrite` 均关闭。

- 每次只发起一次启动。在等待期间关闭页面，返回的 PTY 仍需立即 `dispose()`。启动期间窗口尺寸变化，拿到会话时按最新网格调用 `resize`。旧宿主的 `new LocalPty(cols, rows)` 会同步启动 Shell。
- 尺寸为 1–1000 列、1–500 行。单次输入最多 16 KiB，队列满时调用报错。单次读取最多 32 KiB，空数组表示当前没有待取数据。
- 子进程自然退出后继续排空尾部。检查 `isAlive()` 和 `isDrained()`，在进程退出后最多为尾部等 2 秒。切换标签或手动结束时释放 PTY。
- 显示使用 NSH Canvas 和 richerfu 的 Ghostty 组件，PTY 由宿主管理。版本适配与选型见 [ADR 5](../backlog/decisions/decision-5%20-%20在-NSH-0.11.1-上复用-Ghostty-的已发布源码.md)。

## AudioDeck

在用户发起播放时使用下表的异步入口。它们在引擎线程检查权限和本地路径，需要设备时在后台打开。`await` 成功表示已提交解码请求，听到声音还要等解码和缓冲。请求失败会拒绝 Promise，后续解码或网络错误见 `status().error`。在 UI 定时器中读取状态即可，循环和切换由宿主的采样时钟驱动。

新请求、`stop()` 或 `dispose()` 可以让尚未提交的请求失效。捕获被取消的 Promise，以最后一次操作为准显示标题或错误。控制音量、暂停、读取状态和停止仍可同步调用。旧宿主支持的 `playFile`、`streamFile`、`playUrl` 保留同步打开设备的行为。[Audio.tsx](src/Audio.tsx) 展示了如何检查方法、兼容旧宿主和处理切页。

```ts
import { AudioDeck } from "baldron-nsh-native";

export async function playLocalPair(first: string, next: string) {
  const deck = new AudioDeck();
  try {
    deck.setVolume(0.6);
    deck.setCrossfade(1.5);
    await deck.playFileAsync(first);
    let queued = false;
    return {
      deck,
      poll() {
        const status = deck.status();
        if (status.seekable && !queued) {
          queued = true;
          deck.queueFile(next);
        }
        return status;
      },
    };
  } catch (error) {
    deck.dispose();
    throw error;
  }
}
```

调用方用 `await playLocalPair(first, next)` 取得播放器，在页面的状态定时器中调用返回对象的 `poll()`，并捕获预载请求的同步错误。`playFileAsync` 完成时解码可能还在进行，首次读到 `seekable` 后才能调用 `queueFile`。页面关闭时执行 `deck.dispose()`。如果播放器在页面关闭后才返回，立即释放它。播放中可用 `pause()`、`resume()` 或 `stop()`。`stop()` 取消当前及预载解码、释放输出，实例可以重新使用。已结束的完整本地素材可用 `resume()` 重播，顺序音源需重新打开。

| 入口 | 使用场景 | 限制 |
| --- | --- | --- |
| `playFileAsync(path)` | 完整解码后播放，适合定位、循环和预载 | 每首上限 256 MiB 双声道 f32 PCM。48 kHz 约 11 分 39 秒。同时持有两首时 PCM 合计可达 512 MiB |
| `streamFileAsync(path)` | 本地较长录音，按需解码 | 不支持定位、循环和预载 |
| `playUrlAsync(url)` | HTTP 或 HTTPS 直链，响应未结束即可播放 | 仅顺序读取。拒绝嵌入凭据和重定向。未提供 HLS、DASH、DRM、在线 MP4 和自动重连 |

本地覆盖 PCM WAV、MP3、FLAC、Ogg Vorbis、ADTS AAC 和 AAC M4A。Ogg Opus 未启用。在线需使用可顺序解析的音频流，在本机用 HTTP 分块传输测试 WAV、MP3、FLAC、ADTS AAC 和 Ogg Vorbis，另用 HTTPS 测试 WAV。压缩流使用无扩展名的地址，在收到最后四分之一数据前已开始解码。DNS、连接、接收响应及单次网络读写各有 5 秒超时。解码工作线程全进程最多 6 个，停止后的在途读取可能等到返回或超时才释放名额。

使用 `nsh/test` 访问本机测试流时，在 `open` 的选项中显式传入 `network: "live"`，同时为测试服务声明对应的 HTTP GET 权限。默认测试环境会拦截实际连接，返回 `Audio: connection restricted by host`。示例见 [Playground 窗口测试](Playground.test.tsx)。

### 观察播放进度

- `state` 包含 `stopped`、`loading`、`buffering`、`playing`、`paused`、`ended` 和 `error`。`position` 和 `duration` 的单位为秒。顺序播放时长未知，`streaming` 为真。以 `seekable` 判断本地素材是否就绪。
- `rate` 是设备采样率，`peak` 为上次读取后的混音峰值。`trackId` 随新曲目接管而变化。预载状态 `queueState` 可为 `empty`、`loading`、`ready`、`fading` 或 `error`，独立的 `queueError` 不打断当前曲目。
- `buffered` 是顺序解码队列的秒数，上限 3 秒。`outputBuffered` 是已混音、未交给设备回调的秒数，目标为三块加 10 毫秒，限制在 20–500 毫秒。系统声卡另有缓冲。调参和时间显示以渲染进度为准，听到变化会稍晚。
- 顺序音源起播时，先在解码队列积累输出目标所需的帧，再加半秒余量。例如设备目标为 170 毫秒时，需要先解出约 670 毫秒的音频。网络分包会影响实际等待时间。输出队列仍有余量时，迟到的数据可以接着播放。两边都耗空后会重新缓冲。正常结束的短音频和尾段可以直接播完。

### 循环与交叉渐隐

1. `seekable` 为真时，`loopAll()` 循环整曲，`setLoop(a, b)` 循环左闭右开的秒数区间。边界按设备帧取整，至少相差一帧。当前位置在区间外时回到 A。`loopCount` 记录回绕次数。`clearLoop()` 退出循环，`seek(seconds)` 定位到区间外也会退出循环。
2. 在当前素材完整解码后，`queueFile(path)` 预载下一首本地素材，`clearQueue()` 移除。`setCrossfade(seconds)` 接受 0–30 秒，默认 2 秒。预载就绪后，非循环曲目在尾部自动交接。循环期间手动 `transition()` 会结束循环并开始切换。
3. 重叠长度取设置时长、当前剩余帧和下一首可用帧的最小值。以等功率曲线混合，0 帧直接拼接，1 帧使用新曲目。`transitioning` 时可暂停、继续、调音量与效果，等 `transitioning` 变回 `false` 再编辑区间、定位或替换预载。接管时 `trackId` 变化、`queueState` 变为 `empty`，`fadeProgress` 会复位为 0。不要等待进度等于 1，直接拼接也可能没有中间状态。

连续性保证针对已就绪的解码帧。文件首尾自带静音、编码器补帧、波形不连续、预载过晚和输出设备欠载仍会影响听感。测试素材中两秒的 MP3、FLAC、Vorbis 在 48 kHz 输出 96,000 帧，AAC 和 M4A 输出 98,082 帧。需要精确对齐时可用 PCM WAV 或指定 A–B 边界。见 [ADR 2](../backlog/decisions/decision-2%20-%20音频由同一个输出时钟驱动本地和网络播放.md) 和 [ADR 4](../backlog/decisions/decision-4%20-%20按解码采样帧执行循环和双轨等功率切换.md)。

### 混音台

`setMix` 一次提交六个字段，作用于两路音源合并后的立体声。顺序音源也能使用效果。`resetMix()` 恢复下表参数并清空延迟，保留 `setVolume` 设置的总音量（0–1，初始为 0.65）。最终输出限幅。

```ts
import type { AudioDeck } from "baldron-nsh-native";

export function addSpace(deck: AudioDeck) {
  deck.setMix({ ...deck.status().mix, width: 1.35, delayMs: 270, feedback: 0.42, wet: 0.32 });
}
```

| 参数 | 范围 | 默认值 |
| --- | --- | --- |
| `pan` | −1 最左至 1 最右 | 0 |
| `width` | 0 单声道至 2 加宽 | 1 |
| `cutoff` | 0 旁路，或 20–20000 Hz。计算时至多为采样率的 49% | 0 |
| `delayMs` | 左右声道交替反馈的延迟，1–1000 毫秒 | 240 |
| `feedback` | 0–0.9 | 0.35 |
| `wet` | 附加回声量 0–1 | 0 |

## FileTools

使用已授权的绝对路径或 NSH 路径锚点。目录、Git 与文件处理都在后台按需执行，最多同时接收 6 个任务。界面切换后会忽略过时结果，已经提交的写入仍可能完成。

```ts
import { FileTools } from "baldron-nsh-native";

export async function inspectFolder(root: string) {
  const page = await FileTools.list(root, 0);
  const report = await FileTools.analyze(root, 10000);
  return { names: page.entries.map((file) => file.name), bytes: report.bytes,
    partial: page.entries.length < page.total || page.truncated || page.skipped > 0 ||
      report.truncated || report.skipped > 0 };
}
```

示例只读取第一页。需要更多名字时，按 60 递增 `offset`，直至达到 `total`。`truncated` 表示超过枚举上限，和是否还有下一页分别判断。目录在翻页过程中可能变化。

| 入口 | 行为与资源边界 |
| --- | --- |
| `places()`、`list(path, offset)` | 返回可访问的系统位置。每页 60 项，目录在前，按 ASCII 数字段自然排序。最多处理枚举到的前 20,000 项。`total` 来自本次枚举，`modified` 为 Unix 秒。`icon` 提供类型，界面绘制 Lucide 图标 |
| `gitStatus(path)` | 系统 Git 的只读状态。`available`、`found` 区分未安装与未发现仓库。返回根目录、分支、提交、暂存、工作区、冲突和未跟踪信息。最多显示 200 项，每条 Git 命令上限 8 秒和 2 MiB 输出。不展开本地 include 或运行外部清理过滤器 |
| `analyze(path, limit)` | 限制 1–50,000 个条目，最深递归 64 层。跳过符号链接和不可读项。按文件名累计逻辑字节，硬链接可能重复计数。列出 12 个最大扩展名组、其余汇总和 8 个最大文件。检查 `skipped`、`truncated` 和 `elapsedMs` |
| `preview(path)` | 读取有界前缀或生成首帧缩略图。检查 `kind`、`format` 和 `truncated` |
| `sha256(path)`、`verifySha256(path, expected)` | 最大 1 GiB。前者返回小写十六进制字符串，后者接收 64 位十六进制并返回匹配结果 |
| `createFolder(name)`、`copyFile(path, name)`、`archive(paths, name)` | 仅在应用数据的 `exports` 下创建新名称。复制上限 32 MiB。ZIP 扁平写入 1–64 份普通文件，合计不超过 32 MiB，不能有同名成员。返回结果路径 |
| `verifyArchive(path)` | 核对单卷 ZIP 头部、成员大小和 CRC，返回已校验的文件数，不解压到磁盘。输入与解压总量分别最多 64 MiB，索引最多 2 MiB、4096 项。拒绝重叠、加密、符号链接等不支持的成员 |

导出不覆盖、不删除。系统写入中断时，新文件可能不完整，重试需另选名称。预览与归档都不会执行文件内容。使用范围见 [ADR 3](../backlog/decisions/decision-3%20-%20按最小文件能力独立实现-VeloFiles-参考功能.md)。

### 预览格式

- UTF-8 文本最多 32 KiB，在字符边界截断。完整 JSON 校验后保留原文。CSV 和 TSV 最多 20 行、8 列，每格 64 个字符。
- PNG、JPEG、GIF、WebP 生成 PNG 缩略图，最大 420 × 248，按 EXIF 方向调整。输入最多 16 MiB，单边不超过 8192 像素，总计不超过 1600 万像素，解码数据限制为 96 MiB。
- ZIP、DOCX、PPTX、XLSX、EPUB、ODT、ODS 最多展示 24 条索引。OBJ 统计前缀中的顶点和面。此处不排版文档、不渲染三维模型。

完整调用见 [Workbench.tsx](src/Workbench.tsx) 和 [FileViews.tsx](src/FileViews.tsx)。更新上游和复现集成检查时参照[维护说明](../research/UPSTREAM.md)。
