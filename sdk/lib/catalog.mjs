// The class and its exact types are installed from this host's native-modules.json.
// Never silently switch to another implementation if the selected binary is stale.
export function requireCatalog(manifest) {
  const registry = manifest?.sets?.find(s => s.specifier === "baldron-nsh-native");
  if (!registry?.exports?.some(e => e.name === "LocalCatalog") ||
      !registry.declarations?.includes("transformWithTool(id: number, roles: (string)[], semantic: boolean)") ||
      !["setSdr", "recall", "importFromTool", "transformWithTool", "links", "recommend", "resetIndex"]
        .every(method => registry.declarations?.includes("  " + method + "("))) {
    throw Error("This host lacks baldron-nsh-native.LocalCatalog. Select a recent custom Native build.");
  }
}

export async function openCatalog(LocalCatalog, namespace, idleSeconds = 0) {
  if (typeof LocalCatalog?.open !== "function")
    throw Error("Missing baldron-nsh-native.LocalCatalog. Check the selected custom Native host.");
  return LocalCatalog.open(namespace, idleSeconds);
}

// An edit between pages must not yield a mixed list with the wrong revision.
export async function readCatalog(catalog) {
  for (let attempt = 0; attempt < 3; ++attempt) {
    const items = [];
    let before = 0;
    let rev;
    for (;;) {
      const page = await catalog.list(before, 100);
      if (rev !== undefined && page.rev !== rev) break;
      rev = page.rev;
      items.push(...page.items);
      if (page.items.length < 100) return { items, rev };
      const last = items[items.length - 1].id;
      if (!last || (before && last >= before)) throw Error("Invalid catalog cursor");
      before = last;
    }
  }
  throw Error("The catalog changed while listing it. Please retry.");
}
