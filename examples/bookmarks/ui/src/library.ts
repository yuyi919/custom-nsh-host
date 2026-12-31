import { cleanup, signal } from "nsh";
import { rpc, type Detail, type Job, type Library, type Mutation } from "./api";

export function library() {
  const items = signal<Library["items"]>([]);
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
  cleanup(() => { disposed = true; ++selection; });

  const fail = (e: unknown) => {
    if (!disposed) error.set(e instanceof Error ? e.message : String(e));
  };
  async function select(id: number, index = 0, preferPhoto?: boolean, valid = () => true) {
    const key = ++selection;
    error.set("");
    try {
      const entry = await rpc<Detail>({ op: "detail", id, page: index });
      if (disposed || key !== selection || !valid()) return;
      page.set(index);
      current.set({ ...entry, preferPhoto });
      adding.set(false);
    } catch (e) { if (key === selection && valid()) fail(e); }
  }
  async function refresh(id?: number) {
    try {
      const data = await rpc<Library>({ op: "list" });
      if (disposed) return;
      items.set(data.items);
      revision.set(data.rev);
      if (!data.items.length) { ++selection; adding.set(true); current.set(null); }
      else await select(data.items.some(i => i.id === id) ? id! : data.items[0].id);
    } catch (e) { fail(e); }
    finally { if (!disposed) loading.set(false); }
  }
  async function run(change: Mutation) {
    if (busy()) return;
    busy.set(true);
    warning.set("");
    job.set(null);
    error.set("");
    try {
      let status = await rpc<Job>(change);
      while (!disposed && status.running) {
        job.set(status);
        await new Promise<void>(resolve => setTimeout(resolve, 180));
        if (disposed) return;
        status = await rpc<Job>({ op: "status" });
      }
      if (disposed) return;
      job.set(status);
      if (status.id || change.op === "remove") await refresh(status.id ?? undefined);
      if (status.error) error.set(status.error);
      if (status.warning) warning.set(status.warning);
    } catch (e) { fail(e); }
    finally { if (!disposed) busy.set(false); }
  }
  const cancel = () => { void rpc<Job>({ op: "cancel" }).catch(fail); };
  void refresh();
  return { items, current, page, busy, loading, error, warning, job, adding, revision, select, run, refresh, cancel };
}
export type LibraryState = ReturnType<typeof library>;
