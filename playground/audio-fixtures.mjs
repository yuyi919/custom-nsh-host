// Quiet synthetic diagnostics, generated locally. No music or network assets.
import { writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";

function signal(hz, seconds) {
  const rate = 24000;
  const frames = rate * seconds;
  const wav = Buffer.alloc(44 + frames * 2);
  wav.write("RIFF", 0);
  wav.writeUInt32LE(wav.length - 8, 4);
  wav.write("WAVEfmt ", 8);
  wav.writeUInt32LE(16, 16);
  wav.writeUInt16LE(1, 20);
  wav.writeUInt16LE(1, 22);
  wav.writeUInt32LE(rate, 24);
  wav.writeUInt32LE(rate * 2, 28);
  wav.writeUInt16LE(2, 32);
  wav.writeUInt16LE(16, 34);
  wav.write("data", 36);
  wav.writeUInt32LE(frames * 2, 40);
  for (let i = 0; i < frames; i++) {
    const phase = 2 * Math.PI * hz * i / rate;
    const gate = 0.65 + 0.35 * Math.cos(4 * Math.PI * i / rate);
    const edge = Math.min(1, i / 300, (frames - i) / 300);
    wav.writeInt16LE(Math.round(3500 * edge * gate * Math.sin(phase)), i * 2 + 44);
  }
  return wav;
}

export function makeAudio(out) {
  return [330, 550].map((hz) => {
    const path = join(out, "probe-" + hz + ".wav");
    writeFileSync(path, signal(hz, 12));
    return path;
  });
}

// Only during NSH tests. Deliberately omit Content-Length and withhold EOF.
export async function fixtureServer() {
  const wave = signal(330, 30);
  const server = createServer((request, response) => {
    if (request.method !== "GET" || request.url !== "/live.wav") {
      response.writeHead(404).end();
      return;
    }
    response.writeHead(200, { "Content-Type": "audio/wav" });
    let at = 0;
    const interval = setInterval(() => {
      if (at === wave.length || response.writableNeedDrain) return;
      const next = Math.min(at + 4096, wave.length);
      response.write(wave.subarray(at, next));
      at = next;
    }, 30);
    response.on("close", () => clearInterval(interval));
  });
  await new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });
  return {
    url: "http://127.0.0.1:" + server.address().port + "/live.wav",
    close() { server.close(); server.closeAllConnections(); },
  };
}
