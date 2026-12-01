// 14-completion: the real Java LSP completion popup at "roleDirService." in RoleDirController.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    document.getElementById("splash")?.remove();
    const ROOT = "/Users/guofeng/Code/cscec3b/tg-tenant-fork";
    const BASE = `${ROOT}/tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirController.java`;
    const CONFIG = `${ROOT}/tg-tenant-server/src/main/resources/bootstrap.yml`;
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const waitFor = async (fn, label, timeout = 60000) => {
      const end = performance.now() + timeout;
      while (performance.now() < end) {
        if (await fn()) return;
        await sleep(120);
      }
      throw new Error(`${label} timed out`);
    };
    const project = await import("/src/platform/project.ts");
    const actions = await import("/src/platform/actions.ts");
    const open = await import("/src/features/search/common/open.ts");
    const tw = await import("/src/workbench/toolwindows/store.ts");
    const pt = await import("/src/features/project-tree/store.ts");
    const ctrl = await import("/src/editor/core/controller.ts");
    const popupStore = await import("/src/editor/lsp/popupStore.ts");

    popupStore.closePopup();
    try {
      (await import("/src/features/search/everywhere/store.ts")).hideSearchEverywhere();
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

    const TEST = `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirControllerTest.java`;
    await open.openLocation(TEST, null, { preview: false, focus: false });
    await open.openLocation(CONFIG, null, { preview: false, focus: false });
    const vcs = await import("/src/features/vcs/store.ts");
    const diffInput = await import("/src/features/vcs/diffInput.ts");
    await vcs.refreshNow();
    await waitFor(() => vcs.useVcs.getState().available && vcs.useVcs.getState().root === ROOT, "VCS", 30000);
    const config = vcs.useVcs.getState().status.find((file) => file.path === CONFIG);
    await diffInput.openDiff(
      { ...diffInput.workingDiffData(CONFIG, undefined, null, config), mode: "split" },
      { preview: false, focus: false },
    );
    await open.openLocation(BASE, { line: 68, col: 55 }, { preview: false, focus: true });
    await waitFor(() => {
      const state = ctrl.useTabs.getState();
      const count = Object.values(state.panes).reduce((total, pane) => total + pane.tabs.length, 0);
      return ctrl.openFilePaths(state).length === 3 && count === 4;
    }, "four editor tabs incl. diff");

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
    pt.revealPath(BASE, false);
    await waitFor(() => !!document.querySelector(`[data-project-path="${CSS.escape(BASE)}"]`), "tree row");
    pt.setSelection(new Set([BASE]), BASE);
    await sleep(250);
    const span = document.querySelector(`[data-project-path="${CSS.escape(BASE)}"]`);
    const row = span?.closest('[role="treeitem"]');
    const tree = document.querySelector('[data-project-view] [role="tree"]');
    if (row && tree) {
      const top = row.getBoundingClientRect().top - tree.getBoundingClientRect().top + tree.scrollTop;
      tree.scrollTop = Math.max(0, top - 287);
    }

    const viewModule = await import("/node_modules/@codemirror/view/dist/index.js");
    const slot = [...ctrl.editorController().slots.values()].find((entry) => entry.model?.path === BASE);
    if (!slot?.view) throw new Error("RoleDirController editor is not mounted");
    const line55 = slot.view.state.doc.line(55);
    slot.view.dispatch({ effects: viewModule.EditorView.scrollIntoView(line55.from, { y: "start" }) });
    const callLine = slot.view.state.doc.line(69);
    const dot = callLine.text.indexOf("roleDirService.");
    if (dot < 0) throw new Error("line 69 no longer contains roleDirService.");
    const at = callLine.from + dot + "roleDirService.".length;
    slot.view.dispatch({ selection: { anchor: at, head: at } });
    slot.view.focus();

    let popup = null;
    const deadline = performance.now() + 120000;
    while (performance.now() < deadline) {
      await actions.executeAction("code.completion");
      for (let i = 0; i < 20; i++) {
        await sleep(250);
        popup = document.querySelector(".cm-lsp-completion");
        if (popup && popup.querySelectorAll("ul li").length > 0) break;
        if (!popup && i > 4) break;
      }
      if (popup && popup.querySelectorAll("ul li").length > 0) break;
      await sleep(1000);
    }
    if (!popup || popup.querySelectorAll("ul li").length === 0)
      throw new Error("real Java completion did not open; the project LSP/JDK is unavailable");
    await waitFor(
      () => {
        const p = document.querySelector(".cm-lsp-completion");
        return !!p && (p.innerText.includes("treeRoleDirSearch") || p.innerText.includes("commonAdminDeleteRoleDir"));
      },
      "RoleDirService members",
      30000,
    );
    await waitFor(
      () => (document.querySelector(".cm-lsp-completion")?.innerText ?? "").includes("to insert"),
      "completion footer",
      5000,
    ).catch(() => {});
    if (editor?.dirtyDocumentIds?.().length || editor?.untitledDirtyDocumentIds?.().length)
      throw new Error("completion dirtied an editor buffer");
    await sleep(500);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok" };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
