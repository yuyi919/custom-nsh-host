import type { CatalogEntry, CatalogPage } from "baldron-nsh-native";

export type Options = { htmlOnly: boolean; hideImages: boolean; waitMs: number };
export type Capture = { url: string; slugs: string[]; options: Options };
type Attributes = { url: string; originalUrl: string; options: Options; legacy?: string; archivedAt?: number };
export type Bookmark = {
  id: number; title: string; url: string; slugs: string[]; createdAt: number;
  photo: { path: string; width: number; height: number } | null;
  ready: boolean; issue: string | null; legacy?: string;
};
export type Detail = Bookmark & {
  sourcePath: string; sourceHash: string; domPath: string; mhtmlPath: string | null;
  originalUrl: string; options: Options; markdown: string | null; pages: number;
};
export type Job = { phase: string };
export type Mutation = { op: "capture"; request: Capture } | { op: "rebuild" | "remove"; id: number }
  | { op: "retag"; id: number; slugs: string[] };

export function bookmark(entry: CatalogEntry): Bookmark {
  const attrs = JSON.parse(entry.attributes) as Attributes;
  const photo = entry.files.find(file => file.role === "photo");
  return {
    id: entry.id, title: entry.title, url: attrs.url, slugs: entry.slugs,
    createdAt: attrs.archivedAt ?? entry.createdAt, ready: entry.ready, issue: entry.issue ?? null,
    legacy: attrs.legacy,
    photo: photo?.width && photo.height ? {path: photo.path, width: photo.width, height: photo.height} : null,
  };
}

export function detail(page: CatalogPage): Detail {
  const entry = page.entry;
  const attrs = JSON.parse(entry.attributes) as Attributes;
  const find = (role: string) => entry.files.find(file => file.role === role);
  const source = find("source");
  return {
    ...bookmark(entry), sourcePath: source?.path ?? "", sourceHash: source?.hash ?? "",
    domPath: find("dom")?.path ?? "", mhtmlPath: find("mhtml")?.path ?? null,
    originalUrl: attrs.originalUrl, options: attrs.options, markdown: page.body ?? null, pages: page.pages,
  };
}

export function splitPaths(value: string) {
  return value.split(/[,，]/).map(s => s.trim()).filter(Boolean);
}

export const phaseName: Record<string, string> = {
  capturing: "正在抓取网页", cleaning: "正在离线清洗", importing: "正在导入旧库",
};
