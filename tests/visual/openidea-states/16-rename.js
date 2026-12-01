// 16-rename: the real Rename dialog for RoleDirController.treeRoleDirSearch, without confirming it.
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
    await waitFor(() => !document.querySelector('[role="dialog"]'), "old dialog close", 10000);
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
    for (const file of FILES) await open.openLocation(file, null, { preview: false, focus: false });
    await open.openLocation(BASE, { line: 65, col: 70 }, { preview: false, focus: true });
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
    const methodLine = slot.view.state.doc.line(66);
    const method = methodLine.text.indexOf("treeRoleDirSearch");
    if (method < 0) throw new Error("line 66 no longer declares treeRoleDirSearch");
    const at = methodLine.from + method + 4;
    slot.view.dispatch({ selection: { anchor: at, head: at } });
    slot.view.focus();
    await actions.executeAction("refactor.rename");
    await waitFor(
      () =>
        !!document.querySelector(".cm-lsp-inplace") ||
        !!document.querySelector('[role="dialog"], [aria-label="Rename \'treeRoleDirSearch\'"]'),
      "rename in place",
      120000,
    );
    if (document.querySelector(".cm-lsp-inplace")) {
      const inplaceRename = await import("/src/editor/lsp/inplaceRename.ts");
      const session = inplaceRename.inplaceSession(slot.view.state);
      if (!session) throw new Error("in-place rename session disappeared");
      session.dialog(session.oldName);
    }
    await waitFor(
      () => {
        const body = document.body.innerText ?? "";
        return body.includes("Rename 'treeRoleDirSearch'") && body.includes("New name") && body.includes("Rename") && body.includes("Cancel");
      },
      "Rename dialog",
      30000,
    );
    await waitFor(
      () => !!document.querySelector('[role="dialog"] input[type="text"]'),
      "Rename dialog field",
      30000,
    );
    const dialog = document.querySelector('[role="dialog"]');
    const nameField = dialog?.querySelector('input[type="text"]');
    if (!(nameField instanceof HTMLInputElement)) throw new Error("Rename dialog New name field is missing");
    if (nameField.value !== "treeRoleDirSearch")
      throw new Error(`New name starts as ${JSON.stringify(nameField.value)}, expected treeRoleDirSearch`);
    if (nameField.selectionStart !== 0 || nameField.selectionEnd !== nameField.value.length) {
      nameField.focus();
      nameField.select();
    }
    if (nameField.selectionStart !== 0 || nameField.selectionEnd !== nameField.value.length)
      throw new Error("Rename dialog New name text is not selected");
    if (editor?.dirtyDocumentIds?.().length || editor?.untitledDirtyDocumentIds?.().length)
      throw new Error("Rename dialog left a dirty editor buffer");
    await sleep(500);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok" };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
