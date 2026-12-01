// 01-welcome: close the real project and leave the pinned Welcome screen with its recent projects.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    document.getElementById("splash")?.remove();
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const waitFor = async (fn, label, timeout = 60000) => {
      const end = performance.now() + timeout;
      while (performance.now() < end) {
        if (await fn()) return;
        await sleep(100);
      }
      throw new Error(`${label} timed out`);
    };
    const project = await import("/src/platform/project.ts");
    const actions = await import("/src/platform/actions.ts");
    try {
      (await import("/src/features/search/everywhere/store.ts")).hideSearchEverywhere();
      (await import("/src/editor/lsp/popupStore.ts")).closePopup();
    } catch {}
    const run = await import("/src/features/run/store.ts");
    if (run.runningSessions().length) {
      const ids = run.runningSessions().map((session) => session.id);
      await Promise.all(ids.map((id) => run.stopSession(id)));
      await run.waitForExit(ids, 15000).catch(() => {});
    }
    const debug = await import("/src/features/debugger/state.ts");
    const live = Object.values(debug.useDebug.getState().sessions).filter((session) => debug.isLive(session));
    for (const session of live) await debug.stopSession(session.id);
    if (live.length) await waitFor(() => !Object.values(debug.useDebug.getState().sessions).some(debug.isLive), "debug stop");
    const tauri = await import("/node_modules/@tauri-apps/api/window.js");
    for (const window_ of await tauri.getAllWindows())
      if (window_.label.startsWith("settings-")) await window_.close().catch(() => {});

    const editor = (await import("/src/workbench/contributions.ts")).maybeEditorService();
    const dirty = [...(editor?.dirtyDocumentIds?.() ?? []), ...(editor?.untitledDirtyDocumentIds?.() ?? [])];
    if (dirty.length) throw new Error(`refusing to close the project with dirty buffers: ${JSON.stringify(dirty)}`);
    if (project.useProject.getState().project) {
      if (!(await actions.executeAction("file.closeProject"))) throw new Error("File > Close Project was not handled");
      await waitFor(() => !project.useProject.getState().project, "project close");
    }
    await waitFor(() => document.body.innerText.includes("Welcome to OpenIDEA"), "Welcome window");
    await waitFor(() => !!document.querySelector('[aria-label="Search recent projects"]'), "recent project search");
    const input = document.querySelector('[aria-label="Search recent projects"]');
    if (input instanceof HTMLInputElement && input.value) {
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
      setter?.call(input, "");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    }
    await waitFor(
      () =>
        (document.body.innerText ?? "").includes("tg-tenant-fork") &&
        (document.body.innerText ?? "").includes("OpenIDEA"),
      "recent projects",
      30000,
    );
    await sleep(400);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok" };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
