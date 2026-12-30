import * as Native from "baldron-nsh-native";

// Published hosts can predate any of these exports.
interface Handle { dispose(): void }
interface Features extends Handle {
  overlap(other: Features): Promise<number>;
  jaccard(other: Features): Promise<number | null>;
}
interface Match { id: number; title: string; score: number }
interface Neighbor { id: number; distance: number }
interface Documents extends Handle {
  put(id: number, title: string, body: string): Promise<void>;
  search(query: string, limit: number): Promise<Match[]>;
}
interface KeyValues extends Handle {
  put(key: string, value: string): Promise<void>;
  get(key: string): Promise<string | null>;
}
interface Vectors extends Handle {
  add(id: number, vector: number[], features: Features): Promise<void>;
  build(): Promise<void>;
  search(query: number[], limit: number): Promise<Neighbor[]>;
  searchFiltered(query: number[], limit: number, documentIds: number[], features: Features): Promise<Neighbor[]>;
}
interface SearchModules {
  Sdr?: { create(width: number, indices: number[]): Promise<Features> };
  SqliteStore?: { open(name: string): Promise<Documents> };
  HeedStore?: { open(name: string): Promise<KeyValues> };
  VectorIndex?: { create(dimensions: number, width: number): Promise<Vectors> };
}
const { Sdr, SqliteStore, HeedStore, VectorIndex }: SearchModules = Native as typeof Native & SearchModules;
export const hasSearch = typeof Sdr?.create === "function" && typeof SqliteStore?.open === "function"
  && typeof HeedStore?.open === "function" && typeof VectorIndex?.create === "function";

export const documents = [
  { id: 1, title: "全文检索", body: "如何用全文检索查找文章", bits: [101, 207], vector: [0.70, 0.70, 0] },
  { id: 2, title: "本地资料", body: "给个人文档增加全文检索", bits: [101, 311], vector: [0.99, 0.10, 0] },
  { id: 3, title: "播放列表", body: "本地音频与交叉渐隐", bits: [101], vector: [0, 1, 0] },
  { id: 4, title: "其他空间", body: "在其他工作区使用全文检索", bits: [101], vector: [1, 0, 0] },
  { id: 5, title: "无关类别", body: "另一个分类也支持全文检索", bits: [404], vector: [1, 0.04, 0] },
];
const workspaceIds = [1, 2, 3, 5];
const vector = [1, 0, 0];
const width = 512;
export const filters = [[101, 207], [404], [500]];

interface Comparison {
  ranked: Neighbor[];
  metrics: { overlap: number; jaccard: number | null }[];
}
export interface SearchResult {
  matches: Match[];
  candidates: number[];
  nearest: Neighbor;
  comparisons: Comparison[];
  previous: string | null;
}

export async function runSearch(query: string, current: () => boolean): Promise<SearchResult | undefined> {
  const handles: Handle[] = [];
  function keep<T extends Handle>(value: T): T {
    handles.push(value);
    return value;
  }
  try {
    const db = keep(await SqliteStore!.open("playground-search"));
    const index = keep(await VectorIndex!.create(vector.length, width));
    const features: Features[] = [];
    for (const doc of documents) {
      if (!current()) return;
      const bits = keep(await Sdr!.create(width, doc.bits));
      features.push(bits);
      await db.put(doc.id, doc.title, doc.body);
      await index.add(doc.id, doc.vector, bits);
    }
    if (!current()) return;
    await index.build();
    const matches = await db.search(query, documents.length);
    const candidates = matches.map((hit) => hit.id).filter((id) => workspaceIds.includes(id));
    const [nearest] = await index.search(vector, 1);

    // Compare the presets in one run so switching filters needs no live native objects.
    const comparisons: Comparison[] = [];
    for (const filter of filters) {
      if (!current()) return;
      const selected = keep(await Sdr!.create(width, filter));
      const ranked = await index.searchFiltered(vector, documents.length, candidates, selected);
      const metrics = [];
      for (const bits of features) {
        if (!current()) return;
        metrics.push({ overlap: await selected.overlap(bits), jaccard: await selected.jaccard(bits) });
      }
      comparisons.push({ ranked, metrics });
    }
    if (!current()) return;
    const kv = keep(await HeedStore!.open("playground-search-kv"));
    const previous = await kv.get("last-query");
    if (!current()) return;
    await kv.put("last-query", query);
    return { matches, candidates, nearest, comparisons, previous };
  } finally {
    for (const handle of handles.reverse()) handle.dispose();
  }
}
