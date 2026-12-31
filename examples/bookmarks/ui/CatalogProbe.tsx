// Native test entry. Never imported by the Folio window.
import { mount, signal, Text } from "nsh";
import { Window } from "nsh/desktop";
import { LocalCatalog, Sdr } from "baldron-nsh-native";
import { openCatalog, readCatalog } from "@yuyi919/nsh-host/catalog";

async function exercise() {
  const db = await openCatalog(LocalCatalog, "catalog-probe", 1);
  try {
    const id = await db.insert("一份笔记", "全文检索 Rust", "{}", ["test/notes"]);
    const other = await db.insert("一份参考", "全文检索 LMDB", "{}", []);
    const list = await readCatalog(db);
    if (!list.items.some(e => e.id === id) || (await db.indexInfo()).warm)
      throw Error("listing unexpectedly opened the index");
    const code = await Sdr.create(256, [7, 19]);
    try {
      await db.setSdr(id, "topic", 1, code);
      const hits = await db.recall("topic", 1, code, 10);
      const unrelated = await db.recall("topic", 2, code, 10);
      if (hits[0] !== id || unrelated.length) throw Error("wrong SDR space");
    } finally { code.dispose(); }
    const text = await db.search("检索", "text", false, 10);
    if (!text.ids.includes(id) || !text.ids.includes(other)) throw Error("missing FTS hits");
    if (!(await db.recommend(id,10)).includes(other)) throw Error("missing recommendation");
    if ((await db.links(id,0,10)).length) throw Error("recommendation wrote an edge");
    await db.link(id,other,"reference","note","manual","tester");
    const incoming = (await db.links(other,0,10))[0];
    if (incoming.srcId !== id || incoming.dstId !== other || incoming.note !== "note")
      throw Error("wrong direction or edge metadata");
    await db.unlink(id,other,"reference","manual","tester");
    await db.remove(other);
    if ((await db.search("LMDB","text",false,10)).ids.length) throw Error("stale tombstone");
    await db.remove(id);
    await db.resetIndex();
    return "LocalCatalog + Sdr · verified";
  } finally { db.dispose(); }
}

function Probe() {
  const status = signal("Opening LocalCatalog…");
  void exercise().then(result => status.set(result), e => status.set("Failure: " + String(e)));
  return <Text>{status()}</Text>;
}

mount(() => <Window id="probe" title="Folio Native test">{Probe}</Window>);
