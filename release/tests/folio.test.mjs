import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { root } from "../common/version.mjs";
import { collect, expectedPackages, verifyAssets } from "../folio/publish.mjs";

test("Folio builds Windows packages and verifies publication against main", () => {
  const workflow = name => readFileSync(join(root, ".github/workflows", name + ".yml"), "utf8");
  assert.match(workflow("ci"), /push:\s+branches: \[main\]/);
  assert.match(workflow("windows-packages"), /push:\s+branches: \[main\]/);
  assert.match(workflow("folio-release"), /\[\[ "\$GITHUB_REF" == refs\/heads\/main \]\]/);
  const publisher = readFileSync(join(root, "release/folio/publish.mjs"), "utf8");
  assert.match(publisher, /api\("git\/ref\/heads\/main"\)\.object\.sha !== sha/);
});

test("Folio builds and validates its own WebAssembly bundle", () => {
  const workflow = readFileSync(join(root, ".github/workflows/folio-release.yml"), "utf8");
  assert.match(workflow, /FOLIO_WASM_OUT_NAME=folio_web bash release\/web\/build\.sh/);
  assert.match(workflow, /new WebAssembly\.Module\(.*readFileSync\("folio_web_bg\.wasm"\)/);
  assert.doesNotMatch(workflow, /plinth_web_bg\.wasm/);
});

test("Folio desktop builds use the renamed Cargo targets before packaging", () => {
  const command = /bash release\/build\.sh --target "\$(?:target|TARGET)" -p folio -p folio-pty\b/;
  for (const path of ["release/folio/macos.sh", "release/folio/linux.sh", ".github/workflows/windows-packages.yml"]) {
    assert.match(readFileSync(join(root, path), "utf8"), command, path);
  }
});

test("the browser builder uses folio_web and retains the upstream website entry point", {
  skip: process.platform === "win32",
}, t => {
  const cwd = mkdtempSync(join(tmpdir(), "folio-web-"));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  mkdirSync(join(cwd, "release/web"), { recursive: true });
  const builder = "release/web/build.sh";
  writeFileSync(join(cwd, builder), readFileSync(join(root, builder)));
  writeFileSync(join(cwd, "release/build.sh"), `set -eu
test "$*" = "-p folio-web --target wasm32-unknown-unknown"
mkdir -p target/wasm32-unknown-unknown/release
touch target/wasm32-unknown-unknown/release/folio_web.wasm
`);
  writeFileSync(join(cwd, "wasm-bindgen"), `#!/bin/bash
set -eu
test -f "$1"
test "$2" = --out-name
test "$6" = --out-dir
for ext in js d.ts; do
  echo "export class PlinthWasm {}" > "$7/$3.$ext"
done
touch "$7/$3"_bg.wasm "$7/$3"_bg.wasm.d.ts
`, { mode: 0o700 });
  // Keep the fixture independent of a system-wide Binaryen installation.
  writeFileSync(join(cwd, "wasm-opt"), '#!/bin/bash\ntest -f "${!#}"\n', { mode: 0o700 });
  const env = { PATH: cwd + ":/usr/bin:/bin" };
  execFileSync("/bin/bash", [builder, "dist"], { cwd, env });
  for (const ext of ["js", "d.ts"]) {
    assert.match(readFileSync(join(cwd, "dist/folio_web." + ext), "utf8"), /export { PlinthWasm as FolioWasm }/);
  }
  execFileSync("/bin/bash", [builder, "legacy"], { cwd, env: { ...env, FOLIO_WASM_OUT_NAME: "plinth_web" } });
  assert.match(readFileSync(join(cwd, "legacy/plinth_web.js"), "utf8"), /export class PlinthWasm/);
});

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

test("Folio workflows build independently of upstream signing, feeds and website deployment", () => {
  const workflows = join(root, ".github/workflows");
  const files = readdirSync(workflows).filter(name => /\.ya?ml$/.test(name));
  assert.ok(files.includes("folio-release.yml"));
  for (const name of files) {
    const source = readFileSync(join(workflows, name), "utf8");
    assert.doesNotMatch(source, /DEEIX-AI\/plinth|release\/common\/config\.mjs|release\/web\/sync\.mjs|secrets\.PLINTH_|update-channels/, name);
  }
  const workflow = readFileSync(join(workflows, "folio-release.yml"), "utf8");
  assert.match(workflow, /\n  verify:\n    needs: \[windows, desktop, browser\]/);
  assert.match(workflow, /\n  publish:\n    needs: verify\n    if: inputs\.publish .*github\.ref == 'refs\/heads\/main'/);
  assert.equal(workflow.match(/contents: write/g)?.length, 1);
  assert.match(workflow, /node release\/web\/bindgen-version\.mjs/);
  const version = execFileSync(process.execPath, [join(root, "release/web/bindgen-version.mjs")], { encoding: "utf8" });
  assert.match(version.trim(), /^\d+\.\d+\.\d+$/);
});

test("Windows installer metadata includes only the Folio release and MSI versions", t => {
  const dir = mkdtempSync(join(tmpdir(), "folio-metadata-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const output = join(dir, "build-config.json");
  const envFile = join(dir, "env");
  writeFileSync(envFile, "original\n");
  const result = execFileSync(process.execPath, [join(root, "release/common/check-release.mjs"), "--windows-config", output], {
    env: { ...process.env, GITHUB_ENV: envFile }, encoding: "utf8",
  });
  const config = JSON.parse(readFileSync(output, "utf8"));
  assert.deepEqual(Object.keys(config).sort(), ["msiVersion", "version"]);
  assert.equal(config.version, readFileSync(join(root, "VERSION"), "utf8").trim());
  assert.match(config.msiVersion, /^\d+\.\d+\.\d+(\.\d+)?$/);
  assert.doesNotMatch(result, /updateBase|DEEIX-AI|plinthwrite/);
  assert.equal(readFileSync(envFile, "utf8"), "original\n");
});

test("legacy publication commands reject a Folio checkout before accessing a remote", t => {
  const dir = mkdtempSync(join(tmpdir(), "folio-upstream-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const sha = "1".repeat(40);
  const env = { GITHUB_REPOSITORY: "xjfyt/Folio", GH_REPO: "DEEIX-AI/plinth", PATH: dir };
  const commands = [
    ["common/publish.mjs", "--tag", "v1.0.0", "--sha", sha, "--dir", "dist"],
    ["distribution/sync-r2.mjs", "--tag", "v1.0.0", "--dir", "dist"],
    ["distribution/verify-published.mjs", "--tag", "v1.0.0", "--repair", "beta"],
    ["distribution/verify-published.mjs", "--tag", "v1.0.0", "--repair", "r2"],
  ];
  if (process.platform !== "win32") commands.push(["common/main-release-tag.sh", "create", "v1.0.0", sha]);
  for (const [file, ...args] of commands) {
    const executable = file.endsWith(".sh") ? "/bin/bash" : process.execPath;
    const result = spawnSync(executable, [join(root, "release", file), ...args], { cwd: dir, env, encoding: "utf8" });
    assert.equal(result.status, 1, file);
    assert.match(result.stderr, /upstream release workflow/i, file);
  }
});
