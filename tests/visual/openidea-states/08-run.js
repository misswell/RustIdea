// 08-run: launch the project's real TgTenantApplication configuration and leave the live
// Spring/Dubbo run console open. The process is intentionally left for the capture harness.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    document.getElementById("splash")?.remove();
    const ROOT = "/Users/guofeng/Code/cscec3b/tg-tenant-fork";
    const BASE = `${ROOT}/tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirController.java`;
    const FILES = [
      `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirControllerTest.java`,
      `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/cmp/controller/CmpQuotaLevelControllerTest.java`,
      `${ROOT}/tg-tenant-server/src/main/resources/bootstrap.yml`,
    ];
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const waitFor = async (fn, label, timeout = 120000) => {
      const end = performance.now() + timeout;
      while (performance.now() < end) {
        if (await fn()) return;
        await sleep(150);
      }
      throw new Error(`${label} timed out`);
    };
    const project = await import("/src/platform/project.ts");
    const actions = await import("/src/platform/actions.ts");
    const open = await import("/src/features/search/common/open.ts");
    const tw = await import("/src/workbench/toolwindows/store.ts");
    const pt = await import("/src/features/project-tree/store.ts");
    const ctrl = await import("/src/editor/core/controller.ts");
    const run = await import("/src/features/run/store.ts");

    try {
      (await import("/src/features/search/everywhere/store.ts")).hideSearchEverywhere();
      (await import("/src/editor/lsp/popupStore.ts")).closePopup();
    } catch {}
    const old = run.runningSessions();
    if (old.length) {
      const ids = old.map((session) => session.id);
      await Promise.all(ids.map((id) => run.stopSession(id)));
      await run.waitForExit(ids, 15000).catch(() => {});
    }
    (await import("/src/features/debugger/state.ts")).resetSessions();
    const tauri = await import("/node_modules/@tauri-apps/api/window.js");
    for (const window_ of await tauri.getAllWindows())
      if (window_.label.startsWith("settings-")) await window_.close().catch(() => {});

    const editor = (await import("/src/workbench/contributions.ts")).maybeEditorService();
    const dirty = [...(editor?.dirtyDocumentIds?.() ?? []), ...(editor?.untitledDirtyDocumentIds?.() ?? [])];
    if (dirty.length) throw new Error(`refusing to launch with dirty buffers: ${JSON.stringify(dirty)}`);
    if (project.useProject.getState().project?.root !== ROOT) {
      if (project.useProject.getState().project && !(await actions.executeAction("file.closeProject")))
        throw new Error("could not close the open project");
      await waitFor(() => !project.useProject.getState().project, "project close");
      await project.openProject(ROOT);
    }
    await waitFor(() => project.useProject.getState().project?.root === ROOT, "project open");
    await actions.executeAction("editor.unsplitAll");
    await actions.executeAction("editor.closeAllTabs");
    for (const file of FILES) await open.openLocation(file, null, { preview: false, focus: false });
    await open.openLocation(BASE, { line: 60, col: 15 }, { preview: false, focus: true });
    await waitFor(() => ctrl.openFilePaths(ctrl.useTabs.getState()).length === 4, "four editor tabs");
    tw.showToolWindow("project", false);
    tw.showToolWindow("maven", false);

    tw.useToolWindowLayout.setState((state) => ({
      sizes: { ...state.sizes, left: 440, right: 222, bottom: 280 },
      visible: {
        ...state.visible,
        left: "project",
        "left-split": null,
        right: "maven",
        "right-split": null,
        bottom: "run",
        "bottom-split": null,
      },
      focused: null,
      lastActive: null,
      mounted: new Set([...state.mounted, "project", "maven", "run"]),
    }));
    pt.useProjectTree.setState({
      expanded: new Set([ROOT]),
      selected: new Set(),
      lead: null,
      revealRequest: null,
    });

    await run.loadConfigs();
    await waitFor(() => run.useRun.getState().loaded, "run configurations");
    const config = run.useRun.getState().configs.find((entry) => entry.name === "TgTenantApplication");
    if (!config) throw new Error("TgTenantApplication run configuration is not available");
    run.selectConfig(config.id);
    const session = await run.startRun(config);
    if (!session) throw new Error("TgTenantApplication did not start (before-launch build or launch failed)");
    tw.showToolWindow("run", true);
    await waitFor(
      () => {
        const state = run.useRun.getState();
        const current = state.sessions.find((entry) => entry.id === session.id);
        const text = document.querySelector("[data-toolwindow=run]")?.innerText ?? "";
        return !!current && text.includes("Parsed mapper file") && text.includes("TgTenantApplication");
      },
      "Spring/Dubbo startup log",
      180000,
    );
    const current = run.useRun.getState().sessions.find((entry) => entry.id === session.id);
    if (!current || !run.isLive(current))
      throw new Error(
        `TgTenantApplication exited (exit ${current?.exitCode ?? "unknown"}) before the running-state capture; the local Nacos/Dubbo/database services are required`,
      );

    const viewModule = await import("/node_modules/@codemirror/view/dist/index.js");
    const slot = [...ctrl.editorController().slots.values()].find((entry) => entry.model?.path === BASE);
    if (slot?.view) {
      const line = slot.view.state.doc.line(55);
      slot.view.dispatch({ effects: viewModule.EditorView.scrollIntoView(line.from, { y: "start" }) });
    }
    await sleep(400);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok", session: session.id, live: true };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
