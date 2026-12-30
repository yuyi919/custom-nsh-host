import { cleanup, Clipboard, signal, Text, View, windowSize, type JSX } from "nsh";
import { Input, Tooltip } from "nsh/base";
import { Icon } from "nsh-icon";
import { Check, Copy, X } from "nsh-icon-lucide";

export const color = {
  page: "#F5F6FA", paper: "#FFFFFF", ink: "#202239", muted: "#68728B", faint: "#8991A7",
  line: "#E3E6EF", accent: "#6747DA", tint: "#F0EDFF", success: "#0D8266", danger: "#C24358",
};
export const row = { flexDirection: "row", alignItems: "center" } as const;
export const center = { alignItems: "center", justifyContent: "center" } as const;
export const card = {
  backgroundColor: color.paper, borderRadius: 16, borderWidth: 1, borderColor: color.line,
  padding: 22, gap: 18, minWidth: 0,
} as const;
export const label = { color: color.ink, fontSize: 15, fontWeight: 600 } as const;
export const hint = { color: color.muted, fontSize: 13 } as const;
export const mono = { fontFamily: "monospace", fontSize: 13, color: color.ink } as const;
export const focus = { outlineWidth: 2, outlineColor: "#A897FA", outlineOffset: 2 } as const;
export const compact = () => windowSize().width < 980;
export const stacked = () => windowSize().width < 820;

export function Tip(props: { text: string }) {
  return (
    <Tooltip>
      <View style={{ backgroundColor: color.ink, paddingHorizontal: 10, paddingVertical: 6, borderRadius: 7, maxWidth: 360 }}>
        <Text style={{ fontSize: 13, color: color.paper }}>{props.text}</Text>
      </View>
    </Tooltip>
  );
}

// NSH's native Icon inherits its foreground from a text utility on its host.
export function Glyph(props: { icon: string; size?: number; color?: string; stroke?: number }) {
  return <Icon icon={props.icon} size={props.size ?? 18} strokeWidth={props.stroke ?? 1.8}
    class={`text-[${props.color ?? color.ink}]`} />;
}

export function Button(props: {
  icon?: string; text?: string; title?: string; primary?: boolean; selected?: boolean;
  disabled?: boolean; onPress: () => void; id?: string;
}) {
  const ink = () => props.primary ? "#FFFFFF" : props.selected ? color.accent : color.ink;
  return (
    <View testID={props.id} role="button" accessibilityLabel={props.title ?? props.text}
      focusable={!props.disabled} disabled={props.disabled} onPress={() => props.onPress()}
      style={{ ...row, justifyContent: "center", height: 36, minWidth: 36, gap: 7,
        paddingHorizontal: props.text ? 13 : 0, borderWidth: 1, borderRadius: 9,
        opacity: props.disabled ? 0.48 : 1, cursor: props.disabled ? "default" : "pointer",
        backgroundColor: props.primary ? color.accent : props.selected ? color.tint : color.paper,
        borderColor: props.primary ? color.accent : props.selected ? "#C9BEFA" : color.line }}
      hoverStyle={{ backgroundColor: props.primary ? "#593ACC" : "#F0EEFF" }}
      activeStyle={{ opacity: 0.75 }} focusVisibleStyle={focus}>
      <If when={!!props.icon}><Glyph icon={props.icon!} size={16} color={ink()} /></If>
      <If when={!!props.text}><Text style={{ fontSize: 13, color: ink(), fontWeight: 600 }}>{props.text}</Text></If>
    </View>
  );
}

export function CopyButton(props: { value: string; title?: string; text?: string; primary?: boolean; id?: string }) {
  const status = signal("");
  let timer: ReturnType<typeof setTimeout> | undefined;
  cleanup(() => clearTimeout(timer));
  async function copy() {
    try {
      const result = await Clipboard.writeText(props.value);
      status.set(result === "failed" ? "复制失败" : result === "written" ? "已复制" : "已请求复制");
    } catch {
      status.set("复制失败");
    }
    clearTimeout(timer);
    timer = setTimeout(() => status.set(""), 1800);
  }
  return <Button icon={status() === "已复制" ? Check : Copy} text={status() || props.text}
    title={props.title} onPress={copy} primary={props.primary} disabled={!props.value} id={props.id} />;
}

export function Field(props: {
  value: string; placeholder: string; icon?: string; id: string; onChange: (s: string) => void;
  onSubmit?: () => void; clearable?: boolean;
}) {
  return (
    <View style={{ ...row, flex: 1, minWidth: 0, height: 42, gap: 9, paddingHorizontal: 12,
      borderRadius: 10, borderColor: color.line, borderWidth: 1, backgroundColor: "#FAFBFD" }}
      focusWithinStyle={{ borderColor: "#9684EE", backgroundColor: color.paper }}>
      <If when={!!props.icon}><Glyph icon={props.icon!} color={color.muted} /></If>
      <Input testID={props.id} accessibilityLabel={props.placeholder} value={props.value}
        autoCorrect={false} placeholder={props.placeholder} onSubmit={() => props.onSubmit?.()}
        onChange={({ value }) => props.onChange(value)}
        style={{ flex: 1, minWidth: 0, fontSize: 14, height: 38, color: color.ink,
          backgroundColor: "transparent", placeholderColor: color.faint, padding: 0, borderWidth: 0 }} />
      <If when={!!props.clearable && !!props.value}>
        <View testID={props.id + "-clear"} role="button" accessibilityLabel="清空" focusable
          style={{ ...center, cursor: "pointer", width: 24, height: 26, borderRadius: 5 }}
          hoverStyle={{ backgroundColor: color.line }} focusVisibleStyle={focus}
          onPress={() => props.onChange("")}>
          <Glyph icon={X} size={16} color={color.muted} />
        </View>
      </If>
    </View>
  );
}

export function Header(props: { title: string; detail: string; children?: JSX.Element }) {
  return (
    <View style={{ ...row, justifyContent: "space-between", gap: 14, marginBottom: 24 }}>
      <View style={{ gap: 6, flex: 1 }}>
        <Text role="header" style={{ fontSize: 27, fontWeight: 700, color: color.ink }}>{props.title}</Text>
        <Text style={{ ...hint, fontSize: 14 }}>{props.detail}</Text>
      </View>
      {props.children}
    </View>
  );
}

export function Badge(props: { text: string; good?: boolean }) {
  return (
    <View style={{ ...row, paddingHorizontal: 9, paddingVertical: 4, borderRadius: 7,
      backgroundColor: props.good ? "#E0F6EF" : color.tint }}>
      <Text style={{ fontSize: 12, fontWeight: 600, color: props.good ? color.success : color.accent }}>{props.text}</Text>
    </View>
  );
}

/** A release can predate any particular experiment. Keep the rest of the app usable. */
export function Unavailable(props: { name: string }) {
  return (
    <View style={{ ...card, ...center, paddingVertical: 54 }}>
      <Text style={label}>当前宿主没有 {props.name}</Text>
      <Text style={hint}>在「宿主信息」查看已注册的模块，或切换到包含此功能的 Native 构建。</Text>
    </View>
  );
}
