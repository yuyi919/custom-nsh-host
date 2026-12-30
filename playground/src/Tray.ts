import { cleanup, platform, signal } from "nsh";
import { Application, currentWindow, isAvailable, Tray } from "nsh/desktop";
import icon from "./playground-tray.svg";

export function quitPlayground() {
  Application.quit();
}

/** Install once inside the main Window, outside the pages that come and go. */
export function installTray(native: boolean) {
  const activated = signal(false);
  let dockFallback = false;
  const canHide = () => dockFallback || activated();
  if (!isAvailable) return canHide;
  const win = currentWindow();
  function show() {
    win.focus();
  }
  function showFromTray() {
    activated.set(true);
    show();
  }

  // GPUI ignores SetTray. Windows and Linux queue it without confirming a
  // tray exists. Keep a taskbar entry until actual activation proves a way back.
  if (native) {
    try {
      Tray.set({
        icon, tooltip: "NSH Playground", onClick: showFromTray,
        menu: [
          { label: "显示窗口", onSelect: showFromTray },
          { type: "separator" },
          { label: "退出", onSelect: quitPlayground },
        ],
      });
      cleanup(() => Tray.set(null));
      // A regular macOS app can also be reopened from its Dock icon.
      dockFallback = platform.os === "macos";
    } catch {
      // Keep the taskbar entry if the host refused the tray.
    }
  }

  cleanup(Application.on("reopen", show));
  cleanup(Application.on("secondInstance", show));
  win.set({ closeOnPress: false });
  win.on("closePress", ({ reason }) => {
    if (reason === "system") return quitPlayground();
    // GPUI on Linux can minimize without ever reporting the new state.
    // No timeout here: a missing notification must never stop playback.
    if (canHide()) win.hide();
    else win.minimize();
  });
  return canHide;
}
