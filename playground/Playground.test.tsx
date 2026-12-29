import { expect, open, test } from "nsh/test";
import { host, moon } from "./generated/host";

const desktop = () => open("./App.tsx", { width: 1160, height: 790 });
const native = host.modules.find((set) => set.name === "baldron-nsh-native")!.exports;

test("Lucide selection, filtering and reset persist across tabs", async () => {
  const app = await desktop();
  await app.waitFor("id:icon-Rocket");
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
  await app.press("id:term-toggle");
  await app.waitFor("预览模式");
  await app.press("id:term-toggle");
  await app.press("id:tab-icons");
  await app.press("id:tab-terminal");
  await app.waitFor("预览模式");
}, 45000);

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
    expect(host.requireAudio).toBe(false);
    expect(app.texts().some((s) => s.includes("no default output device"))).toBe(true);
    await app.press("id:tab-icons");
    await app.waitFor("id:icon-Rocket");
    return;
  }
  await app.waitFor("0:12");
  await app.press("id:audio-toggle");
  await app.waitFor("已暂停");
  await app.press("id:audio-forward");
  await app.waitUntil(() => app.texts().some((s) => /^0:0[5-9]$/.test(s)));
  await app.press("id:audio-toggle");
  await app.waitFor("播放中");
  await app.press("id:audio-stop");
  await app.waitFor("待播放");
  await app.press("id:audio-url");
  expect(/^http:\/\/127\.0\.0\.1:\d+\/live\.wav$/.test(host.streamUrl)).toBe(true);
  await app.type("id:audio-link", host.streamUrl);
  await app.press("id:audio-start");
  await app.waitFor("播放中");
  await app.waitUntil(() => app.texts().some((s) => /^0:0[1-9]$/.test(s)));
  await app.waitUntil(() => app.texts().some((s) => s.includes("缓冲 ") && s.includes("kHz")));
  await app.press("id:audio-demo-b");
  await app.waitFor("probe-550.wav");
  await app.waitFor("0:12");
  await app.press("id:tab-icons");
  await app.press("id:tab-audio");
  await app.waitFor("待播放");
}, 45000);
