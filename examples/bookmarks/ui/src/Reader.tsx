import { computed, effect, Image, linkedSignal, Scroll, type ScrollRef, signal, Text, View } from "nsh";
import { TextView } from "nsh/base";
import { Links } from "./Links";
import { toolsAvailable } from "./fixture";
import { splitPaths } from "./api";
import type { LibraryState } from "./library";
import { Button, c, caption, Field, hint, row, title } from "./controls";

function date(seconds: number) {
  const d = new Date(seconds * 1000);
  return [d.getFullYear(), String(d.getMonth() + 1).padStart(2,"0"), String(d.getDate()).padStart(2,"0")].join(".");
}

export function Reader(p: { state: LibraryState }) {
  const state = p.state;
  const item = () => state.current()!;
  const photo = () => item().photo;
  const view = linkedSignal<"text" | "picture">(() => {
    const current = state.current();
    return current?.photo && (current.preferPhoto || !current.markdown) ? "picture" : "text";
  });
  // A new selection invalidates edits, dialogs and the previous delete confirmation.
  const closed = () => { state.current(); return false; };
  const details = linkedSignal(closed);
  const links = linkedSignal(closed);
  const confirm = linkedSignal(closed);
  const paths = linkedSignal(() => state.current()?.slugs.join(", ") ?? "");
  const width = signal(560);
  const visibleImage = computed(() => view() === "picture" ? state.current()?.photo?.path : undefined);
  const failed = linkedSignal(() => { visibleImage(); return ""; });
  const loaded = linkedSignal(() => { visibleImage(); return false; });
  let scroll: ScrollRef | null = null;
  effect(() => {
    state.current();
    view();
    scroll?.scrollTo({ y: 0, animated: false });
  });

  return (
    <View style={{ flex: 1, minHeight: 0 }}>
      <View style={{ backgroundColor: c.paper, paddingHorizontal: 28, paddingVertical: 20, gap: 11, borderBottomWidth: 1, borderColor: c.line }}>
        <View style={{ ...row, gap: 13 }}>
          <Text style={{ ...hint, color: c.accent, fontWeight: 600, flex: 1, numberOfLines: 1 }}>{item().slugs.join("    ·    ") || "未分类"}</Text>
          <Text style={hint}>{date(item().createdAt)}</Text>
        </View>
        <Text testID="saved" style={{...title, fontSize: 22, numberOfLines: 2}}>{item().title}</Text>
        <View selectable><Text style={{...hint, numberOfLines: 1, textOverflow: "ellipsis-middle"}}>{item().url}</Text></View>
        <View style={{ ...row, gap: 7, paddingTop: 6, flexWrap: "wrap" }}>
          <Button compact id="markdown" text="阅读正文" active={view() === "text"} onPress={() => view.set("text")}/>
          <Button compact id="picture" text={photo() ? "网页长图" : "未保存截图"} disabled={!photo()}
            active={view() === "picture"} onPress={() => view.set("picture")}/>
          <View style={{ flex: 1 }}/>
          <Button compact id="links" text="双向链接" active={links()}
            onPress={() => { links.set(!links()); details.set(false); scroll?.scrollTo({y:0,animated:false}); }}/>
          <If when={toolsAvailable}><Button compact id="rebuild" text="重新清洗" disabled={state.busy()}
            onPress={() => void state.run({ op: "rebuild", id: item().id })}/></If>
          <Button compact id="details" text="归档信息" active={details()}
            onPress={() => { details.set(!details()); links.set(false); confirm.set(false); scroll?.scrollTo({y:0,animated:false}); }}/>
        </View>
      </View>
      <Scroll ref={ref => { scroll = ref; }} style={{ flex: 1, minHeight: 0 }}>
        <View style={{ padding: 22, gap: 16, alignItems: "center" }}>
          <If when={!!item().issue}>
            <Text style={{ ...hint, color: c.danger }}>{item().issue}</Text>
          </If>
          <If when={links()}><Links state={state} id={item().id}/></If>
          <If when={details()}>
            <View style={{ backgroundColor: c.paper, borderRadius: 13, borderColor: c.line, borderWidth: 1, padding: 22, width: "100%", gap: 12 }}>
              <Text style={caption}>编辑虚拟分类</Text>
              <View style={{ ...row, gap: 9 }}>
                <View style={{ flex: 1 }}>
                  <Field id="edit-slugs" value={paths()} onChange={v => paths.set(v)} placeholder="用逗号分隔多条路径"/>
                </View>
                <Button id="retag" text="保存分类" primary disabled={state.busy()}
                  onPress={() => void state.run({ op: "retag", id: item().id, slugs: splitPaths(paths()) })}/>
              </View>
              <Text style={hint}>{(item().options.htmlOnly ? "仅 HTML" : "HTML、MHTML 与 WebP") +
                (item().options.hideImages ? "   ·   隐藏图片" : "") + "   ·   等待 " + item().options.waitMs + " ms"}</Text>
              <View selectable style={{ gap: 6 }}>
                <Text style={hint}>{"原始 HTML   " + item().sourcePath}</Text>
                <Text style={hint}>{"BLAKE3   " + item().sourceHash}</Text>
                <Text style={hint}>{"渲染 HTML   " + item().domPath}</Text>
                <If when={!!item().mhtmlPath}><Text style={hint}>{"MHTML   " + item().mhtmlPath}</Text></If>
                <If when={!!photo()}><Text style={hint}>{"WebP   " + photo()?.path}</Text></If>
              </View>
              <View style={{ ...row, flexWrap: "wrap", gap: 8 }}>
                <Button id="delete" text={confirm() ? "确认删除归档" : "删除归档"} danger compact disabled={state.busy()}
                  onPress={() => { if (!confirm()) confirm.set(true); else void state.run({ op: "remove", id: item().id }); }}/>
                <If when={confirm()}><Button id="keep" compact text="取消" onPress={() => confirm.set(false)}/></If>
              </View>
            </View>
          </If>
          <If when={view() === "text"}>
            <View style={{ width: "100%", maxWidth: 816, padding: 30, backgroundColor: c.paper, gap: 22,
                borderColor: c.line, borderWidth: 1, borderRadius: 13 }}>
              <If when={!!item().markdown}>
                <TextView testID="body" markdown={item().markdown ?? ""} selectable links="report" contextMenu={[]}
                  renderImage={image => <Text style={hint}>{image.alt ?? ""}</Text>}
                  styles={{ root: { fontSize: 16, color: "#283F3A", lineHeight: 27 },
                    heading: { color: c.ink, fontWeight: 700 }, link: { color: c.accent } }}/>
              </If>
              <If when={!item().markdown}>
                <Text style={hint}>{toolsAvailable ? "原件已保存。点击「重新清洗」可以离线重试。" : "原件已保存。下次启用归档工具后可重新清洗。"}</Text>
              </If>
              <If when={item().pages > 1}>
                <View style={{ ...row, justifyContent: "space-between", gap: 8 }}>
                  <Button compact id="previous" text="上一页" disabled={!state.page()}
                    onPress={() => void state.select(item().id, state.page() - 1)}/>
                  <Text style={hint}>{(state.page() + 1) + " / " + item().pages}</Text>
                  <Button compact id="next" text="下一页" disabled={state.page() + 1 >= item().pages}
                    onPress={() => void state.select(item().id, state.page() + 1)}/>
                </View>
              </If>
            </View>
          </If>
          <If when={view() === "picture" && !!photo()}>
            <View style={{ width: "100%", gap: 9 }}>
              <Text testID={loaded() ? "image-ready" : "image-status"} style={hint}>
                {photo()?.width + " × " + photo()?.height + "   ·   WebP" + (loaded() ? "" : "   ·   读取本地文件")}
              </Text>
              <If when={!!failed()}><Text style={{ ...hint, color: c.danger }}>{failed()}</Text></If>
              <View onLayout={e => { if (e.bounds.size.width > 0) width.set(Math.floor(e.bounds.size.width)); }}
                style={{ width: "100%", alignItems: "center" }}>
                <Image testID="screenshot" src={photo()?.path} onLoad={() => loaded.set(true)}
                  onError={e => failed.set("无法读取长图，" + e.message)}
                  style={{ width: width(), height: Math.round(width() * (photo()?.height ?? 1) / (photo()?.width ?? 1)),
                    objectFit: "contain", backgroundColor: c.paper }}/>
              </View>
            </View>
          </If>
        </View>
      </Scroll>
    </View>
  );
}
