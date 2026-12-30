import { cleanup, signal, Text, View } from "nsh";
import { Search as SearchIcon } from "nsh-icon-lucide";
import { documents, filters, hasSearch, runSearch, type SearchResult } from "./searchDemo";
import { Badge, Button, card, color, Field, Header, hint, label, mono, row, Unavailable } from "./ui";

export { hasSearch };

const ids = (values: number[]) => values.map((id) => "#" + id).join(" → ") || "无匹配";
const scoreColumn = { width: 94 };
const featureColumn = { width: 124 };
const rankColumn = { width: 108 };

export function Search() {
  if (!hasSearch) return <Unavailable name="混合检索" />;
  const query = signal("全文检索");
  const filter = signal(0);
  const result = signal<SearchResult | undefined>(undefined);
  const busy = signal(false);
  const error = signal("");
  let closed = false;
  cleanup(() => { closed = true; });

  function edit(value: string) {
    query.set(value);
    error.set("");
    result.set(undefined);
  }
  async function run() {
    if (busy() || closed) return;
    const term = query().trim();
    if (!term) return error.set("请输入关键词再检索。");
    const current = () => !closed && query().trim() === term;
    busy.set(true);
    error.set("");
    result.set(undefined);
    try {
      const next = await runSearch(term, current);
      if (current()) result.set(next);
    } catch (e) {
      if (current()) error.set(String(e));
    } finally {
      if (!closed) busy.set(false);
    }
  }

  const comparison = () => result()?.comparisons[filter()];
  const match = (id: number) => result()?.matches.find((hit) => hit.id === id);
  function similarity(i: number) {
    const metric = comparison()?.metrics[i];
    return metric ? metric.overlap + " / " + (metric.jaccard?.toFixed(3) ?? "–") : "–";
  }
  function ranking(id: number) {
    const ranked = comparison()?.ranked;
    if (!ranked) return "–";
    if (!match(id)) return "文字未命中";
    if (!result()?.candidates.includes(id)) return "不在当前空间";
    const pos = ranked.findIndex((item) => item.id === id);
    return pos < 0 ? "特征无交集" : "第 " + (pos + 1) + " 名 · " + ranked[pos].distance.toFixed(4);
  }
  return (
    <View>
      <Header title="混合检索" detail="先匹配中文短语，再按空间和特征筛选，最后按向量距离排序。">
        <Badge text="离线示例" good />
      </Header>
      <View style={{ gap: 18 }}>
        <View style={{ ...card, gap: 14 }}>
          <View style={{ ...row, gap: 12 }}>
            <Field id="search-query" value={query()} icon={SearchIcon} placeholder="试试「全文检索」「检索」或「音」"
              onChange={edit} onSubmit={run} clearable />
            <Button id="search-run" primary text={busy() ? "检索中…" : "运行检索"} disabled={busy()} onPress={run} />
          </View>
          <View style={{ ...row, gap: 9, flexWrap: "wrap" }}>
            <Text style={label}>Roaring SDR</Text>
            <Each of={filters}>
              {(bits, i) => <Button id={"search-filter-" + bits()[0]} text={bits().join("、")}
                selected={i() === filter()} onPress={() => filter.set(i())} />}
            </Each>
            <Text style={hint}>512 位中重合任意一位即可</Text>
          </View>
          <Text accessibilityLiveRegion="polite" style={{ ...hint, color: error() ? color.danger : color.muted }}>
            {error() || (result() ? (result()?.previous ? "heed 上次关键词「" + result()?.previous + "」" : "heed 已保存首个关键词")
              : "提交后在本机保存 5 篇示例和最近一次关键词。切换特征可对比同一次检索。")}
          </Text>
        </View>
        <View style={{ ...card, gap: 12 }}>
          <View style={{ ...row, gap: 10, flexWrap: "wrap" }}>
            <Text style={label}>检索结果</Text>
            <View style={{ flex: 1 }} />
            <Text style={hint}>固定查询向量 [1, 0, 0] · 无需模型</Text>
          </View>
          <If when={!!result()}>
            <View style={{ gap: 9, padding: 14, backgroundColor: color.tint, borderRadius: 10 }}>
              <View style={{ ...row, gap: 16, flexWrap: "wrap" }}>
                <Text style={hint}>{"FTS5 命中 " + ids(result()?.matches.map((item) => item.id) ?? [])}</Text>
                <Text style={hint}>{"当前空间 " + ids(result()?.candidates ?? [])}</Text>
              </View>
              <View style={{ ...row, gap: 16, flexWrap: "wrap" }}>
                <Text style={{ ...label, color: color.accent }} accessibilityLiveRegion="polite">
                  {"向量重排 " + ids(comparison()?.ranked.map((item) => item.id) ?? [])}
                </Text>
                <Text style={hint}>{"hannoy 未筛选最近 #" + result()?.nearest.id}</Text>
              </View>
            </View>
          </If>
          <View style={{ ...row, gap: 10 }}>
            <Text style={{ ...hint, flex: 1 }}>示例文档</Text>
            <Text style={{ ...hint, ...scoreColumn }}>BM25</Text>
            <Text style={{ ...hint, ...featureColumn }}>重合数 / Jaccard</Text>
            <Text style={{ ...hint, ...rankColumn }}>排名 · 距离</Text>
          </View>
          <Each of={documents}>
            {(doc, i) => (
              <View style={{ ...row, gap: 10, borderTopWidth: 1, borderTopColor: color.line, paddingTop: 11 }}>
                <View style={{ flex: 1, gap: 3, minWidth: 0 }}>
                  <Text style={{ ...label, fontSize: 14 }}>#{doc().id} {doc().title}</Text>
                  <Text style={hint}>{doc().body}</Text>
                </View>
                <Text style={{ ...mono, ...scoreColumn }}>{match(doc().id)?.score.toPrecision(3) ?? "–"}</Text>
                <View style={{ ...featureColumn, gap: 3 }}>
                  <Text style={mono}>{similarity(i())}</Text>
                  <Text style={hint}>位 {doc().bits.join("、")}</Text>
                </View>
                <Text style={{ ...hint, ...rankColumn, color: comparison()?.ranked.some((hit) => hit.id === doc().id)
                  ? color.success : color.muted }}>{ranking(doc().id)}</Text>
              </View>
            )}
          </Each>
        </View>
      </View>
    </View>
  );
}
