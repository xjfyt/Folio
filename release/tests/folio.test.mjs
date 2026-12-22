import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { collect, expectedPackages, verifyAssets } from "../folio/publish.mjs";

test("Folio requires every desktop architecture and the web library", t => {
  const tmp = mkdtempSync(join(tmpdir(), "folio-release-"));
  t.after(() => rmSync(tmp, { recursive: true, force: true }));
  const version = "1.2.3";
  const files = expectedPackages(version);
  assert.equal(files.size, 19);
  const hash = createHash("sha256").update("package").digest("hex");
  for (const [name, group] of files) {
    const dir = join(tmp, group);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, name), "package");
    if (group.includes("windows")) {
      writeFileSync(join(dir, "SHA256SUMS.txt"), hash + "  " + name + "\r\n", { flag: "a" });
    }
  }
  const dist = join(tmp, "dist");
  collect(version, tmp, dist);
  const sums = readFileSync(join(dist, "SHA256SUMS.txt"), "utf8").trim().split("\n");
  assert.equal(sums.length, 19);
  assert.ok(sums.includes(hash + "  Folio-1.2.3-windows-arm64-setup.exe"));
  assert.ok(sums.includes(hash + "  Folio-1.2.3-linux-x64.AppImage"));
  assert.ok(sums.includes(hash + "  Folio-1.2.3-macos-arm64.dmg"));
  const web = join(tmp, "Folio-web-wasm", "Folio-1.2.3-web-wasm.zip");
  writeFileSync(web, "");
  assert.throws(() => collect(version, tmp, join(tmp, "empty")), /Invalid package/);
  writeFileSync(join(tmp, "Folio-windows-x64", "SHA256SUMS.txt"), "wrong");
  assert.throws(() => collect(version, tmp, join(tmp, "bad")), /Checksum mismatch/);
  assert.throws(() => verifyAssets([], [...files.keys()]), /Missing/);
  assert.throws(() => verifyAssets([{ name: "extra" }], [...files.keys()]), /Unverified/);
});
