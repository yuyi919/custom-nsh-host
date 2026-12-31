import { Text, View } from "nsh";
import { Button, c, Field, hint, row } from "./controls";
import type { Search } from "./search";

const modes = [
  { id: "text", label: "仅文本" },
  { id: "image", label: "仅图像" },
  { id: "hybrid", label: "图文混合" },
] as const;

export function SearchBar(p: { query: Search }) {
  const q = p.query;
  return (
    <View style={{ paddingHorizontal: 23, paddingVertical: 15, backgroundColor: c.paper,
      borderBottomColor: c.line, borderBottomWidth: 1, gap: 10 }}>
      <View style={{ ...row, gap: 9 }}>
        <View style={{ flex: 1, minWidth: 0 }}>
          <Field id="query" value={q.input()} onChange={q.edit} onSubmit={() => void q.submit()}
            placeholder={q.mode() === "text" ? "搜索标题、分类或正文"
              : q.mode() === "image" ? "描述截图，如顶部蓝色" : "搜索文字与画面"}/>
        </View>
        <View style={{ ...row, backgroundColor: c.bg, padding: 3, gap: 2, borderRadius: 9 }}>
          <Each of={modes}>
            {item => (
              <View role="button" testID={"mode-" + item().id} focusable accessibilityLabel={item().label}
                onPress={() => q.switchMode(item().id)}
                style={{ height: 33, paddingHorizontal: 10, justifyContent: "center", cursor: "pointer",
                  borderRadius: 7, backgroundColor: q.mode() === item().id ? c.tint : c.bg }}
                hoverStyle={{ backgroundColor: "#DCEDE4" }}
                focusVisibleStyle={{ borderWidth: 1, borderColor: c.gold }}>
                <Text style={{ fontSize: 13, fontWeight: 600, color: q.mode() === item().id ? c.accent : c.muted }}>
                  {item().label}
                </Text>
              </View>
            )}
          </Each>
        </View>
        <If when={!!q.active()}><Button id="clear" text="清除" compact onPress={q.clear}/></If>
        <Button id="search" primary text={q.pending() ? "检索中" : "搜索"}
          disabled={q.pending() || q.resetting()} onPress={() => void q.submit()}/>
      </View>
      <If when={!!q.results()?.notice}>
        <Text testID="notice" style={{ ...hint, color: c.accent }}>{q.results()?.notice}</Text>
      </If>
    </View>
  );
}
