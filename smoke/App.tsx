import { mount, Text } from "nsh";
import { Window } from "nsh/desktop";
import { Fff } from "dschat-native";

function App() {
  return <Text>{typeof Fff.search === "function" ? "Search ready" : "Search missing"}</Text>;
}

mount(() => <Window id="main">{App}</Window>);
