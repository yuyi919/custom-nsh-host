import { cleanup, computed, signal, Text, View } from "nsh";
import type { CatalogEdge } from "baldron-nsh-native";
import type { LibraryState } from "./library";
import { Button, c, caption, Field, hint, row } from "./controls";

export function Links(p: { state: LibraryState; id: number }) {
  const state = p.state;
  const id = p.id;
  const edges = signal<CatalogEdge[]>([]);
  const note = signal("");
  const filter = signal("");
  const pending = signal(false);
  const ranked = signal<number[] | null>(null);
  const message = signal("");
  let closed = false;
  cleanup(() => { closed = true; });
  const entries = computed(() => new Map(state.items().map(entry => [entry.id, entry])));
  const other = (edge: CatalogEdge) => edge.srcId === id ? edge.dstId : edge.srcId;
  const candidates = computed(() => {
    const existing = new Set(edges().filter(e => e.srcId === id && e.kind === "reference").map(e => e.dstId));
    const key = filter().trim().toLowerCase();
    const list = ranked() ?? state.items().map(e => e.id);
    return list.filter(n => {
      const item = entries().get(n);
      return item && n !== id && !existing.has(n) &&
        (!key || (item.title + " " + item.slugs.join(" ") + " #" + item.id).toLowerCase().includes(key));
    }).slice(0, 8);
  });
  const label = (n: number) => "#" + n + "   " + (entries().get(n)?.title ?? "");
  async function update(action?: () => Promise<void>) {
    if (pending()) return;
    pending.set(true);
    message.set("");
    try {
      const db = await state.catalog;
      if (action) await action();
      const rows: CatalogEdge[] = [];
      for (;;) {
        if (closed) return;
        const page = await db.links(id, rows.length, 100);
        rows.push(...page);
        if (page.length < 100) break;
      }
      if (!closed) { edges.set(rows); if (action) note.set(""); }
    } catch (e) { if (!closed) message.set(String(e)); }
    finally { if (!closed) pending.set(false); }
  }
  function suggestions() {
    if (ranked()) { ranked.set(null); return; }
    void update(async () => {
      const ids = await (await state.catalog).recommend(id, 24);
      if (!closed) { ranked.set(ids); filter.set(""); }
    });
  }
  void update();
  return (
    <View style={{ width: "100%", gap: 14, padding: 22, backgroundColor: c.paper, borderRadius: 13, borderWidth: 1, borderColor: c.line }}>
      <View style={{ ...row, gap: 9 }}>
        <Text style={{...caption,flex:1}}>双向链接</Text>
        <Text style={hint}>{pending() ? "更新中…" : edges().length + " 条关联"}</Text>
      </View>
      <If when={!!message()}><Text style={{...hint,color:c.danger}}>{message()}</Text></If>
      <Each of={edges()}>
        {(edge, i) => (
          <View style={{ ...row, gap: 10 }}>
            <Text testID={edge().srcId === id ? "outgoing-" + i() : "incoming-" + i()}
              style={{ ...caption, color: c.accent }}>{edge().srcId === id ? "出链 ↗" : "入链 ↙"}</Text>
            <View role="button" testID={"follow-" + other(edge())} focusable
              style={{ flex:1, gap:4, cursor:"pointer" }} onPress={() => void state.select(other(edge()))}>
              <Text style={{...caption,numberOfLines:1}}>{label(other(edge()))}</Text>
              <If when={!!edge().note}><Text style={hint}>{edge().note}</Text></If>
            </View>
            <Button id={"unlink-" + i()} text="移除" compact disabled={pending() || state.busy()}
              onPress={() => {
                const e = edge();
                void update(async () => (await state.catalog).unlink(e.srcId,e.dstId,e.kind,"manual","local"));
              }}/>
          </View>
        )}
      </Each>
      <View style={{borderTopWidth:1, borderColor:c.line, paddingTop:12, gap:8}}>
        <Text style={caption}>从当前书签链接到…</Text>
        <View style={{...row,gap:10}}>
          <View style={{flex:1}}>
            <Field id="link-filter" value={filter()} onChange={v => filter.set(v)} placeholder="筛选标题、分类或 #编号"/>
          </View>
          <Button id="recommend" compact active={!!ranked()} text={ranked() ? "全部书签" : "相似推荐"}
            disabled={pending()} onPress={suggestions}/>
        </View>
        <Field id="link-note" value={note()} onChange={v => note.set(v)} placeholder="关联说明（选填）"/>
        <Text style={hint}>{ranked() ? "按已保存的 SDR 相似度推荐。选择「建立链接」后才会保存。" : "仅记录关联，不会改动归档正文。"}</Text>
      </View>
      <If when={!pending() && !candidates().length}><Text style={hint}>暂无可链接的书签</Text></If>
      <Each of={candidates()}>
        {target => (
          <View style={{...row,gap:10}}>
            <Text style={{...caption, flex:1,numberOfLines:1}}>{label(target())}</Text>
            <Button compact id={"link-" + target()} text="建立链接" disabled={pending() || state.busy()}
              onPress={() => {
                const dst = target();
                void update(async () => (await state.catalog).link(id,dst,"reference",note().trim(),"manual","local"));
              }}/>
          </View>
        )}
      </Each>
    </View>
  );
}
