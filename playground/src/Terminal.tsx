import { type Component, cleanup, signal, Text, View, windowSize } from "nsh";
import { Play, RotateCcw, Square, Terminal as TerminalIcon } from "nsh-icon-lucide";
import * as Native from "baldron-nsh-native";
import { Badge, Button, card, color, CopyButton, Field, Glyph, Header, hint, mono, row, Unavailable } from "./ui";

// The released SDK lacks these exports. Describe only the members the demo consumes.
interface TerminalRef {
  write(data: string): void;
  writeRaw(data: Uint8Array): void;
  reset(): void;
  focus(): void;
  screenText(): Promise<string>;
}
interface Pty {
  write(s: string): void;
  read(): Uint8Array;
  resize(cols: number, rows: number): void;
  isAlive(): boolean;
  isDrained?(): boolean;
  dispose(): void;
}
type Props = {
  ref: (node: TerminalRef) => void;
  style: { flex: number };
  testID: string;
  theme: "tokyo-night";
  renderer: "canvas";
  fontSize: number;
  lineHeight: number;
  padding: number;
  scrollback: number;
  clipboardRead: boolean;
  clipboardWrite: boolean;
  autoDetectLinks: boolean;
  onResize: (event: { cols: number; rows: number }) => void;
  onData: (event: { data: string }) => void;
};
const { Ghostty, GhosttyTerminal, LocalPty } = Native as typeof Native & {
  Ghostty?: { version(): string; backend(): string };
  GhosttyTerminal?: Component<Props>;
  LocalPty?: {
    new (cols: number, rows: number): Pty;
    open?(cols: number, rows: number): Promise<Pty>;
  };
};
export const hasGhostty = !!(Ghostty && GhosttyTerminal);

const sample = [
  "\x1b[1;38;5;147mNSH\x1b[0m  /  Ghostty",
  "",
  "\x1b[38;5;79m●\x1b[0m  UTF-8      终端就绪",
  "\x1b[38;5;79m●\x1b[0m  ANSI       \x1b[3mItalic\x1b[0m   \x1b[1mBold\x1b[0m   \x1b[4mUnderline\x1b[0m",
  "\x1b[38;5;79m●\x1b[0m  Palette    " + [147, 111, 80, 83, 221, 215, 211, 176].map((n) => "\x1b[48;5;" + n + "m   ").join("") + "\x1b[0m",
  "",
  "\x1b[38;5;147m❯\x1b[0m ",
].join("\r\n");

export function Terminal() {
  if (!GhosttyTerminal || !Ghostty) return <Unavailable name="Ghostty" />;
  const Surface = GhosttyTerminal;
  const grid = signal({ cols: 80, rows: 24 });
  const live = signal(false);
  const opening = signal(false);
  const line = signal("");
  const error = signal("");
  const capture = signal("");
  let term: TerminalRef | undefined;
  let pty: Pty | undefined;
  let timer: ReturnType<typeof setInterval> | undefined;
  let initial: ReturnType<typeof setTimeout> | undefined;
  let closed = false;

  function reset() {
    error.set("");
    line.set("");
    capture.set("");
    term?.reset();
    if (!pty) term?.write(sample);
  }
  function stop() {
    clearInterval(timer);
    pty?.dispose();
    pty = undefined;
    if (!closed) live.set(false);
  }
  cleanup(() => {
    closed = true;
    clearTimeout(initial);
    stop();
  });
  function poll() {
    if (!pty) return;
    try {
      const data = pty.read();
      if (data.byteLength) term?.writeRaw(data);
      if (!pty.isAlive() && (pty.isDrained?.() ?? !data.byteLength)) {
        // isDrained also has a timeout for shells with surviving writers.
        // Empty the bounded 32-block backlog (8 blocks per read) before
        // disposal, without letting a noisy descendant hold the tab open.
        let extra = data;
        for (let i = 0; i < 4 && extra.byteLength; i++) {
          extra = pty.read();
          if (extra.byteLength) term?.writeRaw(extra);
        }
        const truncated = !!extra.byteLength && !!pty.read().byteLength;
        stop();
        term?.write(truncated ? "\r\n[进程已退出，后续输出已截断]\r\n" : "\r\n[进程已退出]\r\n");
      }
    } catch (e) {
      stop();
      error.set(String(e));
    }
  }
  async function toggle() {
    if (closed || opening()) return;
    if (pty) {
      stop();
      reset();
      return;
    }
    if (!LocalPty) return;
    opening.set(true);
    error.set("");
    try {
      const { cols, rows } = grid();
      const session = typeof LocalPty.open === "function"
        ? await LocalPty.open(cols, rows)
        : new LocalPty(cols, rows);
      if (closed) return session.dispose();
      pty = session;
      if (cols !== grid().cols || rows !== grid().rows) pty.resize(grid().cols, grid().rows);
      live.set(true);
      reset();
      term?.focus();
      timer = setInterval(poll, 25);
    } catch (e) {
      if (closed) return;
      stop();
      error.set(String(e));
    } finally {
      if (!closed) opening.set(false);
    }
  }
  function send(data: string, submitted = false) {
    if (opening() || closed) return;
    clearTimeout(initial);
    try {
      if (pty) pty.write(data);
      else term?.write(data.replace(/\r/g, "\r\n").replace(/\x7f/g, "\b \b"));
      if (submitted) line.set("");
      error.set("");
    } catch (e) {
      error.set(String(e));
    }
  }
  async function readScreen() {
    try {
      const text = await term?.screenText();
      if (!closed) capture.set(text?.trimEnd() || "（空屏）");
    } catch (e) {
      if (!closed) error.set(String(e));
    }
  }
  return (
    <View>
      <Header title="Ghostty 终端" detail="直接在原生终端里输入，或在下方发送一行文本。">
        <View style={{ ...row, gap: 8 }}>
          <Button id="term-reset" icon={RotateCcw} title="重置屏幕" onPress={reset} />
          <Button id="term-toggle" primary={!live()} icon={live() ? Square : Play}
            text={opening() ? "启动中…" : live() ? "结束会话" : "启动本地 Shell"} disabled={!LocalPty || opening()} onPress={toggle} />
        </View>
      </Header>
      <View style={{ gap: 16 }}>
        <View style={{ borderRadius: 15, backgroundColor: "#1A1B26", overflow: "hidden" }}>
          <View style={{ ...row, paddingHorizontal: 19, height: 46, gap: 10, backgroundColor: "#25273D" }}>
            <Glyph icon={TerminalIcon} size={18} color="#BFAEFF" />
            <Text style={{ ...mono, color: "#ECE8FF", flex: 1 }}>{Ghostty.backend()}  {Ghostty.version()}</Text>
            <Text style={{ ...mono, color: "#BCBFD9" }}>{grid().cols} × {grid().rows}</Text>
          </View>
          <View style={{ height: Math.max(230, Math.min(510, windowSize().height - 390)) }}>
            <Surface testID="term-surface" ref={(node) => {
                term = node;
                clearTimeout(initial);
                initial = setTimeout(() => { if (!closed && !pty) { reset(); term?.focus(); } }, 60);
              }} style={{ flex: 1 }} renderer="canvas" theme="tokyo-night" scrollback={2000}
              padding={16} fontSize={15} lineHeight={21} clipboardRead={false} clipboardWrite={false}
              autoDetectLinks={false}
              onResize={({ cols, rows }) => {
                if (!cols || !rows) return;
                queueMicrotask(() => {
                  if (closed || (grid().cols === cols && grid().rows === rows)) return;
                  grid.set({ cols, rows });
                  try { pty?.resize(cols, rows); } catch (e) { error.set(String(e)); }
                });
              }}
              onData={({ data }) => send(data)} />
          </View>
        </View>
        <View style={{ ...card, gap: 13 }}>
          <View style={{ ...row, gap: 10 }}>
            <Badge good={live()} text={live() ? "本地 Shell" : "预览模式"} />
            <Text style={{ ...hint, flex: 1 }}>{live() ? "输入将由本机执行。离开此页即结束会话。"
              : "预览只显示文本。启动 Shell 后才会执行命令。"}</Text>
            <Button text="读取屏幕" id="term-read" onPress={readScreen} />
          </View>
          <View style={{ ...row, gap: 10 }}>
            <Field id="term-line" value={line()} onChange={line.set} placeholder={live() ? "输入一行命令" : "输入预览文本"}
              onSubmit={() => send(line() + "\r", true)} />
            <Button primary text="发送" id="term-send" disabled={opening()} onPress={() => send(line() + "\r", true)} />
          </View>
          <If when={!!error()}><Text style={{ ...hint, color: color.danger }}>{error()}</Text></If>
          <If when={!!capture()}>
            <Text style={{ ...mono, fontSize: 12 }}>{capture()}</Text>
            <CopyButton text="复制屏幕文本" value={capture()} />
          </If>
        </View>
      </View>
    </View>
  );
}
