import { Icon } from "nsh-icon";
import { Search } from "./lucide";
import { mount, Text } from "nsh";
import { Window } from "nsh/desktop";
import { Fff } from "baldron-nsh-native";

function App() {
  return <><Icon icon={Search} label="Lucide search icon" /><Text>{typeof Fff.search === "function" ? "Search ready" : "Search missing"}</Text></>;
}

mount(() => <Window id="main">{App}</Window>);
