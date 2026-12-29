import { cleanup, signal, Text, View } from "nsh";
import { Slider } from "nsh/base";
import { AudioLines, FileAudio, Headphones, Link, Pause, Play, Radio, SkipBack, SkipForward, Square, Volume2 } from "nsh-icon-lucide";
import * as Native from "baldron-nsh-native";
import { host } from "../generated/host";
import { Badge, Button, card, center, color, Field, Glyph, Header, hint, label, mono, row, stacked, Unavailable } from "./ui";

// Keep the page loadable on older hosts. The installed SDK supplies the actual declarations.
interface Status {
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
interface Deck {
  playFile(path: string): void;
  streamFile(path: string): void;
  playUrl(url: string): void;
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

function Range(props: {
  id: string; title: string; value: number; min: number; max: number; step: number; onChange: (v: number) => void;
}) {
  return (
    <View style={{ flex: 1, minWidth: 0 }}>
      <Slider testID={props.id} accessibilityLabel={props.title} value={props.value}
        min={props.min} max={props.max} step={props.step}
        trackStyle={{ height: 26, justifyContent: "center", cursor: "pointer", paddingHorizontal: 8 }}
        indicatorStyle={{ height: 5, borderRadius: 3, backgroundColor: "#E7E8F2" }}
        rangeStyle={{ backgroundColor: color.accent, borderRadius: 3 }}
        thumbStyle={{ width: 16, height: 16, backgroundColor: "#FFFFFF", borderWidth: 3,
          borderRadius: 8, borderColor: color.accent }}
        onChange={({ value }) => { if (typeof value === "number") props.onChange(value); }} />
    </View>
  );
}

export function Audio() {
  if (!AudioDeck) return <Unavailable name="AudioDeck" />;
  const deck: Deck = new AudioDeck();
  const state = signal<Status>(deck.status());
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
    state.set(value);
    if (value.state === "playing" || value.state === "buffering") {
      peaks.set([...peaks().slice(1), Math.min(1, Math.sqrt(value.peak * 5))]);
    }
  }
  const timer = setInterval(() => {
    if (active()) {
      try { refresh(); } catch (e) { report(e); }
    }
  }, 160);
  let closed = false;
  cleanup(() => {
    closed = true;
    clearInterval(timer);
    deck.dispose();
  });
  function command(action: () => void) {
    try {
      problem.set("");
      outputMissing.set(false);
      action();
      refresh();
    } catch (e) { report(e); }
  }
  function start() {
    command(() => {
      const src = available();
      if (!src) throw Error(remote() ? "请输入 HTTP(S) 音频直链" : "请选择本地音频文件");
      if (remote()) {
        deck.playUrl(src);
        title.set(new URL(src).hostname);
      } else {
        if (sequential()) deck.streamFile(src);
        else deck.playFile(src);
        title.set(src.split(/[\\/]/).pop() || "本地音频");
      }
      peaks.set(Array(48).fill(0));
    });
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
    command(() => deck.stop());
    peaks.set(Array(48).fill(0));
    title.set("选择音源");
  }
  function drop(uris: string[]) {
    if (closed || !uris.length) return;
    try {
      file.set(localPath(uris[0]));
      remote.set(false);
      problem.set("");
    } catch (e) { report(e); }
  }

  return (
    <View onFileDrop={({ uris }) => drop(uris)}>
      <Header title="音频播放" detail="试听本地文件或在线直链，离开此页会释放设备。">
        <View style={{ ...row, gap: 8 }}>
          <Button id="audio-demo" text="测试音 A" icon={AudioLines} onPress={() => sample(0)} />
          <Button id="audio-demo-b" text="测试音 B" onPress={() => sample(1)} />
        </View>
      </Header>
      <View style={{ gap: 16 }}>
        <View style={{ ...card, gap: 14 }}>
          <View style={{ ...row, gap: 8 }}>
            <Button id="audio-file" text="本地文件" icon={FileAudio} selected={!remote()} onPress={() => remote.set(false)} />
            <Button id="audio-url" text="在线流媒体" icon={Radio} selected={remote()} onPress={() => remote.set(true)} />
            <View style={{ flex: 1 }} />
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
          <Text style={hint}>{remote() ? "HTTP(S) 音频直链，待播 PCM 最多 3 秒。暂不支持重定向、播放列表、MP4 和定位。"
            : sequential() ? "长录音按顺序播放，待播 PCM 最多 3 秒。定位和循环需要完整解码。"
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
              <Badge text={names[state().state] ?? state().state} good={state().state === "playing"} />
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
                <Range id="audio-seek" title="播放位置" min={0} max={Math.max(0.001, state().duration)}
                  step={0.01} value={currentTime()} onChange={seek} />
              </If>
              <If when={!state().seekable}>
                <View style={{ flex: 1, height: 4, borderRadius: 2, backgroundColor: color.line }} />
              </If>
              <Text style={mono}>{state().seekable ? clock(state().duration) : "–:––"}</Text>
            </View>
            <View style={{ flexDirection: stacked() ? "column" : "row", gap: 20 }}>
              <View style={{ ...row, gap: 9 }}>
                <Button id="audio-back" icon={SkipBack} title="后退 5 秒" disabled={!state().seekable} onPress={() => seek(currentTime() - 5)} />
                <Button id="audio-toggle" primary icon={running() ? Pause : Play} text={running() ? "暂停" : state().state === "paused" ? "继续" : "播放"}
                  disabled={!active() && !available()} onPress={toggle} />
                <Button id="audio-forward" icon={SkipForward} title="前进 5 秒" disabled={!state().seekable} onPress={() => seek(currentTime() + 5)} />
                <Button id="audio-stop" icon={Square} title="停止并释放" disabled={state().state === "stopped"} onPress={stop} />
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
        <If when={outputMissing()}><Text style={label}>输出设备不可用</Text></If>
        <If when={!!problem() || !!state().error}>
          <Text style={{ ...hint, color: color.danger }}>{problem() || state().error}</Text>
        </If>
      </View>
    </View>
  );
}
