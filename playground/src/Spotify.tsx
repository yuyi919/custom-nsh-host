import { cleanup, computed, openUrl, signal, Text, View } from "nsh";
import { ExternalLink, Link2 } from "nsh-icon-lucide";
import { spotifyLink } from "./spotifyLink";
import { Button, card, color, CopyButton, Field, Header, hint, label, mono, row } from "./ui";

export function Spotify() {
  const input = signal("");
  const url = computed(() => spotifyLink(input()));
  const invalid = () => !!input().trim() && !url();
  const status = signal<"idle" | "opening" | "opened" | "failed">("idle");
  let revision = 0;
  cleanup(() => { ++revision; });

  function edit(value: string) {
    ++revision;
    input.set(value);
    status.set("idle");
  }

  async function launch() {
    const target = url();
    if (!target || status() === "opening") return;
    const request = revision;
    status.set("opening");
    const { opened } = await openUrl(target).catch(() => ({ opened: false }));
    if (request === revision) status.set(opened ? "opened" : "failed");
  }

  return (
    <View>
      <Header title="Spotify" detail="链接会在系统浏览器或 Spotify 客户端中打开。请在 Spotify 中登录并播放。" />
      <View style={card}>
        <Text style={label}>分享链接或 Spotify URI</Text>
        <View style={row}>
          <Field id="spotify-input" icon={Link2} value={input()} clearable onChange={edit}
            placeholder="粘贴 https://open.spotify.com/… 或 spotify:track:…" />
        </View>
        <Text style={hint}>支持歌曲、专辑、艺人、歌单、播客节目和单集。粘贴后只在本地检查格式。</Text>
        <View style={{ gap: 12, paddingTop: 18, borderTopWidth: 1, borderTopColor: color.line }}>
          <Text style={label}>打开地址</Text>
          <View style={{ padding: 14, backgroundColor: color.page, borderRadius: 10 }}>
            <If when={!!url()}>
              <View selectable><Text style={mono}>{url()}</Text></View>
            </If>
            <If when={!url()}>
              <Text accessibilityLiveRegion="polite" style={{ ...hint, color: invalid() ? color.danger : color.muted }}>
                {invalid() ? "无法识别，请检查 Spotify 链接或 URI 是否完整。" : "粘贴后可预览去掉分享参数的链接。"}
              </Text>
            </If>
          </View>
        </View>
        <View style={{ ...row, gap: 10, flexWrap: "wrap" }}>
          <Button id="spotify-open" primary icon={ExternalLink} disabled={!url() || status() === "opening"}
            text={status() === "opening" ? "正在打开…" : "打开 Spotify"} onPress={launch} />
          <CopyButton id="spotify-copy" text="复制链接" value={url()} />
        </View>
        <If when={status() === "opened" || status() === "failed"}>
          <Text accessibilityLiveRegion="polite" style={{ ...hint, color: status() === "opened" ? color.success : color.danger }}>
            {status() === "opened" ? "链接已交给系统，请在 Spotify 中点击播放。" : "无法打开 Spotify。请复制链接，在浏览器中打开。"}
          </Text>
        </If>
      </View>
    </View>
  );
}
