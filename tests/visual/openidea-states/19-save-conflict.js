// 19-save-conflict: blocked. A real on-disk save conflict cannot be produced without
// mutating the comparison project's worktree, which the task explicitly forbids.
window.__rustideaState = { status: "running" };
(async () => {
  const ROOT = "/Users/guofeng/Code/cscec3b/tg-tenant-fork";
  const CONFIG = `${ROOT}/tg-tenant-server/src/main/resources/bootstrap.yml`;
  try {
    const project = await import("/src/platform/project.ts");
    const current = project.useProject.getState().project?.root ?? null;
    window.__rustideaState = {
      status: "error",
      code: "UNSAFE_DISK_MUTATION_REQUIRED",
      blocker:
        "A genuine 'changed on disk' conflict needs a second writer to rewrite an open project file after the editor becomes dirty. The only real conflict candidate is bootstrap.yml, which already contains the comparison project's pre-existing modification; changing it would alter the user's worktree and git state.",
      projectRoot: ROOT,
      currentProjectRoot: current,
      fileThatWouldNeedMutation: CONFIG,
      requiredSafetyConstraints: [
        "do not change files in /Users/guofeng/Code/cscec3b/tg-tenant-fork",
        "do not change its git branch or index",
        "do not save user files",
        "no mocks or static state",
      ],
    };
  } catch (error) {
    window.__rustideaState = { status: "error", code: "SAVE_CONFLICT_BLOCKED", message: String(error), stack: error?.stack };
  }
})();
"started";
