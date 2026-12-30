import { Canvas, computed, signal, Text, View } from "nsh";
import { Slider } from "nsh/base";
import * as Lucide from "nsh-icon-lucide";
import { Badge, Button, card, center, color, CopyButton, Field, focus, Glyph, Header, hint, label, mono, row, stacked, Tip } from "./ui";

const curated = [
  "Rocket", "Orbit", "Sun", "Moon", "Cloud", "Zap",
  "Heart", "Star", "Flame", "Leaf", "Feather", "Sparkles",
  "Box", "Layers", "Component", "Blocks", "Shapes", "Hexagon",
  "Headphones", "Camera", "Image", "Music", "Film", "Gamepad2",
  "Compass", "MapPin", "Plane", "Mountain", "Globe", "Wind",
  "CodeXml", "Terminal", "Cpu", "Database", "Folder", "Settings",
];
const library = Lucide as Record<string, string>;
const names = [...new Set([...curated, ...Object.keys(library).sort()])].filter((n) => typeof library[n] === "string");
const colors = ["#6747DA", "#246BEB", "#0B927D", "#E88A10", "#EE5269", "#C344B4", "#22263D"];
const first = "Rocket";
const selected = signal(first);
const query = signal("");
const page = signal(0);
const size = signal(88);
const weight = signal(1.75);
const tint = signal(colors[0]);
const count = 36;
const normalize = (s: string) => s.toLowerCase().replace(/[-_ ]/g, "");
const matches = computed(() => {
  const key = normalize(query());
  return key ? names.filter((name) => normalize(name).includes(key)) : names;
});
const slice = computed(() => matches().slice(page() * count, (page() + 1) * count));
const tag = () => `<Icon icon={${selected()}}\n  size={${size()}} strokeWidth={${weight()}}\n  class="text-[${tint()}]" />`;
const snippet = () => `import { Icon } from "nsh-icon";\nimport { ${selected()} } from "nsh-icon-lucide";\n\n${tag()}`;
function filter(value: string) {
  page.set(0);
  query.set(value);
}
function reset() {
  filter("");
  selected.set(first);
  size.set(88);
  weight.set(1.75);
  tint.set(colors[0]);
}

function Library() {
  return (
    <View style={{ ...card, flex: stacked() ? "none" : 1, gap: 17 }}>
      <View style={{ ...row, gap: 8 }}>
        <Text style={label}>Lucide 图标库</Text>
        <Badge text={String(names.length)} />
      </View>
      <View style={row}>
        <Field id="icon-search" value={query()} icon={Lucide.Search} placeholder="搜索图标名称，如 rocket"
          onChange={filter} clearable onSubmit={() => { if (slice().length) selected.set(slice()[0]); }} />
      </View>
      <View style={{ minHeight: 388 }}>
        <View style={{ display: "grid", gridTemplateColumns: "repeat(6, 1fr)", gap: 9 }}>
          <Each of={slice()}>
            {(name) => (
              <View role="button" testID={"icon-" + name()} accessibilityLabel={name()}
                accessibilityState={{ selected: selected() === name() }} tooltip={<Tip text={name()} />} focusable
                style={{ ...center, minWidth: 0, height: 57, cursor: "pointer", borderRadius: 11,
                  backgroundColor: selected() === name() ? color.tint : "#F7F8FC",
                  borderColor: selected() === name() ? color.accent : "#F0F1F7",
                  borderWidth: selected() === name() ? 1.5 : 1 }}
                hoverStyle={{ backgroundColor: "#EEEAFF", borderColor: "#AC9DF0" }}
                activeStyle={{ backgroundColor: "#E0D8FF" }} focusVisibleStyle={focus}
                onPress={() => selected.set(name())}>
                <Glyph icon={library[name()]} color={selected() === name() ? color.accent : "#414863"} size={24} />
              </View>
            )}
          </Each>
        </View>
        <If when={!matches().length}>
          <View style={{ ...center, gap: 14, paddingVertical: 80 }}>
            <Glyph icon={Lucide.Search} color={color.faint} size={30} />
            <Text style={hint}>没有匹配的图标</Text>
            <Button text="清空筛选" onPress={() => filter("")} />
          </View>
        </If>
      </View>
      <View style={{ ...row, gap: 8, paddingTop: 15, borderTopWidth: 1, borderTopColor: color.line }}>
        <Text style={{ ...hint, flex: 1 }}>{matches().length
          ? `${page() * count + 1}–${page() * count + slice().length}  /  ${matches().length}`
          : "0 个结果"}</Text>
        <Button id="icons-prev" title="上一页" icon={Lucide.ChevronLeft}
          disabled={!page()} onPress={() => page.update((p) => p - 1)} />
        <Button id="icons-next" title="下一页" icon={Lucide.ChevronRight}
          disabled={(page() + 1) * count >= matches().length} onPress={() => page.update((p) => p + 1)} />
      </View>
    </View>
  );
}

function Adjust(props: { title: string; value: number; set: (n: number) => void;
  min: number; max: number; step: number; unit?: string }) {
  return (
    <View style={{ gap: 6 }}>
      <View style={{ ...row, justifyContent: "space-between" }}>
        <Text style={{ ...hint, color: color.ink }}>{props.title}</Text>
        <Text style={{ ...mono, color: color.accent, fontWeight: 600 }}>{props.value}{props.unit}</Text>
      </View>
      <Slider accessibilityLabel={props.title} min={props.min} max={props.max} step={props.step}
        value={props.value} testID={props.unit ? "icon-size" : "icon-stroke"}
        trackStyle={{ height: 24, justifyContent: "center", cursor: "pointer", paddingHorizontal: 8 }}
        indicatorStyle={{ height: 5, borderRadius: 3, backgroundColor: "#E7E8F2" }}
        rangeStyle={{ backgroundColor: color.accent, borderRadius: 3 }}
        thumbStyle={{ width: 16, height: 16, backgroundColor: "#FFFFFF", borderWidth: 3,
          borderRadius: 8, borderColor: color.accent }}
        onChange={({ value }) => { if (typeof value === "number") props.set(value); }} />
    </View>
  );
}

function Preview() {
  return (
    <View style={{ ...card, width: stacked() ? "100%" : "39%", gap: 15 }}>
      <View style={{ ...row, justifyContent: "space-between", gap: 12 }}>
        <Text style={{ ...label, flex: 1, numberOfLines: 1 }}>{selected()}</Text>
        <Text style={hint}>预览</Text>
      </View>
      <View style={{ ...center, backgroundColor: "#F6F5FF", borderRadius: 12,
        height: 206, overflow: "hidden" }}>
        <Canvas style={{ position: "absolute", top: 0, left: 0, width: "100%", height: "100%" }}
          draw={(ctx, bounds) => {
            ctx.fillStyle = "#D9D4F1";
            for (let x = bounds.width / 2 % 16; x < bounds.width; x += 16)
              for (let y = bounds.height / 2 % 16; y < bounds.height; y += 16)
                ctx.fillRect(x, y, 1.6, 1.6);
          }} />
        <Glyph icon={library[selected()]} color={tint()} size={size()} stroke={weight()} />
      </View>
      <Adjust title="尺寸" min={16} max={128} step={4} value={size()} set={size.set} unit=" px" />
      <Adjust title="线宽" min={0.5} max={4} step={0.25} value={weight()} set={weight.set} />
      <View style={{ ...row, justifyContent: "space-between" }}>
        <Text style={{ ...hint, color: color.ink }}>颜色</Text>
        <Text style={mono}>{tint()}</Text>
      </View>
      <View style={{ ...row, justifyContent: "space-between" }}>
        <Each of={colors}>
          {(swatch, index) => (
            <View testID={"color-" + index()} role="button" focusable accessibilityLabel={swatch()}
              accessibilityState={{ selected: swatch() === tint() }} onPress={() => tint.set(swatch())}
              style={{ ...center, cursor: "pointer", borderRadius: 18, height: 32, width: 32,
                borderWidth: 1.5, borderColor: swatch() === tint() ? swatch() : "transparent" }}
              focusVisibleStyle={focus} hoverStyle={{ borderColor: swatch() }}>
              <View style={{ ...center, width: 23, height: 23, borderRadius: 12, backgroundColor: swatch() }}>
                <If when={swatch() === tint()}><Glyph icon={Lucide.Check} size={15} stroke={3} color="#FFFFFF" /></If>
              </View>
            </View>
          )}
        </Each>
      </View>
      <View style={{ backgroundColor: "#21243B", borderRadius: 10, padding: 13, minHeight: 86, justifyContent: "center" }}>
        <Text style={{ ...mono, color: "#DFD9FF", fontSize: 12, lineHeight: 19 }}>{tag()}</Text>
      </View>
    </View>
  );
}

export function Icons() {
  return (
    <View>
      <Header title="图标工坊" detail="挑选 Lucide 图标，调节样式并复制到 NSH。">
        <View style={{ ...row, gap: 10 }}>
          <Button id="icons-reset" title="恢复默认" icon={Lucide.RotateCcw} onPress={reset} />
          <CopyButton id="icons-copy" primary text="复制 TSX" value={snippet()} />
        </View>
      </Header>
      <View style={{ flexDirection: stacked() ? "column" : "row", gap: 20 }}>
        <Library />
        <Preview />
      </View>
    </View>
  );
}
