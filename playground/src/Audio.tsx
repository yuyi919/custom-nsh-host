import { cleanup, signal, Text, View } from "nsh";
import { Application } from "nsh/desktop";
import { Range, Playback, Studio, type Advanced, type Controls } from "./AudioControls";
import { AudioLines, Disc3, FileAudio, Headphones, Link, Pause, Play, Radio, Repeat, SkipBack, SkipForward, SlidersHorizontal, Square, Volume2 } from "nsh-icon-lucide";
import * as Native from "baldron-nsh-native";
import { host } from "../generated/host";
import { Badge, Button, card, center, color, Field, Glyph, Header, hint, label, mono, row, stacked, Unavailable } from "./ui";

// Keep the page loadable on older hosts. The installed SDK supplies the actual declarations.
interface Status extends Partial<Advanced> {
  state: string;
  error: string;
  position: number;
  duration: number;
  buffered: number;
  volume: number;
  peak: number;
  rate: number;
  seekable: boolean;
  streaming: boolean;
}
export interface Deck extends Partial<Controls> {
  playFile(path: string): void;
  streamFile(path: string): void;
  playUrl(url: string): void;
  playFileAsync?(path: string): Promise<void>;
  streamFileAsync?(path: string): Promise<void>;
  playUrlAsync?(url: string): Promise<void>;
  pause(): void;
  resume(): void;
  seek(seconds: number): void;
  setVolume(volume: number): void;
  stop(): void;
  status(): Status;
  dispose(): void;
}
const { AudioDeck } = Native as typeof Native & { AudioDeck?: new () => Deck };
export const hasAudio = !!AudioDeck;
const names: Record<string, string> = {
  stopped: "待播放", playing: "播放中", loading: "解码中", paused: "已暂停", buffering: "缓冲中", ended: "已结束", error: "播放失败",
};

function clock(seconds: number) {
  return Math.floor(seconds / 60) + ":" + String(Math.floor(seconds % 60)).padStart(2, "0");
}

function localPath(uri: string) {
  const url = new URL(uri);
  if (url.protocol !== "file:" || url.hostname) throw Error("请拖入本地文件");
  const path = decodeURIComponent(url.pathname);
  return host.platform.startsWith("windows") ? path.replace(/^\/(\w:)/, "$1").replace(/\//g, "\\") : path;
}

export function Audio() {
  if (!AudioDeck) return <Unavailable name="AudioDeck" />;
  const deck: Deck = new AudioDeck();
  const state = signal<Status>(deck.status());
  const mode = signal<"player" | "playback" | "studio">("player");
  const advanced = !!state().mix && typeof deck.setMix === "function" && typeof deck.queueFile === "function";
  const controls = deck as Deck & Controls;
  const details = () => state() as Status & Advanced;
  let loadedFile = "";
  const staged = signal("");
  const nextPath = signal("");
  const remote = signal(false);
  const sequential = signal(false);
  const file = signal("");
  const url = signal("");
  const title = signal("选择音源");
  const problem = signal("");
  const outputMissing = signal(false);
  const peaks = signal<number[]>(Array(48).fill(0));
  const running = () => ["playing", "buffering", "loading"].includes(state().state);
  const active = () => running() || state().state === "paused";
  const available = () => remote() ? url().trim() : file().trim();
  const currentTime = () => Math.min(state().duration, state().position);
  const report = (err: unknown) => {
    const reason = String(err);
    outputMissing.set(/Audio: (no default output device|output configuration unavailable|cannot open output|cannot start output)/.test(reason));
    problem.set(reason);
  };
  function refresh() {
    const value = deck.status();
    if (staged() && value.trackId !== state().trackId && value.state !== "stopped") {
      // Changing the playing title must not discard the user's next draft.
      if (!remote() && !sequential() && file() === loadedFile) file.set(staged());
      loadedFile = staged();
      title.set(staged().split(/[\\/]/).pop() || "本地音频");
      staged.set("");
    }
    state.set(value);
    if (value.state === "playing" || value.state === "buffering") {
      peaks.set([...peaks().slice(1), Math.min(1, Math.sqrt(value.peak * 5))]);
    }
  }
  const timer = setInterval(() => {
    if (active() || state().queueState === "loading" || state().queueState === "ready") {
      try { refresh(); } catch (e) { report(e); }
    }
  }, 160);
  const opening = signal(false);
  let request = 0;
  let closed = false;
  function release() {
    if (closed) return;
    closed = true;
    clearInterval(timer);
    deck.dispose();
  }
  cleanup(Application.on("quit", release));
  cleanup(release);
  function command(action: () => void) {
    try {
      problem.set("");
      outputMissing.set(false);
      action();
      refresh();
    } catch (e) { report(e); }
  }
  async function start() {
    if (closed) return;
    const src = available();
    if (!src) return report(Error(remote() ? "请输入 HTTP(S) 音频直链" : "请选择本地音频文件"));
    const network = remote();
    const local = file();
    const id = ++request;
    problem.set("");
    outputMissing.set(false);
    opening.set(true);
    try {
      if (network) {
        if (deck.playUrlAsync) await deck.playUrlAsync(src);
        else deck.playUrl(src);
      } else if (sequential()) {
        if (deck.streamFileAsync) await deck.streamFileAsync(src);
        else deck.streamFile(src);
      } else {
        if (deck.playFileAsync) await deck.playFileAsync(src);
        else deck.playFile(src);
      }
      if (closed || id !== request) return;
      title.set(network ? new URL(src).hostname : src.split(/[\\/]/).pop() || "本地音频");
      loadedFile = network ? "" : local;
      staged.set("");
      peaks.set(Array(48).fill(0));
      refresh();
    } catch (e) {
      if (!closed && id === request) report(e);
    } finally {
      if (!closed && id === request) opening.set(false);
    }
  }
  function sample(index: number) {
    remote.set(false);
    sequential.set(false);
    file.set(host.clips[index]);
    start();
  }
  function toggle() {
    if (running()) command(() => deck.pause());
    else if (state().state === "paused" || (state().state === "ended" && state().seekable)) command(() => deck.resume());
    else start();
  }
  function seek(v: number) {
    command(() => deck.seek(Math.max(0, Math.min(state().duration, v))));
  }
  function stop() {
    request++;
    opening.set(false);
    command(() => deck.stop());
    peaks.set(Array(48).fill(0));
    staged.set("");
    title.set("选择音源");
  }
  function drop(uris: string[]) {
    if (closed || !uris.length) return;
    try {
      if (mode() === "playback") {
        nextPath.set(localPath(uris[0]));
        return;
      }
      file.set(localPath(uris[0]));
      mode.set("player");
      remote.set(false);
      problem.set("");
    } catch (e) { report(e); }
  }

  function queue(path: string) {
    command(() => {
      controls.queueFile(path);
      staged.set(path);
      nextPath.set(path);
    });
  }
  function clearQueue() {
    command(() => { controls.clearQueue(); staged.set(""); });
  }

  return (
    <View onFileDrop={({ uris }) => drop(uris)}>
      <Header title="音频播放" detail="播放本地文件或在线直链。切换页面、隐藏或最小化窗口后仍会继续播放。">
        <View style={{ ...row, gap: 8 }}>
          <Button id="audio-demo" text="测试音 A" icon={AudioLines} onPress={() => sample(0)} />
          <Button id="audio-demo-b" text="测试音 B" onPress={() => sample(1)} />
        </View>
      </Header>
      <View style={{ gap: 16 }}>
        <If when={advanced}>
          <View style={{ ...row, gap: 8 }}>
            <Button id="audio-player" text="播放" icon={Disc3} selected={mode() === "player"} onPress={() => mode.set("player")} />
            <Button id="audio-playback" text="循环与切换" icon={Repeat} selected={mode() === "playback"} onPress={() => mode.set("playback")} />
            <Button id="audio-studio" text="混音台" icon={SlidersHorizontal} selected={mode() === "studio"} onPress={() => mode.set("studio")} />
            <View style={{ flex: 1 }} />
            <If when={!!state().looping}><Badge text={"循环 × " + state().loopCount} good /></If>
            <If when={state().queueState === "ready"}><Badge text="已预载" /></If>
          </View>
        </If>
        <If when={mode() === "player"}>
          <View style={{ ...card, gap: 14 }}>
            <View style={{ ...row, gap: 8 }}>
              <Button id="audio-file" text="本地文件" icon={FileAudio} selected={!remote()} onPress={() => remote.set(false)} />
              <Button id="audio-url" text="在线流媒体" icon={Radio} selected={remote()} onPress={() => remote.set(true)} />
              <View style={{ flex: 1 }} />
              <If when={remote() && !!host.streamUrl}>
                <Button id="audio-stream-demo" text="填入测试流" onPress={() => url.set(host.streamUrl)} />
              </If>
              <If when={!remote()}>
                <Button id="audio-sequential" text={sequential() ? "顺序播放" : "完整解码"}
                  selected={sequential()} onPress={() => sequential.set(!sequential())} />
              </If>
            </View>
            <View style={{ ...row, gap: 12 }}>
              <If when={remote()}>
                <Field id="audio-link" icon={Link} value={url()} placeholder="https://…  输入音频直链" clearable
                  onChange={url.set} onSubmit={start} />
              </If>
              <If when={!remote()}>
                <Field id="audio-path" value={file()} icon={FileAudio} placeholder="拖入音频文件，或粘贴绝对路径" clearable
                  onChange={file.set} onSubmit={start} />
              </If>
              <Button id="audio-start" primary text="载入播放" icon={Play} onPress={start} disabled={!available()} />
            </View>
            <Text style={hint}>{remote() ? "HTTP(S) 音频直链，解码队列最多 3 秒，输出队列最多 0.5 秒。暂不支持重定向、播放列表、MP4 和定位。"
              : sequential() ? "长录音按顺序播放，解码队列最多 3 秒，输出队列最多 0.5 秒。定位和循环需要完整解码。"
              : "支持 MP3、FLAC、WAV、Ogg Vorbis、AAC / M4A。解码上限为 256 MiB，长录音可选顺序播放。"}</Text>
          </View>
          <View style={{ ...card, padding: 0, gap: 0, overflow: "hidden" }}>
            <View style={{ backgroundColor: "#202038", padding: 22, gap: 20 }}>
              <View style={{ ...row, gap: 14 }}>
                <View style={{ ...center, width: 48, height: 48, borderRadius: 13, backgroundColor: "#3E3766" }}>
                  <Glyph icon={Headphones} size={26} color="#D8CFFF" />
                </View>
                <View style={{ flex: 1, gap: 5, minWidth: 0 }}>
                  <Text style={{ numberOfLines: 1, color: "#FCFBFF", fontSize: 18, fontWeight: 600 }}>{title()}</Text>
                  <Text style={{ ...mono, color: "#C2BEDC", fontSize: 12 }}>{state().rate ?
                    (state().rate / 1000) + " kHz   /   " + (state().streaming ? "缓冲 " + state().buffered.toFixed(1) + " s" : "PCM") :
                    "Symphonia   /   CPAL"}</Text>
                </View>
                <Badge text={opening() ? "正在载入…" : names[state().state] ?? state().state} good={!opening() && state().state === "playing"} />
              </View>
              <View style={{ ...row, height: 58, gap: 4 }} accessibilityLabel="最近 7.7 秒的输出峰值">
                <Each of={peaks()}>{(v) => (
                  <View style={{ flex: 1, height: 4 + Math.round(v() * 54), borderRadius: 4,
                    backgroundColor: v() > 0.82 ? "#79D4CB" : v() > 0 ? "#B8A3FF" : "#514E70" }} />
                )}</Each>
              </View>
            </View>
            <View style={{ padding: 22, gap: 12 }}>
              <View style={{ ...row, gap: 12 }}>
                <Text style={mono}>{clock(state().position)}</Text>
                <If when={state().seekable}>
                  <Range id="audio-seek" title="播放位置" disabled={!!state().transitioning} min={0} max={Math.max(0.001, state().duration)}
                    step={0.01} value={currentTime()} onChange={seek} />
                </If>
                <If when={!state().seekable}>
                  <View style={{ flex: 1, height: 4, borderRadius: 2, backgroundColor: color.line }} />
                </If>
                <Text style={mono}>{state().seekable ? clock(state().duration) : "–:––"}</Text>
              </View>
              <View style={{ flexDirection: stacked() ? "column" : "row", gap: 20 }}>
                <View style={{ ...row, gap: 9 }}>
                  <Button id="audio-back" icon={SkipBack} title="后退 5 秒" disabled={!state().seekable || !!state().transitioning} onPress={() => seek(currentTime() - 5)} />
                  <Button id="audio-toggle" primary icon={running() ? Pause : Play} text={running() ? "暂停" : state().state === "paused" ? "继续" : "播放"}
                    disabled={opening() || (!active() && !available())} onPress={toggle} />
                  <Button id="audio-forward" icon={SkipForward} title="前进 5 秒" disabled={!state().seekable || !!state().transitioning} onPress={() => seek(currentTime() + 5)} />
                  <Button id="audio-stop" icon={Square} title="停止并释放" disabled={!opening() && state().state === "stopped"} onPress={stop} />
                </View>
                <View style={{ flex: stacked() ? "none" : 1 }} />
                <View style={{ ...row, gap: 10, width: stacked() ? "100%" : 230 }}>
                  <Glyph icon={Volume2} color={color.muted} />
                  <Range id="audio-volume" title="音量" min={0} max={100} step={1} value={Math.round(state().volume * 100)}
                    onChange={(value) => command(() => deck.setVolume(value / 100))} />
                  <Text style={{ ...hint, width: 42 }}>{Math.round(state().volume * 100)}%</Text>
                </View>
              </View>
            </View>
          </View>
        </If>
        <If when={mode() !== "player"}>
          <View style={{ ...row, padding: 16, gap: 12, borderRadius: 14, backgroundColor: "#202038" }}>
            <Button id="audio-mini-toggle" primary icon={running() ? Pause : Play} title={running() ? "暂停" : "播放"}
              disabled={opening() || (!active() && !available())} onPress={toggle} />
            <View style={{ flex: 1, minWidth: 0, gap: 5 }}>
              <Text style={{ ...label, color: "#FFFFFF", numberOfLines: 1 }}>{title()}</Text>
              <Text style={{ ...mono, fontSize: 12, color: "#C7C5DD" }}>{clock(state().position) + " / " +
                (state().seekable ? clock(state().duration) : "–:––") + (state().rate ? "   ·   " + state().rate + " Hz" : "")}</Text>
            </View>
            <If when={!stacked()}>
              <View style={{ ...row, gap: 3, height: 32 }}>
                <Each of={peaks().slice(-24)}>{(v) => (
                  <View style={{ width: 4, borderRadius: 2, height: 3 + Math.round(27 * v()),
                    backgroundColor: v() > 0.82 ? "#79D4CB" : v() > 0 ? "#B8A3FF" : "#514E70" }} />
                )}</Each>
              </View>
            </If>
            <Badge text={opening() ? "正在载入…" : names[state().state] ?? state().state} good={!opening() && state().state === "playing"} />
            <Button id="audio-mini-stop" icon={Square} title="停止并释放" disabled={!opening() && state().state === "stopped"} onPress={stop} />
          </View>
          <If when={mode() === "playback"}>
            <Playback model={details} api={controls} command={command} queue={queue} clearQueue={clearQueue}
              staged={staged()} nextPath={nextPath()} setPath={nextPath.set} />
          </If>
          <If when={mode() === "studio"}>
            <Studio model={details} api={controls} command={command} />
          </If>
        </If>
        <If when={!!state().queueError}>
          <Text style={{ ...hint, color: color.danger }}>{"预载失败 · " + state().queueError}</Text>
        </If>
        <If when={outputMissing()}><Text style={label}>输出设备不可用</Text></If>
        <If when={!!problem() || !!state().error}>
          <Text style={{ ...hint, color: color.danger }}>{problem() || state().error}</Text>
        </If>
      </View>
    </View>
  );
}
