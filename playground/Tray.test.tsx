import { expect, open, test } from "nsh/test";

// The target driver cannot emulate reopening a desktop app or inspect quit().
for (const platform of ["linux", "windows", "macos"] as const) {
  for (const backend of ["native", "gpui"] as const) {
    test(backend + " " + platform + " preserves window state and exits explicitly", async () => {
      const app = await open("./TrayProbe.tsx", {
        platform, storage: { backend }, width: 680, height: 540,
      });
      await app.waitFor("id:inc");
      await app.press("id:inc");
      await app.waitFor("count 1");
      const win = app.window("main");
      await win.pressClose();
      await app.wait(1250);
      expect(app.quit()).toBe(false);
      expect(app.windowIds()).toEqual(["main"]);
      expect(win.state()?.visible).toBe(false);
      expect(win.state()?.minimized).toBe(backend === "gpui" || platform !== "macos");
      await app.reopen();
      expect(win.state()?.visible).toBe(true);
      expect(win.state()?.focused).toBe(true);
      await app.waitFor("count 1");
      await app.press("id:quit");
      expect(app.quit()).toBe(true);
    });
  }
}
