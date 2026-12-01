// 12-git-diff: real HEAD-vs-working-copy diff of bootstrap.yml, beside the real Commit window.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    document.getElementById("splash")?.remove();
    const ROOT = "/Users/guofeng/Code/cscec3b/tg-tenant-fork";
    const BASE = `${ROOT}/tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirController.java`;
    const CONFIG = `${ROOT}/tg-tenant-server/src/main/resources/bootstrap.yml`;
    const FILES = [
      `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirControllerTest.java`,
      `${ROOT}/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/cmp/controller/CmpQuotaLevelControllerTest.java`,
      CONFIG,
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
    const project = await import("/src/platform/project.ts");
    const actions = await import("/src/platform/actions.ts");
    const open = await import("/src/features/search/common/open.ts");
    const tw = await import("/src/workbench/toolwindows/store.ts");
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

    const vcs = await import("/src/features/vcs/store.ts");
    const commitStore = await import("/src/features/vcs/commitStore.ts");
    const commitUi = await import("/src/features/vcs/commitUi.ts");
    const diffInput = await import("/src/features/vcs/diffInput.ts");
    await vcs.refreshNow();
    await waitFor(() => vcs.useVcs.getState().available && vcs.useVcs.getState().root === ROOT, "VCS", 30000);
    const changes = vcs.useVcs.getState().status.filter(vcs.existsOnDisk);
    if (changes.length !== 1 || changes[0].path !== CONFIG)
      throw new Error(`expected exactly ${CONFIG} as the local change; got ${JSON.stringify(changes.map((c) => c.path))}`);
    commitStore.useCommit.setState({
      tab: "changes",
      message: "",
      amend: false,
      amendPreview: null,
      amendTarget: null,
      checks: new Map(),
      selection: [],
      selectionKeys: [],
      diffPreview: false,
      commitDiffPreview: false,
      groupByDir: false,
      groupByRepo: false,
      groupByStaging: false,
      groupByModule: false,
      showUnversionedSeparately: false,
    });
    commitUi.showLocalChanges("changes", false);
    tw.showToolWindow("maven", false);
    tw.showToolWindow("terminal", false);
    tw.showToolWindow("commit", false);
    tw.useToolWindowLayout.setState((state) => ({
      sizes: { ...state.sizes, left: 440, right: 222, bottom: 280 },
      visible: {
        ...state.visible,
        left: "commit",
        "left-split": null,
        right: "maven",
        "right-split": null,
        bottom: "terminal",
        "bottom-split": null,
      },
      focused: null,
      lastActive: null,
      mounted: new Set([...state.mounted, "commit", "maven", "terminal"]),
    }));

    const data = diffInput.workingDiffData(CONFIG, undefined, null, changes[0]);
    await diffInput.openDiff({ ...data, mode: "split" }, { preview: false, focus: true });
    await waitFor(
      () => {
        const state = ctrl.useTabs.getState();
        const pane = state.panes[state.activePane];
        const tab = pane?.tabs.find((entry) => entry.id === pane.active);
        return tab?.input.kind === "diff";
      },
      "active diff tab",
      30000,
    );
    await waitFor(
      () => (document.body.innerText ?? "").includes("differences"),
      "diff chunk summary",
      30000,
    );
    const diffText = document.body.innerText;
    if (!diffText.includes("10 differences"))
      throw new Error("expected the reference's exactly 10 differences; the comparison project's working copy differs");

    const viewModule = await import("/node_modules/@codemirror/view/dist/index.js");
    const slot = [...ctrl.editorController().slots.values()].find((entry) => entry.model?.path === BASE);
    if (slot?.view) {
      const line = slot.view.state.doc.line(Math.min(1, slot.view.state.doc.lines));
      slot.view.dispatch({ effects: viewModule.EditorView.scrollIntoView(line.from, { y: "start" }) });
    }
    await sleep(400);

    if (innerWidth !== 1600 || innerHeight !== 900)
      throw new Error(`window is ${innerWidth}x${innerHeight}; expected 1600x900`);
    window.__rustideaState = { status: "ok" };
  } catch (error) {
    window.__rustideaState = { status: "error", message: String(error), stack: error?.stack };
  }
})();
"started";
