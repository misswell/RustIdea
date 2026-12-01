// 09-debug: a real TgTenantApplication debug session, breakpoint on treeRoleDirSearch,
// Debug tool window with Threads & Variables / Console / Memory and "Session finished".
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
    const waitFor = async (fn, label, timeout = 90000) => {
      const end = performance.now() + timeout;
      while (performance.now() < end) {
        if (await fn()) return;
        await sleep(250);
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
    const debug = await import("/src/features/debugger/state.ts");
    const breakpoints = await import("/src/features/debugger/breakpoints/store.ts");

    try {
      (await import("/src/features/search/everywhere/store.ts")).hideSearchEverywhere();
      (await import("/src/editor/lsp/popupStore.ts")).closePopup();
    } catch {}
    if (run.runningSessions().length) {
      const ids = run.runningSessions().map((session) => session.id);
      await Promise.all(ids.map((id) => run.stopSession(id)));
      await run.waitForExit(ids, 15000).catch(() => {});
    }
    debug.resetSessions();
    const tauri = await import("/node_modules/@tauri-apps/api/window.js");
    for (const window_ of await tauri.getAllWindows())
      if (window_.label.startsWith("settings-")) await window_.close().catch(() => {});

    const editor = (await import("/src/workbench/contributions.ts")).maybeEditorService();
    const dirty = [...(editor?.dirtyDocumentIds?.() ?? []), ...(editor?.untitledDirtyDocumentIds?.() ?? [])];
    if (dirty.length) throw new Error(`refusing to debug with dirty buffers: ${JSON.stringify(dirty)}`);
    if (project.useProject.getState().project && project.useProject.getState().project.root !== ROOT) {
      if (!(await actions.executeAction("file.closeProject"))) throw new Error("could not close the open project");
      await waitFor(() => !project.useProject.getState().project, "project close");
    }
    if (!project.useProject.getState().project) await project.openProject(ROOT);
    await waitFor(() => project.useProject.getState().project?.root === ROOT, "project open");
    await actions.executeAction("editor.unsplitAll");
    await actions.executeAction("editor.closeAllTabs");

    for (const file of FILES) await open.openLocation(file, null, { preview: false, focus: false });
    await open.openLocation(BASE, { line: 65, col: 31 }, { preview: false, focus: true });
    await waitFor(() => ctrl.openFilePaths(ctrl.useTabs.getState()).length === 4, "four editor tabs");
    tw.showToolWindow("project", false);
    tw.showToolWindow("maven", false);
    tw.showToolWindow("debug", false);

    tw.useToolWindowLayout.setState((state) => ({
      sizes: { ...state.sizes, left: 440, right: 222, bottom: 280 },
      visible: {
        ...state.visible,
        left: "project",
        "left-split": null,
        right: "maven",
        "right-split": null,
        bottom: "debug",
        "bottom-split": null,
      },
      focused: null,
      lastActive: null,
      mounted: new Set([...state.mounted, "project", "maven", "debug"]),
    }));
    pt.revealPath(BASE, false);
    await waitFor(() => !!document.querySelector(`[data-project-path="${CSS.escape(BASE)}"]`), "tree row");
    pt.setSelection(new Set(), null);
    await sleep(200);
    const span = document.querySelector(`[data-project-path="${CSS.escape(BASE)}"]`);
    const row = span?.closest('[role="treeitem"]');
    const tree = document.querySelector('[data-project-view] [role="tree"]');
    if (row && tree) {
      const top = row.getBoundingClientRect().top - tree.getBoundingClientRect().top + tree.scrollTop;
      tree.scrollTop = Math.max(0, top - 250);
    }

    const build = await import("/src/features/build-tools/store.ts");
    await build.loadModel();
    await waitFor(() => !!build.useBuild.getState().model?.maven, "Maven model");
    build.setExpanded("maven", new Set(["mvn:pom.xml", "mvn:pom.xml:deps"]));

    for (const breakpoint of breakpoints.breakpointsOf(BASE))
      breakpoints.removeBreakpoint(BASE, breakpoint.id);
    breakpoints.addBreakpoint(BASE, 65);

    await run.loadConfigs();
    await waitFor(() => run.useRun.getState().loaded, "run configurations");
    const config = run.useRun.getState().configs.find((entry) => entry.name === "TgTenantApplication");
    if (!config) throw new Error("TgTenantApplication run configuration not found");
    await actions.executeAction("debug.startConfig", config);
    await waitFor(
      () => Object.values(debug.useDebug.getState().sessions).some((session) => session.name.includes("TgTenantApplication")),
      "debug session",
      90000,
    );
    tw.showToolWindow("debug", true);
    const sessionId = Object.values(debug.useDebug.getState().sessions).find((session) =>
      session.name.includes("TgTenantApplication"),
    )?.id;
    if (sessionId == null) throw new Error("debug session disappeared");
    await waitFor(() => (debug.useDebug.getState().console[sessionId] ?? []).length > 0, "debug console", 30000).catch(
      () => {},
    );
    await sleep(4000);
    const live = debug.useDebug.getState().sessions[sessionId];
    if (live && debug.isLive(live)) await debug.stopSession(sessionId);
    await waitFor(() => debug.useDebug.getState().sessions[sessionId]?.status === "terminated", "session finished", 30000);
    await waitFor(
      () => {
        const text = document.querySelector("[data-toolwindow=debug]")?.innerText ?? "";
        return text.includes("Session finished") && text.includes("Threads & Variables") && text.includes("Memory");
      },
      "Debug tool window",
      30000,
    );

    const viewModule = await import("/node_modules/@codemirror/view/dist/index.js");
    const slot = [...ctrl.editorController().slots.values()].find((entry) => entry.model?.path === BASE);
    if (slot?.view) {
      const line = slot.view.state.doc.line(Math.min(48, slot.view.state.doc.lines));
      slot.view.dispatch({ effects: viewModule.EditorView.scrollIntoView(line.from, { y: "start" }) });
    }
    await sleep(400);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok", session: sessionId };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
