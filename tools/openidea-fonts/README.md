# OpenIDEA font sources

`import.py` generates the static faces that GPUI registers from OpenIDEA's
pinned Fontsource packages:

- `@fontsource-variable/inter@5.3.0` — Inter Variable, Latin subset, weights 400/500/600.
- `@fontsource-variable/jetbrains-mono@5.3.0` — JetBrains Mono Variable, Latin subset, regular/bold/italic.

Both packages use the SIL Open Font License 1.1. The license texts are copied
next to the generated faces. The conversion only instantiates the variable
weight axis and normalizes family/style metadata; it does not alter outlines.

Regenerate from the pinned OpenIDEA checkout:

```sh
python3 tools/openidea-fonts/import.py
```
