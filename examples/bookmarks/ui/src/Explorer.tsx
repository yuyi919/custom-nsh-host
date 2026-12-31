import { computed, effect, Image, Scroll, signal, Text, untracked, View } from "nsh";
import { Tree } from "nsh/base";
import { c, row } from "./controls";
import type { LibraryState } from "./library";
import type { Search } from "./search";
import { toolsAvailable } from "./fixture";
import { buildTree } from "./tree";
import mark from "./mark.svg";
import folder from "./folder.svg";
import file from "./file.svg";

export function Explorer(p: { state: LibraryState; query: Search; newItem: (path: string) => void }) {
  const state = p.state, query = p.query;
  const tree = computed(() => buildTree(state.items()));
  const expanded = signal<string[]>([]);
  const selected = signal<string | null>(null);
  const recent = signal(false);
  const path = () => tree().directories.get(selected() ?? "") ?? "";
  effect(() => {
    const model = tree();
    untracked(() => {
      expanded.set(Array.from(new Set(expanded().concat(model.firstLevel))));
      if (selected() && !model.leaves.has(selected()!) && !model.directories.has(selected()!)) selected.set(null);
    });
  });
  function open(id: string) {
    selected.set(id);
    const bookmark = tree().leaves.get(id);
    if (bookmark) void state.select(bookmark);
  }
  function changeList() {
    if (query.active()) { query.clear(); recent.set(false); }
    else recent.set(!recent());
  }
  return (
    <View style={{ width: 257, backgroundColor: c.nav, paddingTop: 23, paddingBottom: 18 }}>
      <View style={{ ...row, gap: 12, paddingHorizontal: 21, marginBottom: 24 }}>
        <Image src={mark} style={{ width: 39, height: 39 }}/>
        <View style={{ flex: 1, gap: 1 }}>
          <Text style={{ color: "#FFFFFF", fontSize: 22, fontWeight: 700 }}>Folio</Text>
          <Text style={{ color: "#A3C5BA", fontSize: 12 }}>个人书签库</Text>
        </View>
      </View>
      <If when={toolsAvailable}>
      <View testID={state.busy() ? "saving" : "new"} accessibilityLabel="新建归档" role="button" focusable={!state.busy()} disabled={state.busy()}
        onPress={() => { if (!state.busy()) p.newItem(path()); }}
        style={{ ...row, cursor: "pointer", marginHorizontal: 18, gap: 9, borderRadius: 9,
          justifyContent: "center", height: 42, backgroundColor: "#C8F1DB", opacity: state.busy() ? 0.55 : 1 }}
        hoverStyle={{ backgroundColor: "#DDFBEA" }}>
        <Text style={{ color: c.nav, fontSize: 21 }}>+</Text>
        <Text style={{ color: c.nav, fontWeight: 600, fontSize: 14 }}>新建归档</Text>
      </View>
      </If>
      <View style={{ ...row, paddingHorizontal: 21, marginBottom: 12, marginTop: 29, justifyContent: "space-between" }}>
        <Text style={{ fontSize: 13, color: "#A8C8BD", fontWeight: 600 }}>
          {query.active() ? "搜索结果  " + query.hits().length : recent() ? "全部收藏" : "分类目录"}
        </Text>
        <View testID="switch-list" role="button" focusable onPress={changeList} style={{ cursor: "pointer" }}>
          <Text style={{ fontSize: 12, color: "#D9EEE4" }}>{query.active() || recent() ? "返回目录" : "按时间"}</Text>
        </View>
      </View>
      <If when={!query.active() && !recent()}>
        <Tree items={tree().nodes} expanded={expanded()} selected={selected()}
          accessibilityLabel="书签目录" style={{ flex: 1, marginHorizontal: 10 }}
          itemClass="group h-9 rounded-md hover:bg-white/10 selected:bg-white/15 focus-visible:outline-1 focus-visible:outline-white"
          onExpandedChange={e => expanded.set(e.expanded)}
          onSelectedChange={e => selected.set(e.selected)}
          onAction={e => open(e.id)}
          onItemPress={e => { if (e.clicks < 2) open(e.id); }}
          empty={<Text style={{ color: "#AAC9C1", paddingHorizontal: 11, fontSize: 13, lineHeight: 21 }}>先保存一个网页，这里就会出现它的分类。</Text>}
          renderItem={entry => (
            <View testID={entry.id} style={{ ...row, height: 36, gap: 7, paddingLeft: 8 + Math.min(7, entry.depth) * 13 }}>
              <Text class="group-aria-expanded:rotate-90" style={{ width: 10, fontSize: 18, color: "#ADCFC2" }}>{entry.folder ? "›" : ""}</Text>
              <Image src={entry.folder ? folder : file} style={{ width: 16, height: 16 }}/>
              <Text style={{ flex: 1, fontSize: 13, numberOfLines: 1, color: "#EBF5EC" }}>{entry.label}</Text>
            </View>
          )}/>
      </If>
      <If when={!!query.active() || recent()}>
        <Scroll style={{ flex: 1, marginHorizontal: 12 }}>
          <If when={!!query.active() && !query.hits().length}>
            <Text style={{ color: "#A8C8BD", fontSize: 13, marginHorizontal: 9, lineHeight: 22 }}>
              {query.pending() ? "正在检索…" : "没有匹配的归档"}
            </Text>
          </If>
          <Each of={query.active() ? query.hits() : state.items()}>
            {(item, i) => (
              <View testID={"result-" + i()} role="button" focusable onPress={() => void state.select(item().id, 0, !!query.active() && query.mode() === "image")}
                style={{ padding: 12, gap: 6, borderRadius: 8, backgroundColor: item().id === state.current()?.id ? "#2C5550" : c.nav, cursor: "pointer" }}
                hoverStyle={{ backgroundColor: "#355C54" }}>
                <Text style={{ fontSize: 14, color: "#FFFFFF", fontWeight: 500, numberOfLines: 2 }}>{item().title}</Text>
                <Text style={{ fontSize: 12, color: "#ADD1C4", numberOfLines: 1 }}>{item().slugs.join("  ·  ") || "未分类"}</Text>
              </View>
            )}
          </Each>
        </Scroll>
      </If>
      <If when={query.inspect()}>
        <View style={{ margin: 12, padding: 13, gap: 9, borderRadius: 10, backgroundColor: "#244D49" }}>
          <Text style={{ color: "#FFFFFF", fontSize: 13, fontWeight: 600 }}>
            {query.info() ? (query.info()?.warm ? "检索引擎已加载" : "检索引擎已释放") : "正在读取状态…"}
          </Text>
          <Text style={{ fontSize: 12, lineHeight: 19, color: "#B1D3C8" }}>
            {query.resetDone() ? "已清理，下次搜索将自动重建。" :
              "空闲 " + (query.info()?.ttlSeconds ?? "…") + " 秒自动释放。清理缓存会重建索引，保留所有归档。"}
          </Text>
          <View testID="reset-index" role="button" focusable disabled={query.resetting()}
            onPress={() => void query.reset()} style={{ paddingVertical: 4, cursor: "pointer" }}>
            <Text style={{ fontSize: 13, color: "#FFE2A5" }}>{query.resetting() ? "正在清理…" : "清理索引缓存"}</Text>
          </View>
        </View>
      </If>
      <View style={{ ...row, gap: 8, paddingTop: 16, marginHorizontal: 21, borderTopWidth: 1, borderColor: "#365B55" }}>
        <View style={{ width: 7, height: 7, borderRadius: 4, backgroundColor: "#8EE4B3" }}/>
        <Text style={{ flex: 1, fontSize: 12, color: "#B1D3C8" }}>{"本机存储   ·   " + state.items().length + " 条收藏"}</Text>
        <View testID="index-info" role="button" focusable style={{ cursor: "pointer" }}
          onPress={() => query.inspect.set(!query.inspect())}>
          <Text style={{ fontSize: 12, color: "#D9EEE4" }}>{query.inspect() ? "收起" : "索引"}</Text>
        </View>
      </View>
    </View>
  );
}
