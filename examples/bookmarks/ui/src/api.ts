import process from "process";

export type Options = { htmlOnly: boolean; hideImages: boolean; waitMs: number };
export type Capture = { url: string; slugs: string[]; options: Options };
export type Bookmark = {
  id: number; title: string; url: string; slugs: string[]; createdAt: number;
  photo: { path: string; width: number; height: number } | null;
  ready: boolean; issue: string | null;
};
export type Detail = Bookmark & {
  sourcePath: string; domPath: string; mhtmlPath: string | null;
  originalUrl: string; options: Options; markdown: string | null; pages: number;
};
export type Library = { items: Bookmark[]; rev: number };
export type Job = { running: boolean; phase: string; seq: number; id: number | null; error: string | null; warning: string | null };
export type Mutation = { op: "capture"; request: Capture } | { op: "rebuild" | "remove"; id: number }
  | { op: "retag"; id: number; slugs: string[] };

const env = process.env;
export async function rpc<T>(message: object): Promise<T> {
  if (!env.BOOKMARK_RPC || !env.BOOKMARK_SESSION) {
    throw new Error("请用 cargo run --locked 启动书签库。");
  }
  const response = await fetch(env.BOOKMARK_RPC, {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-Bookmark-Session": env.BOOKMARK_SESSION },
    body: JSON.stringify(message),
  });
  if (response.status === 403) throw new Error("本地会话已过期，请重新启动。");
  const reply = await response.json() as { result?: T; error?: string };
  if (reply.error || !response.ok) throw new Error(reply.error ?? "本地服务无法处理请求");
  return reply.result!;
}

export function splitPaths(value: string) {
  return value.split(/[,，]/).map(s => s.trim()).filter(Boolean);
}

export const phaseName: Record<string, string> = {
  queued: "等待写入", capturing: "正在抓取网页", saving: "正在保存原件",
  cleaning: "正在离线清洗", encoding: "正在提取画面特征",
};
