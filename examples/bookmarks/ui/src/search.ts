import { cleanup, computed, effect, signal, untracked } from "nsh";
import type { LibraryState } from "./library";
import { rpc } from "./api";

type Mode = "text" | "image" | "hybrid";
type Results = {
  ids: number[]; notice: string | null;
  update: { rev: number; fullTextChanges: number; postingChanges: number };
};
type Info = { warm: boolean; ttlSeconds: number };

export function search(state: LibraryState) {
  const input = signal("");
  const active = signal("");
  const mode = signal<Mode>("text");
  const pending = signal(false);
  const resetting = signal(false);
  const results = signal<Results | null>(null);
  const inspect = signal(false);
  const info = signal<Info | null>(null);
  const resetDone = signal(false);
  let serial = 0;
  let disposed = false;
  cleanup(() => { disposed = true; ++serial; });
  const hits = computed(() => {
    const items = new Map(state.items().map(row => [row.id, row]));
    return (results()?.ids ?? []).map(id => items.get(id)).filter(item => !!item);
  });

  function edit(value: string) {
    ++serial;
    input.set(value);
    active.set("");
    results.set(null);
    pending.set(false);
  }
  function clear() { edit(""); }

  async function submit(selectFirst = true) {
    if (resetting()) return;
    const text = input().trim();
    const key = ++serial;
    active.set(text);
    results.set(null);
    state.error.set("");
    pending.set(!!text);
    if (!text) return;
    resetDone.set(false);
    try {
      const result = await rpc<Results>({ op: "search", query: { text, mode: mode() } });
      if (serial !== key) return;
      results.set(result);
      if (selectFirst && result.ids.length && !state.busy()) {
        await state.select(result.ids[0], 0, mode() === "image", () => serial === key);
      }
    } catch (e) {
      if (serial === key) state.error.set(String(e));
    } finally {
      if (serial === key) pending.set(false);
    }
  }

  function switchMode(next: Mode) {
    if (mode() === next) return;
    mode.set(next);
    if (active()) void submit();
  }

  async function reset() {
    if (resetting()) return;
    resetting.set(true);
    clear();
    try {
      await rpc({ op: "resetIndex" });
      if (!disposed) resetDone.set(true);
    } catch (e) {
      if (!disposed) state.error.set(String(e));
    } finally {
      if (!disposed) resetting.set(false);
    }
  }

  effect(() => {
    state.revision();
    untracked(() => { if (active()) void submit(false); });
  });
  // Reading status never opens an index or extends its idle lifetime.
  effect(() => {
    if (!inspect() || resetting() || pending()) return;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const check = async () => {
      try {
        const status = await rpc<Info>({ op: "indexInfo" });
        if (!stopped) info.set(status);
      } catch {
        if (!stopped) info.set(null);
      }
      if (!stopped) timer = setTimeout(() => void check(), 2500);
    };
    void check();
    cleanup(() => { stopped = true; if (timer !== undefined) clearTimeout(timer); });
  });

  return { input, active, mode, pending, results, hits, edit, submit, clear, switchMode,
    inspect, info, resetting, resetDone, reset };
}
export type Search = ReturnType<typeof search>;
