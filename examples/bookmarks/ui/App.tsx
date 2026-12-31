import { mount, Scroll, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { library } from "./src/library";
import { CapturePanel } from "./src/CapturePanel";
import { Button, c, hint, title } from "./src/controls";

function App() {
  const state = library();
  return (
    <Scroll style={{ flex: 1, backgroundColor: c.bg }}>
      <View style={{ padding: 32, alignItems: "center" }}>
        <View style={{ maxWidth: 664, width: "100%", gap: 18 }}>
          <Text style={title}>Folio  ·  本地书签</Text>
          <If when={!!state.error()}><Text testID="error" style={{...hint, color: c.danger}}>{state.error()}</Text></If>
          <If when={state.adding()}>
            <CapturePanel initialPath="" busy={state.busy()} job={state.job()} cancel={state.cancel}
              save={request => void state.run({ op: "capture", request })}/>
          </If>
          <If when={!!state.current() && !state.adding()}>
            <Text testID="saved" style={title}>{state.current()?.title}</Text>
            <Text style={hint}>{state.current()?.slugs.join(" · ")}</Text>
            <Text style={hint}>{state.current()?.markdown}</Text>
            <Button id="new" text="新建归档" onPress={() => state.adding.set(true)}/>
          </If>
        </View>
      </View>
    </Scroll>
  );
}

mount(() => (
  <Window id="main" title="Folio  ·  本地书签" defaultSize={{width:1160,height:790}}
    minSize={{width:860,height:640}} defaultPosition="center">
    {App}
  </Window>
));
