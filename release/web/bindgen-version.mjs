// Use the same wasm-bindgen CLI and library, without loading deployment code.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { root } from "../common/version.mjs";

export function wasmBindgenVersion(lockfileText) {
  const normalized = lockfileText.replace(/\r\n/g, "\n");
  for (const block of normalized.split("\n[[package]]\n")) {
    if (!/^name\s*=\s*"wasm-bindgen"$/m.test(block)) continue;
    const match = /^version\s*=\s*"([^"]+)"$/m.exec(block);
    if (match?.[1]) return match[1];
  }
  throw new Error('Could not find package "wasm-bindgen" version in Cargo.lock');
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  console.log(wasmBindgenVersion(readFileSync(join(root, "Cargo.lock"), "utf8")));
}
