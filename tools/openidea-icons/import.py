#!/usr/bin/env python3
"""Import the OpenIDEA tool-window icons used by the native workbench.

Reads the icon name -> path map from `src/ui/icons.tsx` at the pinned commit,
picks the 20x20 variant when it exists, and writes the SVGs plus a Rust lookup
table. Usage:

    tools/openidea-icons/import.py \
        --source /Users/guofeng/Code/solo/openidea \
        --commit cc5d9d95e4f97a033c97b4a4753047db3b3d1a73
"""

import argparse
import pathlib
import re
import subprocess

ICONS = {
    "project": "toolwindow-project",
    "search": "toolwindow-find",
    "maven": "toolwindow-maven",
    "maven_profiles": "maven-profiles",
    "maven_project": "maven-project",
    "maven_module": "maven-module",
    "terminal": "toolwindow-terminal",
    "run": "toolwindow-run",
    "debug": "toolwindow-debug",
    "build": "toolwindow-build",
    "commit": "toolwindow-commit",
    "notifications": "toolwindow-notifications",
    "bell": "bell",
    "more": "more",
    "more_horizontal": "more-horizontal",
    "chevron_down": "chevron-down",
    "chevron_right": "chevron-right",
    "close": "close",
    "plus": "plus",
    "refresh": "refresh",
    "run_anything": "run-anything",
    "branch": "branch",
    "vcs_incoming": "vcs-incoming",
    "vcs_outgoing": "vcs-outgoing",
    "todo": "toolwindow-todo",
    "dependencies": "module",
    "coverage": "toolwindow-coverage",
    "bookmarks": "toolwindow-bookmarks",
    "git": "toolwindow-git",
    "gitlog": "history",
    "services": "toolwindow-services",
    "github": "github",
    "heap": "heap-snapshot",
    "profiler": "toolwindow-profiler",
    "logcat": "toolwindow-logcat",
    "scratch": "scratches",
    "recent": "history",
    "analysis": "toolwindow-inspection",
    "duplicates": "toolwindow-duplicates",
    "outline": "toolwindow-structure",
    "structure": "toolwindow-structure",
    "hierarchy": "toolwindow-hierarchy",
    "pull_requests": "toolwindow-pull-requests",
    "problems": "toolwindow-problems",
    "toolwindow_usages": "toolwindow-usages",
    "toolwindow_graphql": "toolwindow-graphql",
    "database": "toolwindow-database",
    "http": "file-http",
    "remote": "remote",
    "notebook": "file-jupyter",
    "mcp": "plugin",
    "agents": "toolwindow-agents",
    "plugins": "plugin",
    "tools": "sliders",
    "settings": "settings",
    "library": "library",
    "image": "image",
    "package": "package",
    "web": "web",
    "folder": "folder",
    "folder_excluded": "folder-excluded",
    "file_java": "file-java",
    "file_xml": "file-xml",
    "file_json": "file-json",
    "file_yaml": "file-yaml",
    "file_text": "file-text",
    "file_md": "file-md",
    "file_git": "file-git",
    "file_archive": "file-archive",
    "file_properties": "file-properties",
    "file_docker": "file-docker",
    "file_js": "file-js",
    "file_ts": "file-ts",
    "file_html": "file-html",
    "run_spring": "spring-boot",
    "class": "class",
    "interface": "interface",
    "enum": "enum",
    "method": "method",
    "function": "function",
    "field": "field",
    "variable": "variable",
    "text_match": "text-match",
    "check": "check",
    "jvm_test": "jvm-test",
    "split": "split",
    "folder_library": "folder-library",
    "lock": "lock",
    "unlock": "unlock",
}

COLOR_RE = re.compile(r"#[0-9a-f]{3,8}\b", re.IGNORECASE)
MONO_LIGHT = "#6c707e"


def show(source: str, commit: str, path: str) -> bytes:
    return subprocess.check_output(["git", "-C", source, "show", f"{commit}:{path}"])


def exists(source: str, commit: str, path: str) -> bool:
    return (
        subprocess.run(
            ["git", "-C", source, "cat-file", "-e", f"{commit}:{path}"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode
        == 0
    )


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--out", default="experiments/zed-poc/crates/workbench")
    args = parser.parse_args()

    icons_tsx = show(args.source, args.commit, "src/ui/icons.tsx").decode()
    block = icons_tsx.split("const ICONS = {", 1)[1].split("\n};", 1)[0]
    mapping = {}
    for quoted, bare, path in re.findall(
        r'\n  (?:"([^"]+)"|([A-Za-z0-9_-]+)):\s*"([^"]+)"', block
    ):
        mapping[quoted or bare] = path

    required = set(ICONS)
    for icon in mapping:
        if icon.startswith("file-") or icon.startswith("folder-"):
            ICONS.setdefault(icon.replace("-", "_"), icon)

    root = pathlib.Path(args.out)
    assets = root / "assets" / "openidea"
    assets.mkdir(parents=True, exist_ok=True)

    entries = []
    coloured = []
    for name, icon in ICONS.items():
        resolved = mapping.get(icon)
        if resolved is None:
            raise SystemExit(f"icon {icon!r} is not in icons.tsx")
        candidates = [
            f"src/ui/expui/{resolved}@20x20.svg",
            f"src/ui/expui/{resolved}@12x12.svg",
            f"src/ui/expui/{resolved}.svg",
            f"src/ui/{resolved}@20x20.svg",
            f"src/ui/{resolved}@12x12.svg",
            f"src/ui/{resolved}.svg",
        ]
        source_path = next(
            (path for path in candidates if exists(args.source, args.commit, path)),
            None,
        )
        if source_path is None:
            if name in required:
                raise SystemExit(f"no SVG for {icon!r} ({resolved})")
            continue
        svg = show(args.source, args.commit, source_path)
        # OpenIDEA's Icon component turns an all-#6C707E glyph into currentColor,
        # so active/hover states can tint it. GPUI's SVG painter does the same
        # for currentColor; preserve every multi-colour file and brand glyph.
        colours = {match.lower() for match in COLOR_RE.findall(svg.decode())}
        mono = colours == {MONO_LIGHT} or not colours
        if mono:
            svg = COLOR_RE.sub("currentColor", svg.decode()).encode()
        svg_path = assets / f"{name}.svg"
        svg_path.write_bytes(svg)
        entries.append((name, f"../assets/openidea/{name}.svg"))
        if not mono:
            png_path = assets / f"{name}.png"
            subprocess.run(
                [
                    "resvg",
                    "--shape-rendering",
                    "geometricPrecision",
                    "-w",
                    "32",
                    "-h",
                    "32",
                    str(svg_path),
                    str(png_path),
                ],
                check=True,
            )
            coloured.append((name, f"../assets/openidea/{name}.png"))

    # Code Vision's author hint uses an inline 16px glyph in
    # src/editor/core/cm/codeLens.ts (ICONS.user), not an expui asset.
    inline_icons = {
        "author": (
            '<svg width="16" height="16" viewBox="0 0 16 16" '
            'xmlns="http://www.w3.org/2000/svg"><path '
            'd="M8 2a3 3 0 110 6 3 3 0 010-6zM2.5 14c0-3 2.5-5 5.5-5s5.5 2 5.5 5z" '
            'fill="currentColor"/></svg>'
        ),
    }
    for name, svg in inline_icons.items():
        (assets / f"{name}.svg").write_text(svg)
        entries.append((name, f"../assets/openidea/{name}.svg"))

    generated = [
        "// Generated by tools/openidea-icons/import.py. Do not edit.",
        f"// OpenIDEA {args.commit}",
        "",
        "#[rustfmt::skip]",
        "pub const ICONS: &[(&str, &[u8])] = &[",
    ]
    for name, path in entries:
        generated.append(f'    ("{name}", include_bytes!("{path}")),')
    generated.append("];")
    generated.append("")
    generated.append("#[rustfmt::skip]")
    generated.append("pub fn load(name: &str) -> Option<&'static [u8]> {")
    generated.append("    ICONS.iter().find(|(key, _)| *key == name).map(|(_, bytes)| *bytes)")
    generated.append("}")
    generated.append("")
    generated.append("#[rustfmt::skip]")
    generated.append("pub const COLORED_ICONS: &[(&str, &[u8])] = &[")
    for name, path in coloured:
        generated.append(f'    ("{name}", include_bytes!("{path}")),')
    generated.append("];")
    generated.append("")
    generated.append("#[rustfmt::skip]")
    generated.append("pub fn is_colored(name: &str) -> bool {")
    generated.append("    COLORED_ICONS.iter().any(|(key, _)| *key == name)")
    generated.append("}")
    generated.append("")
    generated.append("#[rustfmt::skip]")
    generated.append("pub fn load_colored(name: &str) -> Option<&'static [u8]> {")
    generated.append("    COLORED_ICONS.iter().find(|(key, _)| *key == name).map(|(_, bytes)| *bytes)")
    generated.append("}")
    (root / "src" / "icons_generated.rs").write_text("\n".join(generated) + "\n")
    print(f"imported {len(entries)} icons into {assets}")


if __name__ == "__main__":
    main()
