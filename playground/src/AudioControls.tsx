import { signal, Text, View } from "nsh";
import { Slider } from "nsh/base";
import { ArrowRightLeft, AudioLines, FileAudio, Repeat, RotateCcw, SlidersHorizontal } from "nsh-icon-lucide";
import { host } from "../generated/host";
import { Badge, Button, card, color, Field, Glyph, hint, label, mono, row, stacked } from "./ui";

export function Range(props: {
  id: string; title: string; disabled?: boolean; value: number; min: number; max: number; step: number; onChange: (v: number) => void;
}) {
  return (
    <View style={{ flex: 1, minWidth: 0 }}>
      <Slider testID={props.id} accessibilityLabel={props.title} disabled={!!props.disabled} value={props.value}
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

interface Mix {
  pan: number;
  width: number;
  cutoff: number;
  delayMs: number;
  feedback: number;
  wet: number;
}
export interface Advanced {
  trackId: number;
  looping: boolean;
  loopStart: number;
  loopEnd: number;
  loopCount: number;
  queueState: string;
  queueError: string;
  nextDuration: number;
  transitioning: boolean;
  fadeProgress: number;
  crossfade: number;
  outputBuffered: number;
  mix: Mix;
}
export interface Controls {
  loopAll(): void;
  setLoop(start: number, end: number): void;
  clearLoop(): void;
  queueFile(path: string): void;
  clearQueue(): void;
  setCrossfade(seconds: number): void;
  transition(): void;
  setMix(settings: Mix): void;
  resetMix(): void;
}

type Controller = {
  api: Controls;
  model: () => Advanced & { seekable: boolean; position: number; duration: number };
  command: (action: () => void) => void;
};

const line = { ...row, flexWrap: "wrap", gap: 10 } as const;
const names: Record<string, string> = {
  empty: "尚未预载", loading: "预载中", ready: "下一首已就绪", fading: "正在交叉渐隐", error: "预载失败",
};

export function Playback(props: Controller & {
  staged: string; nextPath: string; setPath: (v: string) => void; queue: (path: string) => void; clearQueue: () => void;
}) {
  const state = () => props.model();
  const a = signal(state().looping ? String(state().loopStart) : "2");
  const b = signal(state().looping ? String(state().loopEnd) : "4");
  const locked = () => !state().seekable || state().transitioning;
  const run = props.command;
  const api = props.api;
  const apply = () => {
    if (locked()) return;
    run(() => {
      if (!a().trim() || !b().trim() || !Number.isFinite(Number(a())) || !Number.isFinite(Number(b())))
        throw Error("请输入有效的 A 和 B 时间。");
      api.setLoop(Number(a()), Number(b()));
    });
  };
  const enqueue = () => { if (!locked() && props.nextPath.trim()) props.queue(props.nextPath.trim()); };
  return (
    <View style={{ gap: 14 }}>
      <View style={{ ...card, gap: 12, padding: 18 }}>
        <View style={line}>
          <Glyph icon={Repeat} color={color.accent} />
          <Text style={label}>循环区间</Text>
          <Text style={hint}>{!state().seekable ? "请先完整解码本地曲目" : state().looping ?
            state().loopStart.toFixed(3) + " – " + state().loopEnd.toFixed(3) + " s" : "当前未循环"}</Text>
          <View style={{ flex: 1 }} />
          <Button id="audio-loop-all" text="整曲循环" disabled={locked()} onPress={() => run(() => api.loopAll())} />
          <Button id="audio-loop-clear" text="退出循环" disabled={!state().looping} onPress={() => run(() => api.clearLoop())} />
        </View>
        <View style={line}>
          <Text style={mono}>A</Text>
          <Field id="audio-a" placeholder="起点（秒）" value={a()} onChange={a.set} onSubmit={apply} />
          <Button id="audio-here-a" text="取当前" disabled={locked()} onPress={() => a.set(state().position.toFixed(6))} />
          <Text style={mono}>B</Text>
          <Field id="audio-b" placeholder="终点（秒）" value={b()} onChange={b.set} onSubmit={apply} />
          <Button id="audio-here-b" text="取当前" disabled={locked()} onPress={() => b.set(state().position.toFixed(6))} />
          <Button id="audio-loop" text="循环 A–B" primary disabled={locked()} onPress={apply} />
        </View>
        <Text style={hint}>单位为秒，按输出采样帧取整，播放到 B 前一帧后回到 A。跳出区间会结束循环。</Text>
      </View>
      <View style={{ ...card, gap: 12, padding: 18 }}>
        <View style={line}>
          <Glyph icon={ArrowRightLeft} color={color.accent} />
          <Text style={label}>交叉渐隐</Text>
          <Badge text={names[state().queueState]} good={state().queueState === "ready"} />
          <Text style={{ ...mono, flex: 1, numberOfLines: 1 }}>{props.staged ?
            props.staged.split(/[\\/]/).pop() + (state().nextDuration ? "  ·  " + state().nextDuration.toFixed(1) + " s" : "") : ""}</Text>
          <If when={state().transitioning}><Text style={mono}>{Math.round(state().fadeProgress * 100) + "%"}</Text></If>
        </View>
        <View style={{ ...row, gap: 10 }}>
          <Field id="audio-next-path" value={props.nextPath} placeholder="拖入下一首，或粘贴本地路径" icon={FileAudio}
            onChange={props.setPath} onSubmit={enqueue} clearable />
          <Button id="audio-queue" text="预载" disabled={locked() || !props.nextPath.trim()} onPress={enqueue} />
          <Button id="audio-queue-demo" text="预载 B" icon={AudioLines} disabled={locked()} onPress={() => props.queue(host.clips[1])} />
        </View>
        <View style={{ ...row, gap: 10 }}>
          <Text style={hint}>重叠时长</Text>
          <Range id="audio-fade" title="交叉渐隐时长" disabled={state().transitioning} min={0} max={30} value={state().crossfade} step={0.1}
            onChange={(v) => { if (!state().transitioning) run(() => api.setCrossfade(v)); }} />
          <Text style={{ ...mono, width: 53 }}>{state().crossfade.toFixed(1) + " s"}</Text>
          <Button id="audio-clear-queue" text="移除" disabled={state().queueState === "empty" || state().transitioning} onPress={props.clearQueue} />
          <Button id="audio-transition" text="立即切换" primary disabled={state().queueState !== "ready"}
            onPress={() => run(() => api.transition())} />
        </View>
        <Text style={hint}>预载就绪后在曲末自动衔接。循环期间只响应手动切换。时长为 0 时直接拼接。</Text>
      </View>
    </View>
  );
}

function Dial(props: {
  id: string; name: string; readout: string; value: number; min: number; max: number; set: (n: number) => void;
}) {
  return (
    <View style={{ flex: 1, minWidth: 0, gap: 8, backgroundColor: "#F8F8FC", borderRadius: 12, padding: 14 }}>
      <View style={{ ...row, justifyContent: "space-between" }}>
        <Text style={label}>{props.name}</Text>
        <Text style={{ ...mono, color: color.accent }}>{props.readout}</Text>
      </View>
      <View style={row}>
        <Range id={props.id} title={props.name} min={props.min} max={props.max} step={1} value={props.value} onChange={props.set} />
      </View>
    </View>
  );
}

export function Studio(props: Controller) {
  const mix = () => props.model().mix;
  const update = (value: Partial<Mix>) => props.command(() => props.api.setMix({ ...mix(), ...value }));
  const pct = (n: number) => Math.round(n * 100);
  const side = () => mix().pan === 0 ? "居中" : (mix().pan < 0 ? "左 " : "右 ") + pct(Math.abs(mix().pan)) + "%";
  const group = () => ({ flexDirection: stacked() ? "column" : "row", gap: 14 } as const);
  return (
    <View style={card}>
      <View style={line}>
        <Glyph icon={SlidersHorizontal} color={color.accent} />
        <Text style={label}>立体声与效果</Text>
        <View style={{ flex: 1 }} />
        <Button id="audio-soft" text="柔和" onPress={() => update({ pan: 0, width: 0.85, cutoff: 3200, delayMs: 120, feedback: 0.1, wet: 0.12 })} />
        <Button id="audio-space" text="空间" onPress={() => update({ pan: 0.15, width: 1.35, cutoff: 8000, delayMs: 270, feedback: 0.42, wet: 0.32 })} />
        <Button id="audio-reset-mix" text="复位" icon={RotateCcw} onPress={() => props.command(() => props.api.resetMix())} />
      </View>
      <View style={group()}>
        <Dial id="audio-pan" name="左右声像" value={pct(mix().pan)} min={-100} max={100} readout={side()} set={(n) => update({ pan: n / 100 })} />
        <Dial id="audio-width" name="立体声宽度" value={pct(mix().width)} min={0} max={200} readout={pct(mix().width) + "%"}
          set={(n) => update({ width: n / 100 })} />
      </View>
      <View style={group()}>
        <Dial id="audio-cutoff" name="低通截止" min={0} max={100} value={mix().cutoff ? 1 + Math.round(33 * Math.log10(mix().cutoff / 20)) : 0}
          readout={mix().cutoff === 0 ? "旁路" : mix().cutoff + " Hz"}
          set={(n) => update({ cutoff: n ? Math.round(20 * 10 ** ((n - 1) / 33)) : 0 })} />
        <Dial id="audio-delay" name="回声延迟" min={1} max={1000} value={mix().delayMs}
          readout={mix().delayMs + " ms"} set={(delayMs) => update({ delayMs })} />
      </View>
      <View style={group()}>
        <Dial id="audio-feedback" name="左右交替反馈" min={0} max={90} value={pct(mix().feedback)}
          readout={pct(mix().feedback) + "%"} set={(n) => update({ feedback: n / 100 })} />
        <Dial id="audio-wet" name="回声电平" min={0} max={100} value={pct(mix().wet)}
          readout={pct(mix().wet) + "%"} set={(n) => update({ wet: n / 100 })} />
      </View>
      <Text style={hint}>本地和在线音频均可调节。低通拉到最左端可旁路，回声电平为 0 时关闭延迟。复位保留播放音量。</Text>
    </View>
  );
}
