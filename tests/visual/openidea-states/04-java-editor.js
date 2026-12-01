// Reproduce the pinned 04-java-editor reference state through OpenIDEA's
// product stores and real open action. The screenshot still comes from the real
// pinned window; this only performs deterministic setup, as a scripted user
// would.
window.__rustideaState = { status: "running" };
(async () => {
  try {
    const open = await import("/src/features/search/common/open.ts");
    const actions = await import("/src/platform/actions.ts");
    const project = await import("/src/platform/project.ts");
    const tw = await import("/src/workbench/toolwindows/store.ts");
    const pt = await import("/src/features/project-tree/store.ts");
    const root = "/Users/guofeng/Code/cscec3b/tg-tenant-fork";
    const files = [
      root + "/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirControllerTest.java",
      root + "/tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/cmp/controller/CmpQuotaLevelControllerTest.java",
      root + "/tg-tenant-server/src/main/resources/bootstrap.yml",
      root + "/tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirController.java",
    ];
    await project.openProject(root);
    await actions.executeAction("editor.closeAllTabs");
    for (const file of files.slice(0, 3)) {
      await open.openLocation(file, null, { preview: false, focus: false });
    }
    await open.openLocation(files[3], { line: 60, col: 15 }, { preview: false, focus: true });
    tw.showToolWindow("project", false);
    tw.showToolWindow("maven", false);
    tw.showToolWindow("terminal", false);
    tw.useToolWindowLayout.setState((state) => ({
      sizes: { ...state.sizes, left: 440, right: 222, bottom: 280 },
      visible: { ...state.visible, left: "project", right: "maven", bottom: "terminal" },
      stripeButtons: {
        commit: true,
        maven: true,
        project: true,
        run: true,
        terminal: true,
      },
      focused: null,
      lastActive: null,
      mounted: new Set(["project", "maven", "terminal"]),
    }));
    pt.useProjectTree.setState({
      expanded: new Set([root]),
      selected: new Set(),
      lead: null,
      revealRequest: null,
    });
    for (let index = 0; index < 6; index++) {
      await new Promise((resolve) => setTimeout(resolve, 200));
      document.querySelector(".cm-scroller")?.scrollTo?.(0, 0);
      document.querySelector('[data-project-view] [role="tree"]')?.scrollTo?.(0, 0);
    }
    document
      .querySelectorAll(
        '[data-notification] button[aria-label="Close"], [role="alert"] button[aria-label="Close"]',
      )
      .forEach((button) => button.click?.());
    window.__rustideaState = { status: "ok" };
  } catch (error) {
    window.__rustideaState = {
      status: "error",
      message: String(error),
      stack: error?.stack,
    };
  }
})();
"started";
