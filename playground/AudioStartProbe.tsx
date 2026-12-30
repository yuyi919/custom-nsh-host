// Test entry only. Button presses in separate frames cannot exercise a
// stop or disposal in the very same JS turn as the original play request.
import { mount, signal, Text } from "nsh";
import { Window } from "nsh/desktop";
import * as Native from "baldron-nsh-native";
import type { Deck } from "./src/Audio";
import { host } from "./generated/host";

async function cancelled(task: Promise<void>) {
  try {
    await task;
  } catch (error) {
    if (String(error).includes("playback cancelled")) return;
    throw error;
  }
  throw Error("cancelled playback started");
}

async function probe() {
  const { AudioDeck } = Native as typeof Native & { AudioDeck?: new () => Deck };
  if (!AudioDeck) throw Error("missing AudioDeck");
  const deck: Deck = new AudioDeck();
  try {
    if (!deck.playFileAsync || !deck.streamFileAsync || !deck.playUrlAsync) throw Error("missing async methods");
    const first = cancelled(deck.playFileAsync(host.clips[0]));
    deck.stop();
    await first;
    if (deck.status().state !== "stopped" || deck.status().rate) throw Error("device still active");

    // A refused synchronous replacement must still supersede a pending play.
    const second = cancelled(deck.streamFileAsync(host.clips[1]));
    try {
      deck.playUrl("file:///invalid");
      throw Error("invalid URL accepted");
    } catch (error) {
      if (!String(error).includes("HTTP(S)")) throw error;
    }
    await second;
    const last = cancelled(deck.playFileAsync(host.clips[0]));
    deck.dispose();
    await last;
    return "cancelled";
  } finally {
    deck.dispose();
  }
}

function Probe() {
  const result = signal("pending");
  probe().then(result.set, (e) => result.set("error " + String(e)));
  return <Text>{result()}</Text>;
}

mount(() => <Window id="main">{Probe}</Window>);
