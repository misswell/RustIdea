// 17-settings: the real native Settings window on Appearance & Behavior > Appearance.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    document.getElementById("splash")?.remove();
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const actions = await import("/src/platform/actions.ts");
    try {
      (await import("/src/features/search/everywhere/store.ts")).hideSearchEverywhere();
      (await import("/src/editor/lsp/popupStore.ts")).closePopup();
    } catch {}
    const tauri = await import("/node_modules/@tauri-apps/api/window.js");
    const dpi = await import("/node_modules/@tauri-apps/api/dpi.js");
    for (const window_ of await tauri.getAllWindows()) {
      if (window_.label.startsWith("settings-")) await window_.close().catch(() => {});
      if (window_.label.startsWith("comparison-")) await window_.close().catch(() => {});
    }

    if (!(await actions.executeAction("file.settings", "appearance")))
      throw new Error("File > Settings action was not handled");
    let settings = null;
    const end = performance.now() + 30000;
    while (performance.now() < end) {
      settings = (await tauri.getAllWindows()).find((window_) => window_.label.startsWith("settings-"));
      if (settings) break;
      await sleep(200);
    }
    if (!settings) throw new Error("native Settings window did not open");
    await settings.setSize(new dpi.LogicalSize(980, 720)).catch(async (error) => {
      throw new Error(`cannot size Settings window to 980x720: ${error}`);
    });
    await settings.center().catch(() => {});
    await settings.show().catch(() => {});
    await settings.setFocus().catch(() => {});
    await sleep(3500);
    if (!(await tauri.getAllWindows()).some((window_) => window_.label === settings.label))
      throw new Error("Settings window closed while loading Appearance");
    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`main window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok", window: settings.label, settingsSize: "980x720" };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
