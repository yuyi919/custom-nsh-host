import { signal, Text, View } from "nsh";
import { AppWindow, File, FileCode, FileText, FolderOpen, FolderSearch, RotateCcw, Search } from "nsh-icon-lucide";
import { Fff } from "baldron-nsh-native";
import { host } from "../generated/host";
import { quick } from "./native";
import { Badge, Button, card, center, color, CopyButton, Field, Glyph, Header, hint, label, mono, row } from "./ui";

type Mode = "files" | "pinyin" | "apps";
type Hit = { name: string; path: string; detail: string };
const mode = signal<Mode>("files");
const root = signal(host.workspace);
const query = signal("wasm");
const hits = signal<Hit[]>([]);
const busy = signal(false);
const error = signal("");
const elapsed = signal<number | null>(null);
const apps = () => mode() === "apps";
const api = () => apps() ? "QuickSearch.apps" : mode() === "pinyin" ? "QuickSearch.files" : "Fff.search";
let revision = 0;

function clear() {
  ++revision;
  hits.set([]);
  busy.set(false);
  elapsed.set(null);
  error.set("");
}
function setMode(value: Mode) {
  if (mode() === value) return;
  clear();
  mode.set(value);
  query.set(value === "pinyin" ? "zwcs" : value === "apps" ? "" : "wasm");
}
function example() {
  clear();
  mode.set("files");
  root.set(host.workspace);
  query.set("wasm");
}
function fileHit(folder: string, relative: string): Hit {
  const separator = host.platform.startsWith("windows") ? "\\" : "/";
  const path = folder.replace(/[\\/]+$/, "") + separator + relative;
  return { name: relative.split(/[\\/]/).pop() || relative, detail: relative, path };
}

async function run() {
  const term = query().trim();
  const folder = root().trim();
  if (busy()) return;
  clear();
  if (!term) return error.set("请输入关键词再搜索。");
  if (!apps() && !folder) return error.set("请输入目录的绝对路径。");
  const request = revision;
  busy.set(true);
  const start = performance.now();
  try {
    let list: Hit[];
    if (apps()) {
      const found = await quick!.apps(term);
      list = found.map((item) => ({ ...item, detail: item.path }));
    } else {
      const paths = mode() === "pinyin" ? await quick!.files(folder, term) : await Fff.search(folder, term);
      list = paths.map((path) => fileHit(folder, path));
    }
    if (request !== revision) return;
    elapsed.set(performance.now() - start);
    hits.set(list);
  } catch (e) {
    if (request !== revision) return;
    error.set(String(e).includes("absolute workspace directory")
      ? "目录不可用，请检查绝对路径，或恢复示例目录。" : String(e));
  } finally {
    if (request === revision) busy.set(false);
  }
}

function fileIcon(name: string) {
  return apps() ? AppWindow : /\.(rs|js|tsx?|wat)$/.test(name) ? FileCode
    : /\.(txt|md|toml|lock)$/.test(name) ? FileText : File;
}

export function Files() {
  return (
    <View>
      <Header title="文件搜索" detail="用宿主的本地索引查找文件，复制匹配项的完整路径。">
        <Button id="files-reset" text="恢复示例" icon={RotateCcw} onPress={example} />
      </Header>
      <View style={{ gap: 18 }}>
        <View style={card}>
          <View style={{ ...row, gap: 8, flexWrap: "wrap" }}>
            <Text style={label}>搜索范围</Text>
            <View style={{ flex: 1 }} />
            <If when={!!quick}>
              <Button text="文件" selected={mode() === "files"} onPress={() => setMode("files")} />
              <Button id="files-pinyin" text="拼音增强" selected={mode() === "pinyin"} onPress={() => setMode("pinyin")} />
              <Button id="files-apps" text="Windows 应用" selected={apps()} onPress={() => setMode("apps")} />
            </If>
            <Badge text={api()} />
          </View>
          <If when={!apps()}>
            <View style={row}>
              <Field id="folder" value={root()} icon={FolderOpen} placeholder="目录绝对路径"
                onChange={(s) => { root.set(s); clear(); }} onSubmit={run} clearable />
            </View>
          </If>
          <View style={{ ...row, gap: 12 }}>
            <Field id="file-query" icon={Search} value={query()} placeholder={apps() ? "搜索应用名称" : "搜索文件名或路径"}
              onChange={(s) => { query.set(s); clear(); }} onSubmit={run} clearable />
            <Button id="file-run" primary text={busy() ? "搜索中…" : "搜索"} disabled={busy()} onPress={run} />
          </View>
          <Text style={hint}>{apps() ? "首次提交关键词时才枚举快捷方式，不会启动应用。"
            : mode() === "pinyin" ? "合并 Fff 与拼音匹配结果。示例目录内输入 zwcs，可查找「中文测试.txt」。"
            : "提交后索引所选目录，最多返回 50 条相对路径。切换目录时会释放旧索引。"}</Text>
        </View>
        <View style={{ ...card, minHeight: 280, gap: 0 }}>
          <View style={{ ...row, gap: 9, paddingBottom: 15, borderBottomWidth: 1, borderBottomColor: color.line }}>
            <Text style={label}>匹配结果</Text>
            <If when={elapsed() !== null}><Badge text={String(hits().length)} /></If>
            <View style={{ flex: 1 }} />
            <Text style={mono}>{elapsed() === null ? "" : elapsed()!.toFixed(2) + " ms"}</Text>
          </View>
          <If when={!hits().length}>
            <View style={{ ...center, paddingVertical: 37, gap: 12 }}>
              <View style={{ ...center, width: 56, height: 56, borderRadius: 17, backgroundColor: color.tint }}>
                <Glyph icon={apps() ? AppWindow : FolderSearch} color={color.accent} size={28} />
              </View>
              <Text accessibilityLiveRegion="polite" style={{ ...hint, color: error() ? color.danger : color.muted }}>
                {error() || (busy() ? "正在查询…" : elapsed() !== null ? "没有匹配项，换个关键词试试。"
                  : apps() ? "输入应用名称后按回车。" : "按回车开始搜索，或试试下面的示例。")}
              </Text>
              <If when={!apps() && !busy() && !error() && elapsed() === null}>
                <View style={{ ...row, gap: 8 }}>
                  <Each of={["lib.rs", "Cargo.toml", "中文"]}>
                    {(s) => <Button text={s()} onPress={() => { query.set(s()); run(); }} />}
                  </Each>
                </View>
              </If>
            </View>
          </If>
          <Each of={hits()}>
            {(hit, i) => (
              <View style={{ ...row, gap: 13, paddingVertical: 13, borderBottomWidth: 1, borderBottomColor: "#F0F1F6" }}>
                <View style={{ ...center, backgroundColor: color.tint, borderRadius: 9, width: 38, height: 38 }}>
                  <Glyph icon={fileIcon(hit().name)} color={color.accent} size={20} />
                </View>
                <View style={{ flex: 1, gap: 3, minWidth: 0 }}>
                  <Text style={{ ...label, fontSize: 14, numberOfLines: 1 }}>{hit().name}</Text>
                  <Text style={{ ...hint, numberOfLines: 1, textOverflow: "ellipsis-middle" }}>{hit().detail}</Text>
                </View>
                <CopyButton id={"copy-file-" + i()} text="复制路径" value={hit().path} />
              </View>
            )}
          </Each>
        </View>
      </View>
    </View>
  );
}
