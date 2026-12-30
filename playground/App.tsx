import { type ScrollRef, mount, Scroll, signal, Text, View, windowSize } from "nsh";
import { Window } from "nsh/desktop";
import { Files as Documents, Headphones, Boxes, Braces, ChevronRight, FolderSearch, LayoutGrid, Database, Disc3, Power, Radio, Terminal as TerminalIcon } from "nsh-icon-lucide";
import { host } from "./generated/host";
import { color, row, center, compact, focus, Glyph, Tip } from "./src/ui";
import { Icons } from "./src/Icons";
import { Audio } from "./src/Audio";
import { Terminal } from "./src/Terminal";
import { Files } from "./src/Files";
import { Workbench } from "./src/Workbench";
import { Wasm } from "./src/Wasm";
import { Search } from "./src/Search";
import { Spotify } from "./src/Spotify";
import { installTray, quitPlayground } from "./src/Tray";
import { Runtime } from "./src/Runtime";

const tabs = [
  { id: "icons", name: "图标工坊", icon: LayoutGrid },
  { id: "files", name: "文件搜索", icon: FolderSearch },
  { id: "search", name: "混合检索", icon: Database },
  { id: "terminal", name: "Ghostty 终端", icon: TerminalIcon },
  { id: "audio", name: "音频播放", icon: Headphones },
  { id: "spotify", name: "Spotify", icon: Disc3 },
  { id: "wasm", name: "Wasm 实验", icon: Braces },
  { id: "tools", name: "文件工具", icon: Documents },
  { id: "runtime", name: "宿主信息", icon: Radio },
];

function Playground() {
  const canHide = installTray(host.backend === "native");
  const active = signal("icons");
  const openedAudio = signal(false);
  const short = () => windowSize().height < 720;
  let scroll: ScrollRef | undefined;
  function activate(id: string) {
    if (id === "audio") openedAudio.set(true);
    active.set(id);
    scroll?.scrollTo({ y: 0, animated: false });
  }
  return (
    <View style={{ flex: 1, flexDirection: "row", backgroundColor: color.page }}>
      <View style={{ width: compact() ? 70 : 210, backgroundColor: "#191B2E",
        paddingVertical: short() ? 12 : 28, paddingHorizontal: compact() ? 12 : 16 }}>
        <View style={{ ...row, gap: 11, paddingHorizontal: 5, marginBottom: short() ? 14 : 36 }}>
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
        <If when={!compact() && !short()}>
          <Text style={{ color: "#9095B3", fontSize: 12, marginBottom: 12, paddingLeft: 14 }}>原生能力</Text>
        </If>
        <View role="tablist" accessibilityLabel="原生能力" style={{ gap: short() ? 3 : 7 }}>
          <Each of={tabs}>
            {(tab) => (
              <View testID={"tab-" + tab().id} role="tab" accessibilityLabel={tab().name} tooltip={compact() ? <Tip text={tab().name} /> : undefined}
                accessibilityState={{ selected: active() === tab().id }} focusable
                onPress={() => activate(tab().id)} focusVisibleStyle={focus}
                style={{ ...row, height: short() ? 38 : 46, paddingHorizontal: 13, gap: 12, borderRadius: 10, cursor: "pointer",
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
        <If when={!compact() && !short()}>
          <Text style={{ color: "#B3B7CF", fontSize: 12, lineHeight: 18, marginHorizontal: 12, marginBottom: 10 }}>
            {canHide() ? "关闭窗口后留在托盘" : host.backend === "native"
              ? "点击一次托盘图标，关窗时即可收至托盘。" : "关窗时最小化到任务栏"}
          </Text>
        </If>
        <View style={{ borderTopWidth: 1, borderTopColor: "#33354A", paddingTop: short() ? 6 : 12 }}>
          <View testID="playground-quit" role="button" focusable accessibilityLabel="退出 Playground"
            tooltip={<Tip text="停止播放并退出 Playground" />} focusVisibleStyle={focus}
            onPress={quitPlayground} hoverStyle={{ backgroundColor: "#392F47" }}
            style={{ ...row, height: 42, gap: 12, paddingHorizontal: 13, borderRadius: 10, cursor: "pointer" }}>
            <Glyph icon={Power} size={20} color="#E6ACBB" />
            <If when={!compact()}>
              <Text style={{ color: "#E2DDE9", fontSize: 14, fontWeight: 500 }}>退出应用</Text>
            </If>
          </View>
        </View>
      </View>
      <Scroll ref={(node) => (scroll = node)} style={{ flex: 1, minWidth: 0 }}>
        <View style={{ padding: windowSize().width < 900 ? 18 : 32, maxWidth: 1360,
          width: "100%", alignSelf: "center" }}>
          <If when={active() === "icons"}><Icons /></If>
          <If when={active() === "files"}><Files /></If>
          <If when={active() === "search"}><Search /></If>
          <If when={active() === "terminal"}><Terminal /></If>
          {/* Lazy mount once. Leaving this tab must not dispose the user's player. */}
          <If when={openedAudio()}>
            <View style={{ display: active() === "audio" ? "flex" : "none" }}><Audio /></View>
          </If>
          <If when={active() === "spotify"}><Spotify /></If>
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
