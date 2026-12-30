// A minimal desktop surface for headless close, reopen and quit assertions.
// No AudioDeck, host bindings, audio hardware or real system tray required.
import { mount, signal, Storage, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { installTray, quitPlayground } from "./src/Tray";

function Counter(props: { native: boolean }) {
  installTray(props.native);
  const count = signal(0);
  return <View>
    <View testID="inc" onPress={() => count.set(count() + 1)}><Text>{"count " + count()}</Text></View>
    <View testID="quit" onPress={quitPlayground}><Text>退出</Text></View>
  </View>;
}

function Probe() {
  const backend = signal("");
  Storage.getItem("backend").then((value) => backend.set(value ?? "native"));
  return <If when={backend() !== ""}><Counter native={backend() === "native"} /></If>;
}

mount(() => <Window id="main">{Probe}</Window>);
