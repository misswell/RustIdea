#!/usr/bin/env node
// Drive the pinned OpenIDEA dev window through its WKWebView MCP bridge.
//
// This exists for visual-regression evidence and state preparation while the
// macOS display is locked: WKWebView's takeSnapshot renders the real window
// content without asking the window server for a stale login-screen frame.
// It is not a replacement for a live RustIdea Metal window capture.
import fs from "node:fs";
import process from "node:process";

const port = Number(process.env.OPENIDEA_MCP_PORT || 9223);
const [command, ...rest] = process.argv.slice(2);

function option(name, fallback = null) {
  const index = rest.indexOf(`--${name}`);
  return index >= 0 && rest[index + 1] ? rest[index + 1] : fallback;
}

function request(payload, timeout = 20000) {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(`ws://127.0.0.1:${port}`);
    const timer = setTimeout(() => {
      socket.close();
      reject(new Error(`OpenIDEA MCP timed out after ${timeout}ms`));
    }, timeout);
    socket.addEventListener("open", () => socket.send(JSON.stringify(payload)));
    socket.addEventListener("error", () => {
      clearTimeout(timer);
      reject(new Error(`cannot connect to OpenIDEA MCP on 127.0.0.1:${port}`));
    });
    socket.addEventListener("message", (event) => {
      const response = JSON.parse(String(event.data));
      if (response.id !== payload.id) return;
      clearTimeout(timer);
      socket.close();
      if (!response.success) reject(new Error(response.error || "OpenIDEA MCP failed"));
      else resolve(response.data);
    });
  });
}

async function main() {
  if (command === "windows") {
    console.log(JSON.stringify(await request({ id: "windows", command: "list_windows" }), null, 2));
    return;
  }
  if (command === "resize") {
    const width = Number(option("width"));
    const height = Number(option("height"));
    if (!width || !height) throw new Error("resize needs --width and --height");
    console.log(
      JSON.stringify(
        await request({
          id: "resize",
          command: "resize_window",
          args: {
            width,
            height,
            logical: true,
            windowLabel: option("window", "main"),
          },
        }),
        null,
        2,
      ),
    );
    return;
  }
  if (command === "shot") {
    const output = option("out");
    if (!output) throw new Error("shot needs --out <png>");
    const captured = await request({
      id: "shot",
      command: "capture_native_screenshot",
      args: {
        format: "png",
        windowLabel: option("window", "main"),
        maxWidth: option("max-width") ? Number(option("max-width")) : undefined,
      },
    });
    const prefix = "data:image/png;base64,";
    if (!captured.dataUrl?.startsWith(prefix)) throw new Error("bridge did not return PNG data");
    fs.writeFileSync(output, Buffer.from(captured.dataUrl.slice(prefix.length), "base64"));
    console.log(
      JSON.stringify(
        {
          output,
          imageWidth: captured.imageWidth,
          imageHeight: captured.imageHeight,
          cssWidth: captured.cssWidth,
          cssHeight: captured.cssHeight,
        },
        null,
        2,
      ),
    );
    return;
  }
  if (command === "eval") {
    const source = option("script") || (option("file") ? fs.readFileSync(option("file"), "utf8") : null);
    if (!source) throw new Error("eval needs --script <js> or --file <js>");
    const result = await request({
      id: "eval",
      command: "execute_js",
      args: { script: source, windowLabel: option("window", "main") },
    });
    console.log(JSON.stringify(result, null, 2));
    return;
  }
  throw new Error("usage: openidea-mcp.mjs windows|shot|eval|resize [options]");
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
