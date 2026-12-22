// Writes `debug/`, the wrappers of the debug build: the same files as the
// package root, loading `pkg-debug/`, the wasm built with `formula-docs`
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const debug = new URL("debug/", root);

mkdirSync(debug, { recursive: true });

for (const file of readdirSync(root)) {
    if (!file.endsWith(".js") && !file.endsWith(".d.ts")) continue;

    const text = readFileSync(new URL(file, root), "utf8")
        .replaceAll('"./pkg/', '"../pkg-debug/')
        .replaceAll('"#init"', '"#init-debug"')
        .replaceAll("//debug: ", "");

    writeFileSync(new URL(file, debug), `// Written by scripts/debug.js from ../${file}\n${text}`);
}
