import { Image, signal, Text, View } from "nsh";
import { File, FileArchive, FileAudio, FileCode, FileImage, FileSpreadsheet, FileText, FileVideo, Folder, GitBranch, Link } from "nsh-icon-lucide";
import { bytes, type GitReport, type DiskReport, type FilePreview } from "./tools";
import { Badge, card, center, color, CopyButton, Glyph, hint, label, mono, row, stacked, Tip } from "./ui";

export const fileIcons: Record<string, string> = {
  text: FileText, table: FileSpreadsheet, archive: FileArchive, code: FileCode, audio: FileAudio,
  image: FileImage, folder: Folder, link: Link, video: FileVideo, file: File,
};

const mutedLine = { ...hint, flex: 1, numberOfLines: 1 } as const;

export function Repository(props: { report: GitReport }) {
  const git = () => props.report;
  return (
    <View style={card}>
      <View style={{ ...row, gap: 10 }}>
        <Glyph icon={GitBranch} color={color.accent} />
        <Text style={{ ...label, flex: 1, numberOfLines: 1 }}>{!git().available ? "未找到系统 Git" :
          !git().found ? "当前目录不在 Git 仓库中" : git().branch + "   ·   " + git().head.slice(0, 10)}</Text>
        <If when={git().available}><Badge text={"Git " + git().version} good /></If>
      </View>
      <If when={git().found}>
        <View style={{ ...row, gap: 12 }}>
          <Text style={mutedLine}>{git().root}</Text>
          <CopyButton value={git().root} title="复制仓库根路径" />
          <Text style={mono}>{"↑ " + git().ahead + "    ↓ " + git().behind}</Text>
        </View>
        <View style={{ ...row, flexWrap: "wrap", gap: 8 }}>
          <Badge text={"已暂存  " + git().staged} />
          <Badge text={"未暂存  " + git().unstaged} />
          <Badge text={"未跟踪  " + git().untracked} />
          <Badge text={"冲突  " + git().conflicts} good={!git().conflicts} />
        </View>
        <If when={git().changes.length === 0}><Text style={hint}>工作区干净</Text></If>
        <View style={{ gap: 6 }}>
          <Each of={git().changes}>{(change) => (
            <View style={{ ...row, gap: 12 }}>
              <Text style={{ ...mono, color: color.accent, width: 28 }}>{change().code}</Text>
              <Text style={{ ...mono, flex: 1, numberOfLines: 1 }}>{change().path}</Text>
            </View>
          )}</Each>
        </View>
        <If when={git().truncated}><Text style={hint}>仅列出前 200 项变更。</Text></If>
      </If>
      <Text style={hint}>只读查询。未跟踪的目录合并为一项，不比较子模块。</Text>
    </View>
  );
}

const palette = ["#7655DA", "#2CA598", "#CF8443", "#6489D4", "#DE718F"];
export function Storage(props: { report: DiskReport }) {
  const disk = () => props.report;
  const groups = () => disk().types.concat(disk().otherFiles ?
    [{ extension: "其他类型", files: disk().otherFiles, bytes: disk().otherBytes }] : []);
  const fraction = (size: number) => 100 * size / Math.max(1, disk().bytes);
  return (
    <View style={card}>
      <View style={{ ...row, gap: 10, flexWrap: "wrap" }}>
        <Text style={{ ...label, fontSize: 24 }}>{bytes(disk().bytes)}</Text>
        <Text style={hint}>{disk().files + " 个文件  ·  " + disk().directories + " 个子目录  ·  跳过 " + disk().skipped + " 项"}</Text>
        <View style={{ flex: 1 }} />
        <Badge text={disk().truncated ? "扫描已截断" : "扫描完成"} good={!disk().truncated} />
        <Text style={mono}>{disk().elapsedMs.toFixed(1) + " ms"}</Text>
      </View>
      <View style={{ ...row, height: 14, borderRadius: 7, backgroundColor: color.page, overflow: "hidden" }}>
        <Each of={groups()}>{(item, i) => (
          <View style={{ height: 14, flex: fraction(item().bytes), backgroundColor: palette[i() % palette.length] }} />
        )}</Each>
      </View>
      <View style={{ flexDirection: stacked() ? "column" : "row", gap: 32 }}>
        <View style={{ flex: 1, gap: 12 }}>
          <Text style={label}>文件类型</Text>
          <Each of={groups()}>{(item, i) => (
            <View style={{ ...row, gap: 8 }}>
              <View style={{ width: 10, height: 10, borderRadius: 3, backgroundColor: palette[i() % palette.length] }} />
              <Text style={{ ...mono, flex: 1, numberOfLines: 1 }}>{item().extension || "无扩展名"}</Text>
              <Text style={hint}>{item().files + " 项"}</Text>
              <Text style={{ ...mono, width: 98, textAlign: "right" }}>{bytes(item().bytes)}</Text>
            </View>
          )}</Each>
        </View>
        <View style={{ flex: 1, gap: 12, minWidth: 0 }}>
          <Text style={label}>最大的文件</Text>
          <Each of={disk().largest}>{(item) => (
            <View style={{ ...row, gap: 8 }} tooltip={<Tip text={item().path} />}>
              <Text style={mutedLine}>{item().path.split(/[\\/]/).pop()}</Text>
              <Text style={mono}>{bytes(item().bytes)}</Text>
            </View>
          )}</Each>
        </View>
      </View>
      <Text style={hint}>按文件名统计逻辑字节数。最多访问 50,000 项和 64 层子目录，跳过链接和无法读取的条目。</Text>
    </View>
  );
}

export function Preview(props: { result: FilePreview }) {
  const p = () => props.result;
  const state = signal("缩略图载入中");
  return (
    <View style={{ gap: 12 }}>
      <View style={{ ...row, gap: 10 }}>
        <Badge text={p().format} good />
        <Text style={hint}>{p().thumbnail ? p().width + " × " + p().height + "  ·  " + state() :
          p().kind === "archive" ? "仅显示归档目录" : p().kind === "model" ? "已读片段的顶点和面数" : "只读预览"}</Text>
        <If when={p().truncated}><Badge text="已截断" /></If>
      </View>
      <If when={!!p().thumbnail}>
        <View style={{ ...center, backgroundColor: color.page, borderRadius: 10, padding: 8 }}>
          <Image src={p().thumbnail} style={{ width: "100%", height: 212, objectFit: "contain" }}
            onLoad={({ size }) => state.set(size.width > 0 && size.height > 0 ? "首帧已加载" : "缩略图尺寸无效")}
            onError={() => state.set("缩略图加载失败")} />
        </View>
      </If>
      <If when={!p().thumbnail}>
        <View style={{ padding: 14, borderRadius: 10, backgroundColor: "#F5F5FC", gap: 6 }}>
          <Text style={{ ...mono, numberOfLines: 20 }}>{p().text || "空文件"}</Text>
          <If when={p().text.length > 0}>
            <View style={row}><CopyButton title="复制预览文本" text="复制预览文本" value={p().text} /></View>
          </If>
        </View>
      </If>
    </View>
  );
}
