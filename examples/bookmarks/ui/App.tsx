import { mount, Scroll, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { library } from "./src/library";
import { search } from "./src/search";
import { CapturePanel } from "./src/CapturePanel";
import { Button, c, Field, hint, row } from "./src/controls";
import { Explorer } from "./src/Explorer";
import { Reader } from "./src/Reader";
import { phaseName } from "./src/api";

function App() {
  const state = library();
  const query = search(state);
  const path = signal("");
  function add(folder: string) {
    state.error.set("");
    query.clear();
    path.set(folder);
    state.adding.set(true);
  }
  return (
    <View style={{ flex: 1, flexDirection: "row", backgroundColor: c.bg }}>
      <Explorer state={state} query={query} newItem={add}/>
      <View style={{ flex: 1, minWidth: 0 }}>
        <View style={{ ...row, paddingHorizontal: 25, paddingVertical: 17, backgroundColor: c.paper,
          borderBottomColor: c.line, borderBottomWidth: 1, gap: 10 }}>
          <View style={{ flex: 1 }}>
            <Field id="query" value={query.input()} placeholder="搜索标题、分类或正文" onChange={v => query.input.set(v)}
              onSubmit={() => void query.submit()}/>
          </View>
          <If when={!!query.active()}><Button id="clear" text="清除" onPress={query.clear}/></If>
          <Button id="search" primary text={query.pending() ? "检索中" : "搜索"} disabled={query.pending()}
            onPress={() => void query.submit()}/>
        </View>
        <If when={!!state.error()}>
          <View style={{ ...row, gap: 12, paddingHorizontal: 24, paddingVertical: 14, backgroundColor: "#FFF1E9" }}>
            <Text testID="error" accessibilityLiveRegion="polite" style={{...hint, flex: 1, color: c.danger}}>{state.error()}</Text>
            <Button id="dismiss" text="知道了" compact onPress={() => state.error.set("")}/>
          </View>
        </If>
        <If when={state.busy() && !state.adding()}>
          <Text style={{ ...hint, padding: 12 }}>{phaseName[state.job()?.phase ?? ""] ?? "正在更新归档"}</Text>
        </If>
        <If when={state.loading()}><Text style={{...hint, padding: 24}}>正在打开本地书签库…</Text></If>
        <If when={state.adding()}>
          <Scroll style={{flex: 1}}>
            <View style={{ paddingHorizontal: 26, paddingVertical: 30, alignItems: "center" }}>
              <View style={{ maxWidth: 660, width: "100%" }}>
                <CapturePanel initialPath={path()} busy={state.busy()} job={state.job()} cancel={state.cancel}
                  close={state.current() ? () => state.adding.set(false) : undefined}
                  save={request => void state.run({ op: "capture", request })}/>
              </View>
            </View>
          </Scroll>
        </If>
        <If when={!!state.current() && !state.adding()}><Reader state={state}/></If>
      </View>
    </View>
  );
}

mount(() => (
  <Window id="main" title="Folio  ·  本地书签" defaultSize={{width:1160,height:790}}
    minSize={{width:860,height:640}} defaultPosition="center">
    {App}
  </Window>
));
