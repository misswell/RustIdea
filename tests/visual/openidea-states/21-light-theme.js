// 21-light-theme: Islands Light (OpenIDEA's default) over the same real split-editor layout as 20.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    document.getElementById("splash")?.remove();
    const ROOT = "/Users/guofeng/Code/cscec3b/tg-tenant-fork";
    const BASE = `${ROOT}/tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirController.java`;
    const ROLE = `${ROOT}/tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleController.java`;
    const FILES = [
      `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirControllerTest.java`,
      `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/cmp/controller/CmpQuotaLevelControllerTest.java`,
      `${ROOT}/tg-tenant-server/src/main/resources/bootstrap.yml`,
    ];
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const waitFor = async (fn, label, timeout = 60000) => {
      const end = performance.now() + timeout;
      while (performance.now() < end) {
        if (await fn()) return;
        await sleep(100);
      }
      throw new Error(`${label} timed out`);
    };
    const theme = await import("/src/workbench/theme.ts");
    await theme.setTheme("light");
    await waitFor(() => document.documentElement.dataset.theme === "light", "light theme");
    const project = await import("/src/platform/project.ts");
    const actions = await import("/src/platform/actions.ts");
    const open = await import("/src/features/search/common/open.ts");
    const tw = await import("/src/workbench/toolwindows/store.ts");
    const pt = await import("/src/features/project-tree/store.ts");
    const operations = await import("/src/features/project-tree/operations.ts");
    const ctrl = await import("/src/editor/core/controller.ts");

    try {
      (await import("/src/features/search/everywhere/store.ts")).hideSearchEverywhere();
      (await import("/src/editor/lsp/popupStore.ts")).closePopup();
    } catch {}
    const run = await import("/src/features/run/store.ts");
    if (run.runningSessions().length) {
      const ids = run.runningSessions().map((session) => session.id);
      await Promise.all(ids.map((id) => run.stopSession(id)));
      await run.waitForExit(ids, 10000).catch(() => {});
    }
    (await import("/src/features/debugger/state.ts")).resetSessions();
    const tauri = await import("/node_modules/@tauri-apps/api/window.js");
    for (const window_ of await tauri.getAllWindows())
      if (window_.label.startsWith("settings-")) await window_.close().catch(() => {});

    const editor = (await import("/src/workbench/contributions.ts")).maybeEditorService();
    const dirty = [...(editor?.dirtyDocumentIds?.() ?? []), ...(editor?.untitledDirtyDocumentIds?.() ?? [])];
    if (dirty.length) throw new Error(`refusing to save/close dirty buffers: ${JSON.stringify(dirty)}`);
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
    tw.showToolWindow("terminal", false);
    tw.useToolWindowLayout.setState((state) => ({
      sizes: { ...state.sizes, left: 440, right: 222, bottom: 280 },
      visible: {
        ...state.visible,
        left: "project",
        "left-split": null,
        right: "maven",
        "right-split": null,
        bottom: "terminal",
        "bottom-split": null,
      },
      focused: null,
      lastActive: null,
      mounted: new Set([...state.mounted, "project", "maven", "terminal"]),
    }));
    pt.revealPath(ROLE, false);
    await waitFor(() => !!document.querySelector(`[data-project-path="${CSS.escape(ROLE)}"]`), "RoleController tree row");
    pt.setSelection(new Set([ROLE]), ROLE);
    await sleep(200);
    await operations.openSelectionInRightSplit();
    await waitFor(
      () =>
        ctrl.openFilePaths(ctrl.useTabs.getState()).includes(ROLE) &&
        Object.keys(ctrl.useTabs.getState().panes).length === 2,
      "right split",
      30000,
    );
    await waitFor(() => document.querySelectorAll(".cm-editor").length >= 2, "two editors");
    const span = document.querySelector(`[data-project-path="${CSS.escape(ROLE)}"]`);
    const row = span?.closest('[role="treeitem"]');
    const tree = document.querySelector('[data-project-view] [role="tree"]');
    if (row && tree) {
      const top = row.getBoundingClientRect().top - tree.getBoundingClientRect().top + tree.scrollTop;
      tree.scrollTop = Math.max(0, top - 260);
    }

    const viewModule = await import("/node_modules/@codemirror/view/dist/index.js");
    const slots = [...ctrl.editorController().slots.values()];
    const leftSlot = slots.find((entry) => entry.model?.path === BASE);
    const rightSlot = slots.find((entry) => entry.model?.path === ROLE);
    if (!leftSlot?.view || !rightSlot?.view) throw new Error("split editors are not both mounted");
    const line55 = leftSlot.view.state.doc.line(55);
    leftSlot.view.dispatch({ effects: viewModule.EditorView.scrollIntoView(line55.from, { y: "start" }) });
    const first = rightSlot.view.state.doc.line(1);
    rightSlot.view.dispatch({ effects: viewModule.EditorView.scrollIntoView(first.from, { y: "start" }) });
    rightSlot.view.focus();
    await waitFor(() => document.documentElement.dataset.theme === "light", "light theme after layout");
    await sleep(500);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok", theme: "light" };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
