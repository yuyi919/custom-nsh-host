import { cleanup, signal } from "nsh";
import { LocalCatalog } from "baldron-nsh-native";
import { openCatalog, readCatalog } from "@yuyi919/nsh-host/catalog";
import { bookmark, detail, type Bookmark, type Detail, type Job, type Mutation } from "./api";
import { legacy, semantic, ttl } from "./fixture";

export function library() {
  const catalog = openCatalog(LocalCatalog, "folio", ttl);
  const items = signal<Bookmark[]>([]);
  const current = signal<(Detail & { preferPhoto?: boolean }) | null>(null);
  const page = signal(0);
  const loading = signal(true);
  const busy = signal(false);
  const warning = signal("");
  const error = signal("");
  const job = signal<Job | null>(null);
  const adding = signal(false);
  const revision = signal(0);
  let disposed = false;
  let selection = 0;
  let cancelled = false;
  cleanup(() => {
    disposed = true;
    ++selection;
    void catalog.then(db => { db.cancelTool(); db.dispose(); }, () => {});
  });

  const fail = (e: unknown) => {
    if (!disposed) error.set(e instanceof Error ? e.message : String(e));
  };
  async function select(id: number, index = 0, preferPhoto?: boolean, valid = () => true) {
    const key = ++selection;
    error.set("");
    try {
      const entry = detail(await (await catalog).get(id, index));
      if (disposed || key !== selection || !valid()) return;
      page.set(index);
      current.set({ ...entry, preferPhoto });
      adding.set(false);
    } catch (e) { if (key === selection && valid()) fail(e); }
  }
  async function refresh(id?: number) {
    try {
      const data = await readCatalog(await catalog);
      if (disposed) return;
      const entries = data.items.map(bookmark);
      items.set(entries);
      revision.set(data.rev);
      if (!entries.length) { ++selection; adding.set(true); current.set(null); }
      else await select(entries.find(i => i.id === id)?.id ?? entries[0].id);
    } catch (e) { fail(e); }
    finally { if (!disposed) loading.set(false); }
  }

  async function run(change: Mutation) {
    if (busy()) return;
    busy.set(true);
    cancelled = false;
    warning.set("");
    job.set(null);
    error.set("");
    let committed: number | undefined;
    try {
      const db = await catalog;
      if (disposed) return;
      switch (change.op) {
        case "capture": {
          job.set({phase:"capturing"});
          committed = await db.importFromTool(JSON.stringify(change.request));
          // The snapshot already exists even if processing fails or is interrupted.
          if (disposed) return;
          if (!cancelled) {
            job.set({phase:"cleaning"});
            warning.set(await db.transformWithTool(committed, semantic && !change.request.options.htmlOnly ? ["dom","photo"] : ["dom"], semantic) ?? "");
          }
          await refresh(committed);
          break;
        }
        case "remove":
          await db.remove(change.id);
          await refresh();
          break;
        case "retag":
          await db.retag(change.id,change.slugs,"manual","local");
          await refresh(change.id);
          break;
        case "rebuild":
          job.set({phase:"cleaning"});
          warning.set(await db.transformWithTool(change.id, semantic && items().find(entry => entry.id === change.id)?.photo ? ["dom","photo"] : ["dom"], semantic) ?? "");
          await refresh(change.id);
          break;
      }
    } catch (e) {
      if (committed && !disposed) await refresh(committed);
      if (!cancelled) fail(e);
    } finally {
      if (!disposed) { busy.set(false); job.set(null); }
    }
  }

  async function start() {
    await refresh();
    if (!legacy || disposed || error()) return;
    const imported = new Set(items().map(entry => entry.legacy));
    busy.set(true);
    job.set({phase:"importing"});
    let added = 0;
    const failed: number[] = [];
    const partial: number[] = [];
    try {
      const db = await catalog;
      for (const legacyId of legacy.ids) {
        if (disposed || cancelled) break;
        if (imported.has(legacy.library + "/" + legacyId)) continue;
        let saved = false;
        try {
          const id = await db.importFromTool(JSON.stringify({legacyId}));
          saved = true;
          ++added;
          if (disposed || cancelled) break;
          const {entry} = await db.get(id,0);
          const roles = entry.ready ? [] : ["dom"];
          if (semantic && entry.files.some(file => file.role === "photo")) roles.push("photo");
          if (roles.length && await db.transformWithTool(id, roles, semantic)) partial.push(legacyId);
        } catch {
          if (cancelled || disposed) break;
          (saved ? partial : failed).push(legacyId);
        }
      }
      if (disposed) return;
      await refresh();
      const summary = (list: number[], kind: string) => list.length
        ? " " + list.length + " 条" + kind + "（旧编号 " + list.slice(0,8).join("、") + (list.length > 8 ? "…" : "") + "）。" : "";
      if (!disposed) warning.set((cancelled ? "已停止。" : "") + "已导入 " + added + " 条旧库归档。原文件保持不变。" +
        summary(failed,"未导入") + summary(partial,"需重新处理"));
    } catch (e) {
      if (!disposed) { await refresh(); fail(e); }
    } finally {
      if (!disposed) { busy.set(false); job.set(null); }
    }
  }
  const cancel = () => { cancelled = true; void catalog.then(db => db.cancelTool()).catch(fail); };
  void start();
  return { catalog, items, current, page, busy, loading, error, warning, job, adding, revision, select, run, refresh, cancel };
}
export type LibraryState = ReturnType<typeof library>;
