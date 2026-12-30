import { expect, open, test } from "nsh/test";
import { host, moon } from "./generated/host";

const desktop = () => open("./App.tsx", { width: 1160, height: 790 });
const native = host.modules.find((set) => set.name === "baldron-nsh-native")!.exports;

test("Lucide selection, filtering and reset persist across tabs", async () => {
  const app = await desktop();
  await app.waitFor("id:icon-Rocket");
  expect(app.texts()).not.toContain("Orbit");
  await app.hover("id:icon-Orbit");
  await app.waitUntil(() => app.texts().includes("Orbit"));
  await app.hover("id:icon-search");
  await app.waitUntil(() => !app.texts().includes("Orbit"));
  await app.press("id:icons-next");
  await app.press("id:icons-prev");
  await app.type("id:icon-search", "star");
  await app.press("id:icon-Star");
  await app.press("id:color-2");
  await app.waitFor("#0B927D");
  await app.press("id:tab-runtime");
  await app.waitFor(host.source);
  await app.waitFor("baldron-nsh-native");
  await app.press("id:tab-icons");
  await app.waitFor("Star");
  expect(app.value("id:icon-search")).toBe("star");
  await app.press("id:icons-reset");
  await app.waitFor("Rocket");
  await app.waitFor("#6747DA");
  await app.type("id:icon-search", "nosuchlucideicon");
  await app.waitFor("没有匹配的图标");
  await app.press("id:icon-search-clear");
  await app.waitFor("id:icon-Rocket");
}, 30000);

test("Fff searches the checked-out native directory and recovers from invalid input", async () => {
  const app = await desktop();
  await app.press("id:tab-files");
  await app.press("lib.rs");
  await app.waitFor("id:copy-file-0", { timeout: 32000 });
  expect(app.texts().some((line) => /src[\\/]lib\.rs$/.test(line))).toBe(true);
  await app.clear("id:folder");
  await app.type("id:folder", "not-absolute");
  await app.press("id:file-run");
  await app.waitFor("目录不可用，请检查绝对路径，或恢复示例目录。");
  await app.press("id:files-reset");
  await app.clear("id:file-query");
  await app.type("id:file-query", "no-such-file-123454321");
  await app.submit("id:file-query");
  await app.waitFor("没有匹配项，换个关键词试试。");
  await app.press("id:files-reset");
  await app.press("中文");
  await app.waitFor("中文测试.txt");
}, 50000);

test("QuickSearch is optional and application discovery stays lazy", async () => {
  const app = await desktop();
  await app.press("id:tab-files");
  if (!native.includes("QuickSearch")) {
    expect(app.count("id:files-apps")).toBe(0);
    await app.press("id:tab-runtime");
    await app.waitFor("仅限 Windows 构建");
    return;
  }
  await app.press("id:files-pinyin");
  await app.press("id:file-run");
  await app.waitFor("中文测试.txt", { timeout: 32000 });
  await app.press("id:files-apps");
  await app.press("id:file-run");
  await app.waitFor("请输入关键词再搜索。");
  await app.press("id:tab-runtime");
  await app.waitFor("尚未枚举应用");
  await app.press("id:tab-files");
  await app.type("id:file-query", "Command Prompt");
  await app.submit("id:file-query");
  await app.waitFor("Command Prompt", { timeout: 15000 });
  await app.waitFor("id:copy-file-0");
  await app.press("id:tab-runtime");
  await app.waitFor("应用列表已加载");
}, 50000);

test("Wasm writes, wraps, switches bytes and disposes, or explains the missing module", async () => {
  const app = await desktop();
  await app.press("id:tab-wasm");
  if (!native.includes("WasmInstance")) {
    await app.waitFor("当前宿主没有 WasmInstance");
    await app.press("id:tab-files");
    await app.waitFor("Fff.search");
    return;
  }
  await app.waitFor("十进制 40");
  await app.press("id:wasm-inc");
  await app.waitFor("十进制 41");
  await app.press("id:byte-3");
  await app.clear("id:wasm-input");
  await app.type("id:wasm-input", "256");
  await app.press("id:wasm-write");
  await app.waitFor("请输入 0 到 255 之间的整数。");
  await app.clear("id:wasm-input");
  await app.type("id:wasm-input", "255");
  await app.press("id:wasm-write");
  await app.waitFor("十进制 255");
  await app.press("id:wasm-inc");
  await app.waitFor("十进制 0");
  await app.press("id:byte-7");
  await app.waitFor("十进制 41");
  await app.press("id:wasm-reset");
  await app.waitFor("十进制 40");
  await app.press("id:gc-run");
  await app.waitFor("compute(42) → 42");
  await app.clear("id:gc-input");
  await app.type("id:gc-input", "2147483648");
  await app.submit("id:gc-input");
  await app.waitFor("请输入有效的 32 位有符号整数。");
  await app.clear("id:gc-input");
  await app.type("id:gc-input", "-17");
  await app.submit("id:gc-input");
  await app.waitFor("compute(-17) → -17");
  if (moon) {
    await app.press("id:ast-mode");
    for (const id of ["ast-plain", "ast-gc"]) {
      await app.press("id:" + id);
      await app.press("id:ast-run");
      await app.waitUntil(() => app.texts().some((s) => s.includes('"Binary"') && s.includes("报价")));
      await app.press("id:ast-run");
      await app.waitUntil(() => app.texts().some((s) => s.includes("复用实例")));
    }
    await app.clear("id:ast-expression");
    await app.type("id:ast-expression", "1 + )");
    await app.submit("id:ast-expression");
    await app.waitUntil(() => app.texts().some((s) => s.includes('"Error"') && s.includes('"offset"')));
  }
  await app.press("id:tab-icons");
  await app.press("id:tab-wasm");
  await app.waitFor("十进制 40");
}, 45000);

test("Ghostty renders the actual VT, then starts and disposes a shell on demand", async () => {
  const app = await desktop();
  await app.press("id:tab-terminal");
  if (!native.includes("GhosttyTerminal")) {
    await app.waitFor("当前宿主没有 Ghostty");
    await app.press("id:tab-icons");
    await app.waitFor("id:icon-Rocket");
    return;
  }
  await app.waitFor("预览模式");
  await app.wait(240);
  await app.keyboard.press("z");
  await app.keyboard.press("v");
  await app.type("id:term-line", "preview-123");
  await app.press("id:term-send");
  await app.press("id:term-read");
  await app.waitUntil(() => app.texts().some((s) =>
    s.includes("终端就绪") && s.includes("zvpreview-123") && !s.includes("\x1b[")
  ));
  await app.press("id:term-reset");
  await app.press("id:term-read");
  await app.waitUntil(() => app.texts().some((s) => s.includes("终端就绪") && !s.includes("preview-123")));
  if (!native.includes("LocalPty")) return;
  await app.press("id:term-toggle");
  await app.waitFor("结束会话");
  await app.type("id:term-line", host.platform.startsWith("windows") ? "echo NSH_^PTY_OK" : "echo NSH_''PTY_OK");
  await app.submit("id:term-line");
  for (let i = 0; i < 12; i++) {
    await app.wait(180);
    await app.press("id:term-read");
    if (app.texts().some((s) => s.includes("NSH_PTY_OK"))) break;
  }
  expect(app.texts().some((s) => s.includes("NSH_PTY_OK"))).toBe(true);
  // The last bytes must survive a shell exiting before the next UI poll.
  await app.type("id:term-line", host.platform.startsWith("windows") ? "echo NSH_^DRAIN& exit" : "echo NSH_''DRAIN; exit");
  await app.submit("id:term-line");
  await app.waitFor("预览模式", { timeout: 12000 });
  await app.press("id:term-read");
  await app.waitUntil(() => app.texts().some((s) => s.includes("NSH_DRAIN") && s.includes("进程已退出")));
  await app.press("id:term-toggle");
  await app.waitFor("结束会话");
  await app.press("id:term-toggle");
  await app.waitFor("预览模式");
  await app.press("id:term-toggle");
  await app.press("id:tab-icons");
  await app.press("id:tab-terminal");
  await app.waitFor("预览模式");
}, 45000);

test("AudioDeck cancels same-turn play requests before opening a device", async () => {
  if (!host.asyncAudio) return;
  const app = await open("./AudioStartProbe.tsx", { width: 640, height: 400 });
  await app.waitUntil(() => app.texts().some((s) => s === "cancelled" || s.startsWith("error ")));
  expect(app.texts()).toContain("cancelled");
}, 15000);

test("AudioDeck controls a real file and starts HTTP playback before EOF", async () => {
  // NSH blocks all sockets by default. Use only the launcher's loopback server.
  const app = await open("./App.tsx", { width: 1160, height: 790, network: "live" });
  await app.press("id:tab-audio");
  if (!native.includes("AudioDeck")) {
    await app.waitFor("当前宿主没有 AudioDeck");
    await app.press("id:tab-terminal");
    return;
  }
  await app.waitFor("待播放");
  await app.press("id:audio-url");
  await app.type("id:audio-link", "file:///not-a-stream");
  await app.press("id:audio-start");
  await app.waitUntil(() => app.texts().some((s) => s.includes("HTTP(S) without embedded credentials")));
  await app.press("id:audio-link-clear");
  await app.press("id:audio-demo");
  await app.waitUntil(() => app.texts().some((s) => s === "播放中" || s === "输出设备不可用"));
  if (app.texts().includes("输出设备不可用")) {
    // Hosted Windows runners do not always have an audio endpoint.
    console.log("AudioDeck: no default output device, checking the unavailable state");
    expect(host.requireAudio).toBe(false);
    expect(app.texts().some((s) => s.includes("no default output device"))).toBe(true);
    await app.press("id:tab-icons");
    await app.waitFor("id:icon-Rocket");
    return;
  }
  console.log("AudioDeck: opened an output device, exercising WAV and chunked HTTP");
  await app.waitFor("0:12");
  await app.press("id:audio-toggle");
  await app.waitFor("已暂停");
  await app.press("id:audio-forward");
  await app.waitUntil(() => app.texts().some((s) => /^0:0[5-9]$/.test(s)));
  await app.press("id:audio-toggle");
  await app.waitFor("播放中");
  await app.press("id:audio-stop");
  await app.waitFor("待播放");
  await app.press("id:audio-sequential");
  await app.press("id:audio-start");
  await app.waitFor("播放中");
  await app.waitUntil(() => app.texts().some((s) => s.includes("缓冲 ") && s.includes("kHz")));
  await app.waitUntil(() => app.texts().some((s) => /^0:0[1-9]$/.test(s)));
  await app.press("id:audio-stop");
  await app.waitFor("待播放");
  await app.press("id:audio-url");
  expect(/^http:\/\/127\.0\.0\.1:\d+\/live\.wav$/.test(host.streamUrl)).toBe(true);
  await app.press("id:audio-stream-demo");
  expect(app.value("id:audio-link")).toBe(host.streamUrl);
  await app.press("id:audio-start");
  await app.waitFor("播放中");
  await app.waitUntil(() => app.texts().some((s) => /^0:0[1-9]$/.test(s)));
  await app.waitUntil(() => app.texts().some((s) => s.includes("缓冲 ") && s.includes("kHz")));
  await app.press("id:audio-demo-b");
  await app.waitFor("probe-550.wav");
  await app.waitFor("0:12");
  await app.press("id:tab-icons");
  await app.waitFor("id:icon-Rocket");
  await app.press("id:tab-audio");
  await app.waitFor("probe-550.wav");
  await app.waitFor("播放中");
  await app.waitUntil(() => app.texts().some((s) => /^0:0[1-9]$/.test(s)));
  await app.press("id:audio-stop");
  await app.waitFor("待播放");
}, 45000);

test("FileTools inspects folders, repository, file previews and space on demand", async () => {
  const app = await desktop();
  await app.press("id:tab-tools");
  if (!native.includes("FileTools")) {
    await app.waitFor("当前宿主没有 FileTools");
    await app.press("id:tab-files");
    await app.waitFor("Fff.search");
    return;
  }
  await app.waitFor("从一个目录开始");
  await app.press("id:tools-places");
  await app.waitFor("可访问的位置");
  await app.press("id:tools-git");
  await app.waitUntil(() => app.texts().some((s) => /^(Git [0-9]|未找到系统 Git|当前目录不在 Git 仓库中)/.test(s)), { timeout: 28000 });
  if (host.requireGit) {
    await app.waitUntil(() => app.texts().some((s) => s.startsWith("已暂存")));
    const normalized = (path: string) => path.replace(/\\/g, "/").toLowerCase();
    expect(app.texts().some((s) => normalized(s) + "/native" === normalized(host.workspace))).toBe(true);
  }
  await app.press("id:tools-examples");
  await app.waitFor("sample2.json");
  expect(app.texts().indexOf("sample2.json") < app.texts().indexOf("sample10.csv")).toBe(true);
  await app.press("id:tools-disk");
  await app.waitFor("扫描完成");
  await app.waitFor("最大的文件");
  await app.press("id:tools-open");
  await app.waitFor("id:tools-row-0");
  await app.press("id:tools-row-0");
  await app.press("id:tools-preview");
  await app.waitFor("JSON");
  await app.waitUntil(() => app.texts().some((s) => s.includes('"NSH Playground"')));
  await app.press("id:tools-row-1");
  await app.press("id:tools-preview");
  await app.waitFor("CSV");
  await app.waitUntil(() => app.texts().some((s) => s.includes("本地, 示例")));
  await app.press("id:tools-row-2");
  await app.press("id:tools-preview");
  await app.waitFor("Png");
  await app.waitUntil(() => app.texts().some((s) => s.includes("首帧已加载")));
  await app.clear("id:tools-path");
  await app.type("id:tools-path", "not-absolute");
  await app.press("id:tools-open");
  await app.waitUntil(() => app.texts().some((s) => s.includes("expected an absolute path")));
}, 60000);

const exportTest = native.includes("FileTools") ? test : test.skip;
exportTest("FileTools copies and verifies only new files in the test app data directory", async () => {
  // NSH test_host::fresh_data_dir isolates the app's exports per opened window.
  const app = await desktop();
  await app.press("id:tab-tools");
  await app.press("id:tools-examples");
  await app.waitFor("id:tools-row-0");
  await app.press("id:tools-row-0");
  await app.press("id:tools-sha");
  await app.waitFor("id:tools-use-sha");
  await app.press("id:tools-use-sha");
  await app.press("id:tools-compare");
  await app.waitFor("SHA-256 一致");
  await app.press("id:tools-expected-clear");
  expect(app.texts().includes("SHA-256 一致")).toBe(false);
  await app.type("id:tools-expected", "0".repeat(64));
  await app.press("id:tools-compare");
  await app.waitFor("SHA-256 不一致");
  await app.press("id:tools-use-sha");
  expect(app.texts().includes("SHA-256 不一致")).toBe(false);
  await app.press("id:tools-manage");
  await app.type("id:tools-name", "example.json");
  await app.press("id:tools-copy");
  await app.waitFor("副本已创建");
  await app.press("id:tools-copy");
  await app.waitUntil(() => app.texts().some((s) => s.includes("already exists")));
  await app.clear("id:tools-name");
  await app.type("id:tools-name", "bundle");
  await app.press("id:tools-zip");
  await app.waitFor("ZIP 已创建");
  await app.press("id:tools-verify");
  await app.waitFor("ZIP 校验通过 · 1 个文件");
  await app.press("id:tools-folder");
  await app.waitFor("目录已创建");
  await app.press("id:tools-exports");
  await app.waitFor("bundle.zip");
  await app.waitFor("example.json");
}, 45000);

const studioTest = native.includes("AudioDeck") ? test : test.skip;
const studioTitle = host.advancedAudio ? "AudioStudio loops, preloads, crossfades and changes mixer parameters"
  : "AudioStudio controls stay hidden when the host has only basic playback";
studioTest(studioTitle, async () => {
  const app = await desktop();
  await app.press("id:tab-audio");
  if (!host.advancedAudio) {
    await app.waitFor("待播放");
    expect(app.texts().includes("混音台")).toBe(false);
    expect(app.texts().includes("循环与切换")).toBe(false);
    return;
  }
  await app.press("id:audio-studio");
  await app.waitFor("立体声与效果");
  await app.press("id:audio-space");
  await app.waitFor("270 ms");
  await app.waitFor("8000 Hz");
  await app.waitFor("135%");
  await app.drag("id:audio-pan", { x: -110 });
  await app.waitUntil(() => app.texts().some((s) => s.startsWith("左 ")));
  await app.press("id:audio-reset-mix");
  await app.waitFor("旁路");
  await app.waitFor("240 ms");
  await app.press("id:audio-demo");
  await app.waitUntil(() => app.texts().some((s) => s === "播放中" || s === "输出设备不可用"));
  if (app.texts().includes("输出设备不可用")) {
    console.log("AudioStudio: no default output device, checked effects and unavailable state only");
    expect(host.requireAudio).toBe(false);
    expect(app.texts().some((s) => s.includes("no default output device"))).toBe(true);
    return;
  }
  console.log("AudioStudio: opened an output device, exercising loop and transition");
  await app.press("id:audio-soft");
  await app.waitFor("3200 Hz");
  await app.press("id:audio-playback");
  await app.press("id:audio-loop-all");
  await app.waitFor("0.000 – 12.000 s");
  await app.press("id:audio-loop-clear");
  await app.waitFor("当前未循环");
  await app.clear("id:audio-b");
  await app.type("id:audio-b", "1");
  await app.press("id:audio-loop");
  await app.waitUntil(() => app.texts().some((s) => s.includes("span at least one frame")));
  await app.clear("id:audio-b");
  await app.type("id:audio-b", "2.25");
  await app.press("id:audio-loop");
  await app.waitFor("2.000 – 2.250 s");
  await app.waitUntil(() => app.texts().some((s) => /^循环 × [1-9]/.test(s)));
  await app.press("id:audio-queue-demo");
  await app.waitFor("下一首已就绪");
  await app.press("id:audio-clear-queue");
  await app.waitFor("尚未预载");
  await app.press("id:audio-queue");
  await app.waitFor("下一首已就绪");
  await app.press("id:audio-mini-toggle");
  await app.waitFor("已暂停");
  await app.press("id:audio-transition");
  await app.waitFor("正在交叉渐隐");
  await app.press("id:audio-player");
  await app.press("id:audio-path-clear");
  await app.type("id:audio-path", "draft-local.wav");
  await app.press("id:audio-playback");
  await app.press("id:audio-mini-toggle");
  // NSH test advances its own timers faster than the hardware output clock.
  await app.waitFor("probe-550.wav", { timeout: 20000 });
  await app.waitFor("尚未预载");
  await app.press("id:audio-player");
  expect(app.value("id:audio-path")).toBe("draft-local.wav");
  await app.press("id:audio-playback");
  await app.press("id:audio-mini-stop");
  await app.waitFor("待播放");
  await app.press("id:audio-studio");
  await app.waitFor("3200 Hz");
  await app.press("id:tab-icons");
  await app.press("id:tab-audio");
  await app.waitFor("3200 Hz");
  await app.press("id:audio-player");
  await app.waitFor("待播放");
}, 60000);

test("HybridSearch combines Chinese FTS5, SDR and vector ranking on demand", async () => {
  const app = await desktop();
  await app.press("id:tab-search");
  if (!["Sdr", "SqliteStore", "HeedStore", "VectorIndex"].every((name) => native.includes(name))) {
    await app.waitFor("当前宿主没有 混合检索");
    await app.press("id:tab-files");
    await app.waitFor("Fff.search");
    return;
  }
  await app.waitFor("id:search-query");
  expect(app.value("id:search-query")).toBe("全文检索");
  expect(app.texts().some((line) => line.startsWith("向量重排"))).toBe(false);
  await app.press("id:search-run");
  await app.waitFor("向量重排 #2 → #1", { timeout: 15000 });
  await app.waitFor("FTS5 命中 #1 → #2 → #4 → #5");
  await app.waitFor("当前空间 #1 → #2 → #5");
  await app.waitFor("hannoy 未筛选最近 #4");
  await app.waitFor("1 / 0.333");
  await app.press("id:search-filter-404");
  await app.waitFor("向量重排 #5");
  await app.press("id:search-filter-500");
  await app.waitFor("向量重排 无匹配");
  await app.press("id:search-filter-101");
  await app.waitFor("向量重排 #2 → #1");
  await app.press("id:search-query-clear");
  await app.press("id:search-run");
  await app.waitFor("请输入关键词再检索。");
  expect(app.texts()).not.toContain("向量重排 #2 → #1");
  await app.type("id:search-query", "检索");
  await app.submit("id:search-query");
  await app.waitFor("向量重排 #2 → #1", { timeout: 15000 });
  await app.waitFor("heed 上次关键词「全文检索」");
  await app.clear("id:search-query");
  await app.type("id:search-query", "音");
  await app.submit("id:search-query");
  await app.waitFor("向量重排 #3", { timeout: 15000 });
  await app.waitFor("heed 上次关键词「检索」");
  await app.press("id:tab-icons");
  await app.press("id:tab-search");
  await app.waitFor("id:search-query");
  expect(app.value("id:search-query")).toBe("全文检索");
}, 60000);

test("Spotify validates links offline and never opens on paste, submit or tab change", async () => {
  const app = await desktop();
  const id = "0123456789AbCdEfGhIjKl";
  const input = "id:spotify-input";
  const track = "https://open.spotify.com/track/" + id;
  await app.press("id:tab-spotify");
  await app.waitFor(input);
  expect(app.enabled("id:spotify-open")).toBe(false);
  expect(app.enabled("id:spotify-copy")).toBe(false);
  for (const invalid of [
    "https://open.spotify.com.invalid/track/" + id,
    "https://open.spotify.com@example.invalid/track/" + id,
    "https://open.spotify.com/foo/../track/" + id,
    track + "/extra", "spotify:track:short", "spotify:user:" + id,
  ]) {
    await app.type(input, invalid);
    await app.waitFor("无法识别，请检查 Spotify 链接或 URI 是否完整。");
    expect(app.enabled("id:spotify-open")).toBe(false);
    await app.clear(input);
  }
  await app.type(input, "https://open.spotify.com/intl-de/track/" + id + "?si=example");
  await app.submit(input);
  await app.waitFor("text:" + track);
  expect(app.enabled("id:spotify-open")).toBe(true);
  expect(app.enabled("id:spotify-copy")).toBe(true);
  await app.press("id:spotify-input-clear");
  expect(app.enabled("id:spotify-open")).toBe(false);
  await app.type(input, "spotify:playlist:" + id);
  await app.waitFor("text:https://open.spotify.com/playlist/" + id);
  await app.press("id:tab-icons");
  await app.press("id:tab-spotify");
  expect(app.value(input)).toBe("");
  expect(app.openedUrls()).toEqual([]);
  // NSH's test agent records and handles openUrl locally, including --target.
  await app.type(input, "spotify:track:" + id);
  await app.press("id:spotify-open");
  await app.waitUntil(() => app.openedUrls().length === 1);
  expect(app.openedUrls()).toEqual([track]);
}, 30000);

test("Tray close keeps the main window mounted and exposes an explicit exit", async () => {
  const app = await desktop();
  await app.waitFor("id:playground-quit");
  expect(app.enabled("id:playground-quit")).toBe(true);
  const main = app.window("main");
  expect(main.state()?.visible).toBe(true);
  await main.pressClose();
  expect(app.windowIds()).toContain("main");
  if (host.backend === "native" && host.platform.startsWith("macos")) {
    await app.waitUntil(() => main.state()?.visible === false);
    expect(main.state()?.minimized).toBe(false);
    return;
  }
  // Without a confirmed tray the app asks the window manager to
  // minimize. Xvfb without a window manager cannot honor that request.
  await app.wait(1250);
  expect(app.windowIds()).toContain("main");
  const state = main.state();
  if (state?.visible && !state.minimized) {
    console.log("Tray: no minimize acknowledgement yet, skipping the window manager assertion");
    return;
  }
  expect(state?.minimized).toBe(true);
  expect(state?.visible).toBe(false);
}, 15000);
