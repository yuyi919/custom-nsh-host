import { cleanup, signal, Text, View } from "nsh";
import { Archive, ArrowUp, ChevronLeft, ChevronRight, Copy, Database, Eye, File, Fingerprint, Folder, FolderOpen, FolderPlus, GitBranch, HardDrive, PackageCheck } from "nsh-icon-lucide";
import { host } from "../generated/host";
import { fileIcons, Preview, Repository, Storage } from "./FileViews";
import { bytes, tools, type DiskReport, type FileEntry, type FilePage, type FilePreview, type GitReport, type Place } from "./tools";
import { Badge, Button, card, center, color, CopyButton, Field, focus, Glyph, Header, hint, label, mono, row, stacked, Tip, Unavailable } from "./ui";

const places: Record<string, string> = {
  home: "主目录", documents: "文档", desktop: "桌面", downloads: "下载", music: "音乐",
  pictures: "图片", videos: "视频", app: "应用目录", data: "应用数据",
};
const directories = "${dataDir}/exports";
const line = { ...hint, numberOfLines: 1, flex: 1 } as const;
const actions = { ...row, flexWrap: "wrap", gap: 8 } as const;
type Panel = "details" | "preview" | "save" | "hash";

export function Workbench() {
  if (!tools) return <Unavailable name="FileTools" />;
  const api = tools;
  const path = signal(host.workspace);
  const busy = signal(false);
  const error = signal("");
  const message = signal("");
  const page = signal<FilePage | null>(null);
  const git = signal<GitReport | null>(null);
  const disk = signal<DiskReport | null>(null);
  const folders = signal<Place[] | null>(null);
  const selected = signal<FileEntry | null>(null);
  const panel = signal<Panel>("details");
  const preview = signal<FilePreview | null>(null);
  const offset = signal(0);
  const digest = signal("");
  const expected = signal("");
  const saved = signal("");
  const target = signal("");
  const root = () => path().trim();
  const file = () => selected()?.kind === "file";
  const source = () => selected()?.path ?? "";
  const waiting = () => busy() || !root();
  let revision = 0;
  cleanup(() => { revision++; });

  function select(entry: FileEntry | null) {
    selected.set(entry);
    panel.set("details");
    message.set("");
    error.set("");
    saved.set("");
    digest.set("");
    expected.set("");
    target.set("");
    preview.set(null);
  }
  function clear(dir: string) {
    revision++;
    busy.set(false);
    path.set(dir);
    select(null);
    page.set(null);
    disk.set(null);
    git.set(null);
    folders.set(null);
  }
  async function run<T>(get: () => Promise<T>, commit: (value: T) => void) {
    if (busy()) return;
    const id = ++revision;
    error.set("");
    message.set("");
    busy.set(true);
    try {
      const value = await get();
      if (id === revision) commit(value);
    } catch (e) {
      if (id === revision) error.set(String(e));
    } finally {
      if (id === revision) busy.set(false);
    }
  }
  function browse(dir: string, at = 0) {
    clear(dir);
    offset.set(at);
    run(() => api.list(dir, at), (value) => {
      path.set(value.path);
      page.set(value);
    });
  }
  function findPlaces() {
    clear(root());
    run(() => api.places(), folders.set);
  }
  function inspect() {
    clear(root());
    run(() => api.gitStatus(root()), git.set);
  }
  function measure() {
    clear(root());
    run(() => api.analyze(root(), 50000), disk.set);
  }
  function choose(item: FileEntry) {
    if (busy()) return;
    if (item.kind === "folder") return browse(item.path);
    select(item);
  }
  function openPreview() {
    panel.set("preview");
    preview.set(null);
    run(() => api.preview(source()), preview.set);
  }
  function manage() {
    panel.set("save");
    error.set("");
    message.set("");
    target.set("");
    saved.set("");
  }
  function write(kind: "copy" | "zip" | "folder") {
    const name = target().trim();
    saved.set("");
    if (!name) return error.set("请输入导出名称。");
    run(() => kind === "folder" ? api.createFolder(name) : kind === "copy"
      ? api.copyFile(source(), name) : api.archive([source()], /\.zip$/i.test(name) ? name : name + ".zip"),
    (value) => {
      saved.set(value);
      message.set(kind === "folder" ? "目录已创建" : kind === "zip" ? "ZIP 已创建" : "副本已创建");
    });
  }
  function hash() {
    panel.set("hash");
    digest.set("");
    expected.set("");
    run(() => api.sha256(source()), digest.set);
  }
  function setExpected(value: string) {
    if (value === expected()) return;
    expected.set(value);
    // An outstanding comparison was made against the previous string.
    ++revision;
    busy.set(false);
    message.set("");
    error.set("");
  }
  function compare() {
    run(() => api.verifySha256(source(), expected().trim()), (matched) => {
      if (matched) message.set("SHA-256 一致");
      else error.set("SHA-256 不一致");
    });
  }
  function verify(file: string) {
    run(() => api.verifyArchive(file), (n) => message.set("ZIP 校验通过 · " + n + " 个文件"));
  }

  return (
    <View>
      <Header title="文件工具" detail="浏览目录、检查仓库和空间占用，按需预览或导出文件。">
        <Badge text="FileTools" good />
      </Header>
      <View style={{ gap: 16 }}>
        <View style={{ ...card, gap: 12, padding: 18 }}>
          <View style={{ ...row, gap: 10 }}>
            <Field id="tools-path" value={path()} placeholder="目录绝对路径" icon={FolderOpen}
              onChange={clear} onSubmit={() => { if (!waiting()) browse(root()); }} clearable />
            <Button id="tools-open" primary text="浏览" disabled={waiting()} onPress={() => browse(root())} />
            <Button id="tools-examples" text="示例目录" disabled={busy()} onPress={() => browse(host.samples)} />
          </View>
          <View style={actions}>
            <Button id="tools-home" text="项目目录" icon={Folder} disabled={busy()} onPress={() => browse(host.workspace)} />
            <Button id="tools-places" text="系统位置" icon={HardDrive} selected={!!folders()} disabled={busy()} onPress={findPlaces} />
            <Button id="tools-git" text="Git 状态" icon={GitBranch} selected={!!git()} disabled={waiting()} onPress={inspect} />
            <Button id="tools-disk" text="空间分析" icon={Database} selected={!!disk()} disabled={waiting()} onPress={measure} />
            <View style={{ flex: 1 }} />
            <Button id="tools-exports" text="导出目录" disabled={busy()} onPress={() => browse(directories)} />
          </View>
        </View>
        <If when={busy()}><Text style={hint}>正在处理…</Text></If>
        <If when={!!error()}><Text style={{ ...hint, color: color.danger }}>{error()}</Text></If>
        <If when={!busy() && !error() && !page() && !folders() && !git() && !disk()}>
          <View style={{ ...card, ...center, gap: 14, paddingVertical: 58 }}>
            <Glyph icon={FolderOpen} size={42} color={color.accent} />
            <Text style={label}>从一个目录开始</Text>
            <Text style={hint}>试试「示例目录」里的 JSON、CSV 和 PNG，或检查项目的 Git 状态。</Text>
            <Text style={hint}>不会在后台扫描。写入仅限应用数据里的 exports 目录，不覆盖同名文件。</Text>
          </View>
        </If>
        <If when={!!folders()}>
          <View style={card}>
            <Text style={label}>可访问的位置</Text>
            <If when={!folders()?.length}><Text style={hint}>没有获准访问的系统目录。</Text></If>
            <Each of={folders() ?? []}>{(item) => (
              <View style={{ ...row, gap: 12 }}>
                <Button icon={Folder} text={places[item().name] || item().name} onPress={() => browse(item().path)} />
                <Text style={line}>{item().path}</Text>
              </View>
            )}</Each>
          </View>
        </If>
        <If when={!!git()}><Repository report={git()!} /></If>
        <If when={!!disk()}><Storage report={disk()!} /></If>
        <If when={!!page()}>
          <View style={{ flexDirection: stacked() ? "column" : "row", gap: 16 }}>
            <View style={{ ...card, flex: stacked() ? "none" : 1, padding: 15, gap: 10 }}>
              <View style={{ ...row, gap: 8 }}>
                <Button id="tools-up" title="上一级" icon={ArrowUp} disabled={busy() || !page()?.parent} onPress={() => browse(page()!.parent)} />
                <Text style={line}>{(page()?.total ?? 0) + " 项 · 跳过 " + (page()?.skipped ?? 0) + (page()?.truncated ? " · 已截断" : "")}</Text>
                <Button id="tools-previous" title="上一页" icon={ChevronLeft} disabled={busy() || offset() === 0}
                  onPress={() => browse(root(), Math.max(0, offset() - 60))} />
                <Button id="tools-next" title="下一页" icon={ChevronRight} disabled={busy() || offset() + 60 >= (page()?.total ?? 0)}
                  onPress={() => browse(root(), offset() + 60)} />
              </View>
              <If when={!page()?.entries.length}><Text style={hint}>当前页没有可显示的条目。</Text></If>
              <View style={{ gap: 2 }}>
                <Each of={page()?.entries ?? []}>{(item, i) => (
                  <View testID={"tools-row-" + i()} role="button" focusable accessibilityLabel={item().name} tooltip={<Tip text={item().name} />}
                    onPress={() => choose(item())} focusVisibleStyle={focus}
                    style={{ ...row, height: 43, gap: 10, borderRadius: 8, paddingHorizontal: 10, cursor: "pointer",
                      backgroundColor: source() === item().path ? color.tint : color.paper }}
                    hoverStyle={{ backgroundColor: "#F3F3FA" }}>
                    <Glyph icon={fileIcons[item().icon] ?? File} size={19} color={item().kind === "folder" ? "#CB842E" : color.accent} />
                    <Text style={{ ...line, color: color.ink, fontSize: 14 }}>{item().name}</Text>
                    <If when={item().kind === "file"}><Text style={hint}>{bytes(item().bytes)}</Text></If>
                    <If when={item().kind === "folder"}><Glyph icon={ChevronRight} size={15} color={color.muted} /></If>
                  </View>
                )}</Each>
              </View>
            </View>
            <View style={{ flex: stacked() ? "none" : 1.15, minWidth: 0 }}>
              <View style={{ ...card, gap: 14, padding: 18 }}>
                <View style={{ ...row, gap: 10 }}>
                  <Text style={{ ...label, flex: 1, numberOfLines: 1 }}>{selected()?.name || "文件详情"}</Text>
                  <If when={!!selected()}><CopyButton title="复制路径" value={source()} /></If>
                </View>
                <If when={!!selected()}>
                  <Text style={hint}>{(file() ? bytes(selected()!.bytes) : selected()?.kind) +
                    (selected()?.readonly ? "  ·  只读" : "") +
                    (selected()?.modified ? "  ·  " + new Date(selected()!.modified * 1000).toISOString().slice(0, 16).replace("T", " ") + " UTC" : "")}</Text>
                </If>
                <View style={actions}>
                  <Button id="tools-preview" selected={panel() === "preview"} disabled={busy() || !file()} text="预览" icon={Eye} onPress={openPreview} />
                  <Button id="tools-sha" selected={panel() === "hash"} disabled={busy() || !file()} text="SHA-256" icon={Fingerprint} onPress={hash} />
                  <Button id="tools-manage" selected={panel() === "save"} disabled={busy()} text="导出" icon={Archive} onPress={manage} />
                  <If when={file() && /\.zip$/i.test(source())}>
                    <Button id="tools-check-selected" disabled={busy()} text="验证 ZIP" icon={PackageCheck} onPress={() => verify(source())} />
                  </If>
                </View>
                <If when={panel() === "details"}>
                  <Text style={hint}>点击文件夹进入目录，选择文件后可预览、校验或导出。链接和特殊文件仅显示元数据。</Text>
                  <Text style={hint}>支持 UTF-8 文本、JSON、CSV / TSV、OBJ 统计、PNG、JPEG、GIF 和 WebP 首帧。ZIP 和 Office 文档可查看归档目录。</Text>
                </If>
                <If when={panel() === "preview" && !!preview()}><Preview result={preview()!} /></If>
                <If when={panel() === "hash" && !!digest()}>
                  <Text style={{ ...mono, fontSize: 12 }}>{digest()}</Text>
                  <View style={actions}>
                    <CopyButton title="复制摘要" text="复制摘要" value={digest()} />
                    <Button id="tools-use-sha" text="填入当前值" onPress={() => setExpected(digest())} />
                  </View>
                  <View style={{ ...row, gap: 10 }}>
                    <Field id="tools-expected" value={expected()} placeholder="预期的 SHA-256" onChange={setExpected} onSubmit={compare} clearable />
                    <Button text="比对" id="tools-compare" primary disabled={busy() || !expected()} onPress={compare} />
                  </View>
                </If>
                <If when={panel() === "save"}>
                  <Text style={hint}>写入应用数据下的 exports，文件上限 32 MiB。每次使用新名称，归档自动补 .zip。</Text>
                  <View style={row}><Field id="tools-name" value={target()} placeholder="新文件或目录名称" onChange={target.set} clearable /></View>
                  <View style={actions}>
                    <Button id="tools-folder" text="新建" icon={FolderPlus} disabled={busy() || !target()} onPress={() => write("folder")} />
                    <Button id="tools-copy" text="复制" icon={Copy} disabled={busy() || !file() || !target()} onPress={() => write("copy")} />
                    <Button id="tools-zip" text="归档" icon={Archive} disabled={busy() || !file() || !target()} onPress={() => write("zip")} />
                  </View>
                  <If when={!!saved()}>
                    <View style={{ ...row, gap: 8 }}>
                      <Text style={line}>{saved()}</Text>
                      <CopyButton title="复制保存路径" value={saved()} />
                      <If when={/\.zip$/i.test(saved())}>
                        <Button id="tools-verify" text="验证 ZIP" disabled={busy()} onPress={() => verify(saved())} />
                      </If>
                    </View>
                  </If>
                </If>
                <If when={!!message()}><Text style={{ ...label, color: color.success }}>{message()}</Text></If>
              </View>
            </View>
          </View>
        </If>
      </View>
    </View>
  );
}
