import type { TreeItem } from "nsh/base";
import type { Bookmark } from "./api";

type Branch = {
  folders: Map<string, Branch>;
  files: TreeItem[];
};
const branch = (): Branch => ({ folders: new Map(), files: [] });

export function buildTree(items: Bookmark[]) {
  const root = branch();
  const leaves = new Map<string, number>();
  const directories = new Map<string, string>();
  const firstLevel: string[] = [];
  const loose: TreeItem[] = [];
  for (const item of items) {
    for (const path of item.slugs.length ? item.slugs : [""]) {
      const id = "file/" + item.id + "/" + path;
      const leaf = { id, label: item.title };
      leaves.set(id, item.id);
      if (!path) { loose.push(leaf); continue; }
      let at = root;
      for (const part of path.split("/")) {
        if (!at.folders.has(part)) at.folders.set(part, branch());
        at = at.folders.get(part)!;
      }
      at.files.push(leaf);
    }
  }
  function collect(at: Branch, prefix: string): TreeItem[] {
    const entries: TreeItem[] = [];
    for (const name of Array.from(at.folders.keys()).sort()) {
      const path = prefix + name;
      const id = "dir/" + path;
      directories.set(id, path);
      if (!prefix) firstLevel.push(id);
      entries.push({ id, label: name, children: collect(at.folders.get(name)!, path + "/") });
    }
    return entries.concat(at.files);
  }
  const nodes = collect(root, "");
  if (loose.length) {
    nodes.push({ id: "inbox", label: "未分类", children: loose });
    firstLevel.push("inbox");
  }
  return { nodes, leaves, directories, firstLevel };
}
