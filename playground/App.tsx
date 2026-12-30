import { type ScrollRef, mount, Scroll, signal, Text, View, windowSize } from "nsh";
import { Window } from "nsh/desktop";
import { Files as Documents, Headphones, Boxes, Braces, ChevronRight, FolderSearch, LayoutGrid, Monitor, Radio, Terminal as TerminalIcon } from "nsh-icon-lucide";
import { host } from "./generated/host";
import { color, row, center, compact, focus, Glyph, Tip } from "./src/ui";
import { Icons } from "./src/Icons";
import { Audio } from "./src/Audio";
import { Terminal } from "./src/Terminal";
import { Files } from "./src/Files";
import { Workbench } from "./src/Workbench";
import { Wasm } from "./src/Wasm";
import { Runtime } from "./src/Runtime";

const tabs = [
  { id: "icons", name: "图标工坊", icon: LayoutGrid },
  { id: "files", name: "文件搜索", icon: FolderSearch },
  { id: "terminal", name: "Ghostty 终端", icon: TerminalIcon },
  { id: "audio", name: "音频播放", icon: Headphones },
  { id: "wasm", name: "Wasm 实验", icon: Braces },
  { id: "tools", name: "文件工具", icon: Documents },
  { id: "runtime", name: "宿主信息", icon: Radio },
];

function Playground() {
  const active = signal("icons");
  let scroll: ScrollRef | undefined;
  function activate(id: string) {
    active.set(id);
    scroll?.scrollTo({ y: 0, animated: false });
  }
  return (
    <View style={{ flex: 1, flexDirection: "row", backgroundColor: color.page }}>
      <View style={{ width: compact() ? 70 : 210, backgroundColor: "#191B2E",
        paddingVertical: 28, paddingHorizontal: compact() ? 12 : 16 }}>
        <View style={{ ...row, gap: 11, paddingHorizontal: 5, marginBottom: 44 }}>
          <View style={{ ...center, width: 36, height: 36, backgroundColor: "#7656EC", borderRadius: 11 }}>
            <Glyph icon={Boxes} color="#FFFFFF" size={23} />
          </View>
          <If when={!compact()}>
            <View style={{ gap: 1 }}>
              <Text style={{ color: "#B7AAFF", fontSize: 11, letterSpacing: 2, fontWeight: 700 }}>NSH</Text>
              <Text style={{ color: "#FFFFFF", fontSize: 19, fontWeight: 700 }}>Playground</Text>
            </View>
          </If>
        </View>
        <If when={!compact()}>
          <Text style={{ color: "#9095B3", fontSize: 12, marginBottom: 12, paddingLeft: 14 }}>原生能力</Text>
        </If>
        <View role="tablist" accessibilityLabel="原生能力" style={{ gap: 7 }}>
          <Each of={tabs}>
            {(tab) => (
              <View testID={"tab-" + tab().id} role="tab" accessibilityLabel={tab().name} tooltip={compact() ? <Tip text={tab().name} /> : undefined}
                accessibilityState={{ selected: active() === tab().id }} focusable
                onPress={() => activate(tab().id)} focusVisibleStyle={focus}
                style={{ ...row, height: 46, paddingHorizontal: 13, gap: 12, borderRadius: 10, cursor: "pointer",
                  backgroundColor: active() === tab().id ? "#3C355F" : "transparent" }}
                hoverStyle={{ backgroundColor: active() === tab().id ? "#453B73" : "#282B43" }}>
                <Glyph icon={tab().icon} size={20} color={active() === tab().id ? "#BBADFF" : "#A6ABC6"} />
                <If when={!compact()}>
                  <Text style={{ flex: 1, fontWeight: active() === tab().id ? 600 : 500,
                    fontSize: 14, color: active() === tab().id ? "#FFFFFF" : "#CBCEE0" }}>{tab().name}</Text>
                  <If when={active() === tab().id}><Glyph icon={ChevronRight} color="#BBADFF" size={15} /></If>
                </If>
              </View>
            )}
          </Each>
        </View>
        <View style={{ flex: 1 }} />
        <View style={{ ...row, gap: 11, marginHorizontal: 5, paddingTop: 20,
          borderTopWidth: 1, borderTopColor: "#33354A" }}>
          <View style={{ ...center, height: 36, width: 36, borderRadius: 10, backgroundColor: "#2B2E45" }}>
            <Glyph icon={Monitor} size={18} color="#D0D4ED" />
          </View>
          <If when={!compact()}>
            <View style={{ gap: 4 }}>
              <View style={{ ...row, gap: 6 }}>
                <View style={{ width: 7, height: 7, borderRadius: 4, backgroundColor: "#58D7AD" }} />
                <Text style={{ fontWeight: 600, fontSize: 13, color: "#F5F5FF" }}>Native</Text>
              </View>
              <Text style={{ color: "#A3A7C1", fontSize: 12 }}>{host.platform}</Text>
            </View>
          </If>
        </View>
      </View>
      <Scroll ref={(node) => (scroll = node)} style={{ flex: 1, minWidth: 0 }}>
        <View style={{ padding: windowSize().width < 900 ? 18 : 32, maxWidth: 1360,
          width: "100%", alignSelf: "center" }}>
          <If when={active() === "icons"}><Icons /></If>
          <If when={active() === "files"}><Files /></If>
          <If when={active() === "terminal"}><Terminal /></If>
          <If when={active() === "audio"}><Audio /></If>
          <If when={active() === "wasm"}><Wasm /></If>
          <If when={active() === "tools"}><Workbench /></If>
          <If when={active() === "runtime"}><Runtime /></If>
        </View>
      </Scroll>
    </View>
  );
}

mount(() => (
  <Window id="main" title="NSH Playground" defaultSize={{ width: 1160, height: 790 }}
    minSize={{ width: 680, height: 540 }} defaultPosition="center">
    {Playground}
  </Window>
));
