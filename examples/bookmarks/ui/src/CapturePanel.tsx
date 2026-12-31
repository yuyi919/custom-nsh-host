import { computed, signal, Text, View } from "nsh";
import { Checkbox } from "nsh/base";
import { type Capture, type Job, phaseName, splitPaths } from "./api";
import { Button, c, caption, Field, hint, row, title } from "./controls";

function Option(p: { id: string; label: string; checked: boolean; disabled: boolean; set: (v: boolean) => void }) {
  return (
    <Checkbox testID={p.id} checked={p.checked} disabled={p.disabled} accessibilityLabel={p.label}
      style={{ ...row, gap: 9, cursor: "pointer" }} onChange={e => p.set(e.checked)}
      indicatorStyle={{ ...row, justifyContent: "center", height: 18, width: 18, borderRadius: 5,
        borderWidth: 1, borderColor: p.checked ? c.accent : "#93A9A2", backgroundColor: p.checked ? c.accent : c.paper }}
      indicator={<Text style={{ fontSize: 13, color: "#FFFFFF", fontWeight: 700 }}>{p.checked ? "✓" : ""}</Text>}>
      <Text style={{ ...hint, color: c.ink }}>{p.label}</Text>
    </Checkbox>
  );
}

export function CapturePanel(p: {
  save: (request: Capture) => void; cancel: () => void; close?: () => void;
  busy: boolean; job: Job | null; initialPath: string;
}) {
  const url = signal("");
  const path = signal(p.initialPath);
  const hide = signal(false);
  const html = signal(false);
  const wait = signal("0");
  const invalid = computed(() => !html() && (!/^\d{1,5}$/.test(wait()) || Number(wait()) > 60000));
  function submit() {
    if (invalid() || p.busy || !url().trim()) return;
    p.save({ url: url().trim(), slugs: splitPaths(path()),
      options: { hideImages: hide(), htmlOnly: html(), waitMs: html() ? 0 : Number(wait()) } });
  }
  return (
    <View style={{ width: "100%", gap: 22, padding: 30, borderColor: c.line, borderWidth: 1, borderRadius: 16, backgroundColor: c.paper }}>
      <View style={{ gap: 7 }}>
        <Text style={title}>归档网页</Text>
        <Text style={hint}>用这台电脑上的浏览器保存网页。归档后可以断网阅读。</Text>
      </View>
      <View style={{ gap: 8 }}>
        <Text style={caption}>网页地址</Text>
        <Field id="url" value={url()} placeholder="https://example.com/article" disabled={p.busy}
          onChange={v => url.set(v)} onSubmit={submit}/>
      </View>
      <View style={{ gap: 8 }}>
        <Text style={caption}>虚拟分类</Text>
        <Field id="slug" value={path()} placeholder="dev/rust/lmdb, design/ui" disabled={p.busy}
          onChange={v => path.set(v)}/>
        <Text style={hint}>用 / 分层，多个分类用逗号分开。留空放入未分类。</Text>
      </View>
      <View style={{ gap: 14, borderTopWidth: 1, borderColor: c.line, paddingTop: 20 }}>
        <Text style={caption}>仅本次归档</Text>
        <View style={{ ...row, gap: 24, flexWrap: "wrap" }}>
          <Option id="hide" label="存档时隐藏图片" checked={hide()} disabled={p.busy} set={v => hide.set(v)}/>
          <Option id="html" label="跳过截图，仅归档 HTML" checked={html()} disabled={p.busy} set={v => html.set(v)}/>
        </View>
        <View style={{ ...row, gap: 12, flexWrap: "wrap" }}>
          <Text style={hint}>截图前等待</Text>
          <View style={{ width: 88 }}>
            <Field id="wait" value={wait()} disabled={html() || p.busy} placeholder="0" onChange={v => wait.set(v)}/>
          </View>
          <Text style={{ ...hint, color: invalid() ? c.danger : c.muted }}>
            {html() ? "仅 HTML 时不等待" : invalid() ? "请输入 0–60000 的整数" : "毫秒 · 0 表示页面加载后立即截图"}
          </Text>
        </View>
        <If when={hide()}><Text style={hint}>仅隐藏页面上的图片，原始 HTML 仍可能包含图像和链接。</Text></If>
      </View>
      <View style={{ ...row, gap: 12, justifyContent: "flex-end" }}>
        <If when={!p.busy && !!p.close}><Button id="close-form" text="返回" onPress={() => p.close?.()}/></If>
        <If when={p.busy && p.job?.phase === "capturing"}><Button id="cancel" text="取消抓取" onPress={p.cancel}/></If>
        <Button primary id="save" text={p.busy ? phaseName[p.job?.phase ?? ""] ?? "正在处理" : "保存归档"}
          disabled={!url().trim() || invalid() || p.busy} onPress={submit}/>
      </View>
    </View>
  );
}
