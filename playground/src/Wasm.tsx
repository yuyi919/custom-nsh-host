import { cleanup, nativeModule, signal, Text, View } from "nsh";
import { Binary, Braces, Check, CircleAlert, Cpu, MemoryStick, Play, RotateCcw } from "nsh-icon-lucide";
import { instantiateWasm, type WasmHandle } from "../../sdk/lib/wasm.mjs";
import { counter, gc, host, moon, moonGC } from "../generated/host";
import { hasWasm } from "./native";
import { Badge, Button, card, center, color, CopyButton, Field, focus, Glyph, Header, hint, label, mono, row, stacked } from "./ui";

const offsets = Array.from({ length: 16 }, (_, i) => i);
const hex = (n: number) => n.toString(16).toUpperCase().padStart(2, "0");
const logStyle = { backgroundColor: "#21243B", borderRadius: 12, padding: 16, gap: 8 } as const;
const line = { ...mono, fontSize: 12, lineHeight: 19, color: "#DFD9FF" } as const;

function Missing() {
  return (
    <View style={{ ...card, ...center, gap: 16, paddingVertical: 56 }}>
      <View style={{ ...center, backgroundColor: color.tint, borderRadius: 18, width: 66, height: 66 }}>
        <Glyph icon={Braces} color={color.accent} size={32} />
      </View>
      <Text style={{ ...label, fontSize: 18 }}>当前宿主没有 WasmInstance</Text>
      <Text style={hint}>{host.source} 仍可使用图标和搜索。用主分支的 Native 构建体验 Wasm。</Text>
      <View style={{ ...row, gap: 14, marginTop: 6 }}>
        <Text style={mono}>node playground --ci</Text>
        <CopyButton id="copy-ci" text="复制命令" value="node playground --ci" />
      </View>
      <Text style={hint}>需要已登录的 GitHub CLI，或用 NSH_HOST_DIR 指向本地宿主。</Text>
    </View>
  );
}

function Memory() {
  const memory = signal<number[]>([]);
  const offset = signal(7);
  const input = signal("40");
  const events = signal<string[]>([]);
  const error = signal("");
  const ready = signal(false);
  const busy = signal(false);
  let vm: WasmHandle | undefined;
  let closed = false;
  cleanup(() => {
    closed = true;
    vm?.dispose();
  });
  function refresh(message: string) {
    const bytes = vm!.read(0, 16);
    memory.set([...bytes]);
    input.set(String(bytes[offset()]));
    events.update((lines) => [message, ...lines].slice(0, 4));
    error.set("");
  }
  async function load() {
    if (busy()) return;
    busy.set(true);
    ready.set(false);
    error.set("");
    vm?.dispose();
    vm = undefined;
    try {
      const next = await instantiateWasm(counter, nativeModule);
      if (closed) return next.dispose();
      vm = next;
      offset.set(7);
      vm.write(7, new Uint8Array([40]));
      events.set([]);
      refresh("write(7, [40])  →  0x28");
      ready.set(true);
    } catch (e) {
      if (!closed) error.set(String(e));
    } finally {
      if (!closed) busy.set(false);
    }
  }
  function change(write: boolean) {
    if (!vm || !ready()) return;
    const i = offset();
    try {
      if (write) {
        const n = Number(input());
        if (!/^\d+$/.test(input()) || n > 255) return error.set("请输入 0 到 255 之间的整数。");
        vm.write(i, new Uint8Array([n]));
        refresh(`write(${i}, [${n}])  →  0x${hex(n)}`);
      } else {
        const n = vm.call("inc", i)!;
        refresh(`inc(${i})  →  ${n}  (0x${hex(n)})`);
      }
    } catch (e) {
      error.set(String(e));
    }
  }
  load();
  return (
    <View style={{ ...card, flex: stacked() ? "none" : 1, gap: 17 }}>
      <View style={{ ...row, gap: 9 }}>
        <Glyph icon={MemoryStick} color={color.accent} />
        <Text style={{ ...label, flex: 1 }}>线性内存</Text>
        <Button id="wasm-reset" text="重建实例" icon={RotateCcw} disabled={busy()} onPress={load} />
      </View>
      <Text style={hint}>选择一个地址写入字节。inc 会将该字节加一，255 再加一回到 0。</Text>
      <View style={{ display: "grid", gridTemplateColumns: "repeat(8, 1fr)", gap: 6 }}>
        <Each of={offsets}>
          {(address) => (
            <View testID={"byte-" + address()} role="button" focusable disabled={!ready()}
              accessibilityLabel={"地址 " + address()} accessibilityState={{ selected: address() === offset() }}
              style={{ ...center, minWidth: 0, height: 58, gap: 5, backgroundColor: address() === offset() ? color.tint : color.page,
                borderRadius: 9, borderWidth: 1, borderColor: address() === offset() ? color.accent : color.line, cursor: "pointer" }}
              hoverStyle={{ borderColor: "#A493E8" }} focusVisibleStyle={focus}
              onPress={() => { offset.set(address()); input.set(String(memory()[address()])); error.set(""); }}>
              <Text style={{ ...mono, fontSize: 10, color: color.muted }}>0x{hex(address())}</Text>
              <Text style={{ ...mono, fontSize: 16, color: address() === offset() ? color.accent : color.ink, fontWeight: 600 }}>
                {ready() ? hex(memory()[address()]) : "–"}
              </Text>
            </View>
          )}
        </Each>
      </View>
      <View style={{ ...row, gap: 8 }}>
        <Text style={{ ...label, flex: 1, fontSize: 14 }}>地址 0x{hex(offset())}</Text>
        <If when={ready()}><Badge text={"十进制 " + memory()[offset()]} /></If>
      </View>
      <View style={{ ...row, gap: 8 }}>
        <Field id="wasm-input" icon={Binary} value={input()} placeholder="0–255"
          onChange={(s) => { input.set(s); error.set(""); }} onSubmit={() => change(true)} />
        <Button id="wasm-write" text="写入" disabled={!ready()} onPress={() => change(true)} />
        <Button id="wasm-inc" primary icon={Play} text="调用 inc" disabled={!ready()} onPress={() => change(false)} />
      </View>
      <If when={!!error()}><Text style={{ ...hint, color: color.danger }}>{error()}</Text></If>
      <View style={{ ...logStyle, minHeight: 144 }}>
        <Text style={{ ...line, color: "#B6ABD9" }}>counter.wasm  /  最近调用</Text>
        <Each of={events()}>{(event) => <Text style={line}>{event()}</Text>}</Each>
      </View>
    </View>
  );
}

function GcProbe() {
  const value = signal("42");
  const result = signal("");
  const error = signal("");
  const busy = signal(false);
  let closed = false;
  cleanup(() => { closed = true; });
  async function run() {
    if (busy() || closed) return;
    error.set("");
    result.set("");
    const input = value();
    const x = Number(input);
    if (!/^-?\d+$/.test(input) || x < -2147483648 || x > 2147483647)
      return error.set("请输入有效的 32 位有符号整数。");
    let vm: WasmHandle | undefined;
    busy.set(true);
    try {
      vm = await instantiateWasm(gc, nativeModule);
      if (closed || input !== value()) return;
      const y = vm.call("compute", x);
      if (y !== x) throw Error("WasmGC 回读结果不一致");
      result.set(`compute(${x}) → ${y}`);
    } catch (e) {
      if (!closed && input === value()) error.set(String(e).includes("gc proposal") ? "当前引擎不支持 WasmGC。" : String(e));
    } finally {
      vm?.dispose();
      if (!closed) busy.set(false);
    }
  }
  return (
    <View style={{ ...card, width: stacked() ? "100%" : "37%", alignSelf: "flex-start" }}>
      <View style={{ ...row, gap: 9 }}>
        <Glyph icon={Cpu} color={color.accent} />
        <Text style={label}>WasmGC 探针</Text>
      </View>
      <Text style={{ ...hint, lineHeight: 21 }}>给 gc.wasm 传入一个 i32。模块把它装进 GC 结构体，再通过函数引用读回原值。</Text>
      <View style={row}>
        <Field id="gc-input" value={value()} placeholder="有符号整数" onSubmit={run}
          onChange={(s) => { value.set(s); error.set(""); result.set(""); }} />
      </View>
      <Button id="gc-run" text={busy() ? "运行中…" : "运行 GC 探针"} primary icon={Play} disabled={busy()} onPress={run} />
      <If when={!!error() || !!result()}>
        <View style={{ gap: 9, padding: 14, backgroundColor: error() ? "#FFF2F4" : "#EAF9F3", borderRadius: 9 }}>
          <View style={{ ...row, gap: 6 }}>
            <Glyph icon={error() ? CircleAlert : Check} color={error() ? color.danger : color.success} />
            <Text style={{ ...label, color: error() ? color.danger : color.success }}>{error() ? "未通过" : "回读一致"}</Text>
          </View>
          <Text style={mono}>{error() || result()}</Text>
        </View>
      </If>
    </View>
  );
}

function Parser() {
  const source = signal("报价 + 2 * (数量 - 3)");
  const managed = signal(false);
  const output = signal("");
  const info = signal("");
  const error = signal("");
  const busy = signal(false);
  let vm: WasmHandle | undefined;
  let closed = false;
  cleanup(() => { closed = true; vm?.dispose(); });
  function select(gc: boolean) {
    if (busy() || gc === managed()) return;
    vm?.dispose();
    vm = undefined;
    managed.set(gc);
    output.set("");
    error.set("");
    info.set("");
  }
  async function parse() {
    if (closed || busy()) return;
    const expression = source();
    busy.set(true);
    error.set("");
    output.set("");
    info.set("");
    try {
      const data = new TextEncoder().encode(expression);
      if (data.length > 4096) throw Error("表达式不能超过 4096 字节。");
      const start = performance.now();
      const loaded = !!vm;
      if (!vm) {
        const next = await instantiateWasm((managed() ? moonGC : moon)!, nativeModule);
        if (closed) return next.dispose();
        vm = next;
      }
      if (expression !== source()) return;
      const ptr = vm.call("prepare")!;
      if (ptr < 0) throw Error("无法分配输入内存。");
      vm.write(ptr, data);
      const length = vm.call("parse", data.length)!;
      if (length < 1 || length > 65536) throw Error("AST 输出超出了缓冲区。");
      const tree = JSON.parse(new TextDecoder().decode(vm.read(131072, length)));
      info.set(`${loaded ? "复用实例" : "首次加载"} · ${(performance.now() - start).toFixed(2)} ms · ${length} B`);
      output.set(JSON.stringify(tree, null, 2));
    } catch (e) {
      if (!closed && expression === source()) error.set(String(e));
    } finally {
      if (!closed) busy.set(false);
    }
  }
  return (
    <View style={card}>
      <View style={{ ...row, gap: 9 }}>
        <Text style={{ ...label, flex: 1 }}>表达式解析</Text>
        <Button id="ast-plain" text="wasm" selected={!managed()} onPress={() => select(false)} />
        <Button id="ast-gc" text="wasm-gc" selected={managed()} onPress={() => select(true)} />
      </View>
      <View style={{ ...row, gap: 10 }}>
        <Field id="ast-expression" value={source()} placeholder="输入四则运算表达式" onSubmit={parse}
          onChange={(s) => { source.set(s); output.set(""); info.set(""); error.set(""); }} />
        <Button id="ast-run" primary text="解析" icon={Play} onPress={parse} disabled={busy()} />
      </View>
      <If when={!!error()}><Text style={{ ...hint, color: color.danger }}>{error()}</Text></If>
      <View style={{ ...row, gap: 10 }}>
        <Text style={{ ...hint, flex: 1 }}>{info() || "输入经 UTF-8 写入，模块返回 JSON 格式的抽象语法树。"}</Text>
        <CopyButton text="复制 JSON" value={output()} />
      </View>
      <View style={logStyle}><Text style={line}>{output() || "// AST"}</Text></View>
    </View>
  );
}

export function Wasm() {
  const ast = signal(false);
  return (
    <View>
      <Header title="WebAssembly" detail="用仓库里的 Wasm 模块验证宿主调用与内存读写。">
        <If when={hasWasm && !!moon && !!moonGC}>
          <View style={{ ...row, gap: 8 }}>
            <Button text="内存与 GC" selected={!ast()} onPress={() => ast.set(false)} />
            <Button id="ast-mode" text="MoonBit AST" selected={ast()} onPress={() => ast.set(true)} />
          </View>
        </If>
      </Header>
      <If when={!hasWasm}><Missing /></If>
      <If when={hasWasm && !ast()}>
        <View style={{ flexDirection: stacked() ? "column" : "row", gap: 20 }}>
          <Memory />
          <GcProbe />
        </View>
      </If>
      <If when={hasWasm && ast()}><Parser /></If>
    </View>
  );
}
