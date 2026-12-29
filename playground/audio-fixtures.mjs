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

// Tests and opt-in demos use a loopback-only, real-time HTTP stream without Content-Length.
export async function fixtureServer() {
  const wave = signal(330, 30);
  const header = 44;
  const bytesPerSecond = wave.readUInt32LE(28);
  const packet = bytesPerSecond / 4;
  const server = createServer((request, response) => {
    if (request.method !== "GET" || request.url !== "/live.wav") {
      response.writeHead(404).end();
      return;
    }
    response.writeHead(200, { "Content-Type": "audio/wav" });
    const origin = performance.now();
    let sent = 0;
    let timer;
    function schedule() {
      // Use a sample clock so timer rounding doesn't accumulate over 30 s.
      const due = origin + sent * 1000 / bytesPerSecond;
      timer = setTimeout(send, Math.max(0, due - performance.now()));
    }
    function send() {
      if (response.destroyed) return;
      const first = sent === 0 ? 0 : header + sent;
      sent += packet;
      const chunk = wave.subarray(first, header + sent);
      if (header + sent >= wave.length) return response.end(chunk);
      if (response.write(chunk)) schedule();
      else response.once("drain", schedule);
    }
    response.once("close", () => clearTimeout(timer));
    send();
  });
  server.maxConnections = 8;
  await new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });
  return {
    url: "http://127.0.0.1:" + server.address().port + "/live.wav",
    close() { server.close(); server.closeAllConnections(); },
  };
}
