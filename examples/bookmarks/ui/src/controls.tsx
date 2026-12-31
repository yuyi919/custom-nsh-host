import { Text, View } from "nsh";
import { Input } from "nsh/base";

export const c = {
  bg: "#F5F5F0", paper: "#FFFFFF", ink: "#172F30", muted: "#637575", line: "#DFE5DE",
  accent: "#117560", tint: "#E3F3EB", danger: "#AE412E", nav: "#143938", gold: "#DEA856",
};
export const row = { flexDirection: "row", alignItems: "center" } as const;
export const hint = { fontSize: 13, color: c.muted, lineHeight: 20 };
export const caption = { fontSize: 13, fontWeight: 600, color: c.ink } as const;
export const title = { fontWeight: 700, color: c.ink, fontSize: 25 } as const;

export function Button(p: {
  id: string; text: string; onPress: () => void; primary?: boolean; active?: boolean;
  disabled?: boolean; danger?: boolean; compact?: boolean;
}) {
  const fill = () => p.primary ? c.accent : p.active ? c.tint : c.paper;
  return (
    <View role="button" accessibilityLabel={p.text} testID={p.id} focusable={!p.disabled}
      disabled={p.disabled} onPress={() => { if (!p.disabled) p.onPress(); }}
      style={{ ...row, height: p.compact ? 31 : 39, paddingHorizontal: p.compact ? 12 : 18,
        borderWidth: 1, borderColor: p.primary || p.active ? fill() : c.line, borderRadius: 8,
        backgroundColor: fill(), opacity: p.disabled ? 0.48 : 1, justifyContent: "center", cursor: "pointer" }}
      hoverStyle={{ backgroundColor: p.primary ? "#0A6050" : "#EFF5F2" }}
      focusVisibleStyle={{ borderColor: c.gold }}>
      <Text style={{ ...caption, color: p.primary ? "#FFFFFF" : p.danger ? c.danger : p.active ? c.accent : c.ink }}>{p.text}</Text>
    </View>
  );
}

export function Field(p: {
  id: string; value: string; placeholder: string; onChange: (v: string) => void;
  onSubmit?: () => void; disabled?: boolean;
}) {
  return (
    <View style={{ ...row, gap: 10, height: 43, paddingHorizontal: 13, borderWidth: 1, borderColor: c.line,
        borderRadius: 8, backgroundColor: p.disabled ? c.bg : c.paper, opacity: p.disabled ? 0.52 : 1 }}
      focusWithinStyle={{ borderColor: c.accent }}>
      <Input testID={p.id} autoCorrect={false} value={p.value} placeholder={p.placeholder}
        accessibilityLabel={p.placeholder} disabled={p.disabled}
        onSubmit={() => p.onSubmit?.()} onChange={({ value }) => p.onChange(value)}
        style={{ flex: 1, minWidth: 0, borderWidth: 0, height: 38, padding: 0,
          fontSize: 14, backgroundColor: "transparent", color: c.ink, placeholderColor: "#889895" }}/>
    </View>
  );
}
