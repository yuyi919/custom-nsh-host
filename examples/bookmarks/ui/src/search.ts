import { cleanup, computed, effect, signal, untracked } from "nsh";
import type { LibraryState } from "./library";
import { rpc } from "./api";

type Results = { ids: number[]; update: { rev: number; fullTextChanges: number } };
export function search(state: LibraryState) {
  const input = signal("");
  const active = signal("");
  const pending = signal(false);
  const results = signal<Results | null>(null);
  let serial = 0;
  cleanup(() => { ++serial; });
  const hits = computed(() => {
    const items = new Map(state.items().map(row => [row.id, row]));
    return (results()?.ids ?? []).map(id => items.get(id)).filter(item => !!item);
  });

  async function submit() {
    const text = input().trim();
    const key = ++serial;
    active.set(text);
    results.set(null);
    state.error.set("");
    pending.set(!!text);
    if (!text) return;
    try {
      const result = await rpc<Results>({ op: "search", query: { text, mode: "text" } });
      if (serial !== key) return;
      results.set(result);
      if (result.ids.length && !state.busy()) await state.select(result.ids[0]);
    } catch (e) {
      if (serial === key) state.error.set(String(e));
    } finally {
      if (serial === key) pending.set(false);
    }
  }
  function clear() { input.set(""); void submit(); }
  effect(() => {
    state.revision();
    untracked(() => { if (active()) void submit(); });
  });
  return { input, active, pending, results, hits, submit, clear };
}
export type Search = ReturnType<typeof search>;
