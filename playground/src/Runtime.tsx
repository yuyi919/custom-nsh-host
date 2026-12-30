import { locale, pixelRatio, platform, Text, View, windowSize } from "nsh";
import { Icon } from "nsh-icon";
import { Headphones, Blocks, Braces, Check, CircleAlert, Files, FolderSearch, LayoutGrid, Monitor, Package, Search, Terminal } from "nsh-icon-lucide";
import { hasSearch } from "./searchDemo";
import { tools } from "./tools";
import { hasAudio } from "./Audio";
import { hasGhostty } from "./Terminal";
import { host } from "../generated/host";
import { hasFff, hasWasm, quick } from "./native";
import { Badge, card, center, color, CopyButton, Glyph, Header, hint, label, mono, row, stacked } from "./ui";

function details() {
  return {
    "构建来源": host.source,
    "宿主版本": "NSH " + host.version,
    "目标平台": host.platform,
    "系统版本": platform.version || "未知",
    "窗口尺寸": `${Math.round(windowSize().width)} × ${Math.round(windowSize().height)}`,
    "像素比例": `${pixelRatio()}×`,
    "语言": locale(),
  };
}

export function Runtime() {
  const capabilities = [
    { title: "Fff", description: "工作区文件匹配", icon: FolderSearch, active: hasFff },
    { title: "混合检索", description: "SQLite、heed、向量索引与 SDR", icon: Search, active: hasSearch },
    { title: "Icon · Lucide", description: "原生 SVG 渲染", icon: LayoutGrid, active: !!Icon && !!Blocks },
    { title: "Ghostty", description: "原生终端与本地会话", icon: Terminal, active: hasGhostty },
    { title: "AudioDeck", description: host.advancedAudio ? "流媒体、循环、切换与混音" : "本地音频与在线流媒体", icon: Headphones, active: hasAudio },
    { title: "WasmInstance", description: "加载模块与读写内存", icon: Braces, active: hasWasm },
    { title: "FileTools", description: "目录、Git、预览与归档", icon: Files, active: !!tools },
    { title: "QuickSearch", description: quick ? (quick.appsReady() ? "应用列表已加载" : "尚未枚举应用") : "仅限 Windows 构建",
      icon: Search, active: !!quick },
  ];
  return (
    <View>
      <Header title="宿主信息" detail="查看当前连接的 Native 构建与实际可用的模块。">
        <CopyButton primary text="复制诊断" id="copy-info"
          value={JSON.stringify({ ...details(), modules: host.modules, capabilities: capabilities.map(({title,active}) => ({title,active})) }, null, 2)} />
      </Header>
      <View style={{ gap: 20 }}>
        <View style={{ flexDirection: stacked() ? "column" : "row", gap: 20 }}>
          <View style={{ ...card, flex: stacked() ? "none" : 1 }}>
            <View style={{ ...row, gap: 9 }}>
              <Glyph icon={Monitor} color={color.accent} />
              <Text style={label}>运行环境</Text>
            </View>
            <Each of={Object.entries(details())}>
              {(item) => (
                <View style={{ ...row, gap: 12 }}>
                  <Text style={hint}>{item()[0]}</Text>
                  <Text style={{ ...mono, flex: 1, textAlign: "right" }}>{item()[1]}</Text>
                </View>
              )}
            </Each>
          </View>
          <View style={{ ...card, flex: stacked() ? "none" : 1 }}>
            <View style={{ ...row, gap: 9 }}>
              <Glyph icon={Blocks} color={color.accent} />
              <Text style={label}>功能可用性</Text>
            </View>
            <Each of={capabilities}>
              {(cap) => (
                <View style={{ ...row, gap: 12 }}>
                  <View style={{ ...center, width: 38, height: 38, borderRadius: 10, backgroundColor: color.page }}>
                    <Glyph icon={cap().icon} color={color.muted} />
                  </View>
                  <View style={{ flex: 1, gap: 4 }}>
                    <Text style={{ ...label, fontSize: 14 }}>{cap().title}</Text>
                    <Text style={hint}>{cap().description}</Text>
                  </View>
                  <View style={{ ...row, gap: 5 }}>
                    <Glyph icon={cap().active ? Check : CircleAlert} color={cap().active ? color.success : color.faint} size={15} />
                    <Text style={{ ...hint, color: cap().active ? color.success : color.muted }}>
                      {cap().active ? "可用" : "未提供"}
                    </Text>
                  </View>
                </View>
              )}
            </Each>
          </View>
        </View>
        <View style={card}>
          <View style={{ ...row, gap: 9 }}>
            <Glyph icon={Package} color={color.accent} />
            <Text style={label}>宿主注册表</Text>
          </View>
          <Each of={host.modules}>
            {(entry) => (
              <View style={{ ...row, gap: 9, flexWrap: "wrap", borderTopWidth: 1, borderTopColor: color.line, paddingTop: 14 }}>
                <Text style={{ ...mono, minWidth: 185, flex: 1 }}>{entry().name}</Text>
                <Each of={entry().exports}>{(item) => <Badge text={item()} />}</Each>
              </View>
            )}
          </Each>
        </View>
      </View>
    </View>
  );
}
