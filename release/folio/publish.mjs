// Manual downloads only. The upstream signed release, main and feeds are independent.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, lstatSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CHANGELOG, extractChangelogSection } from "../common/check-release.mjs";
import { workspaceVersion } from "../common/version.mjs";

const repo = "xjfyt/Folio";
const digest = file => "sha256:" + createHash("sha256").update(readFileSync(file)).digest("hex");

export function expectedPackages(version) {
  const files = new Map();
  function add(platform, endings) {
    for (const ext of endings) {
      files.set(`Folio-${version}-${platform}${ext}`, `Folio-${platform}`);
    }
  }
  for (const arch of ["arm64", "x64"]) {
    add("windows-" + arch, ["-setup.exe", ".msi", "-portable.zip"]);
    add("macos-" + arch, [".zip", ".dmg"]);
    add("linux-" + arch, [".deb", ".rpm", ".tar.gz", ".AppImage"]);
  }
  add("web-wasm", [".zip"]);
  return files;
}

export function collect(version, packages, dist) {
  mkdirSync(dist);
  const lines = [];
  for (const [name, folder] of expectedPackages(version)) {
    const file = join(packages, folder, name);
    const info = lstatSync(file);
    if (!info.isFile() || !info.size) throw new Error("Invalid package: " + name);
    const line = digest(file).slice(7) + "  " + name;
    if (folder.startsWith("Folio-windows-")) {
      const sums = readFileSync(join(packages, folder, "SHA256SUMS.txt"), "utf8");
      if (!sums.split(/\r?\n/).includes(line)) throw new Error("Checksum mismatch: " + name);
    }
    copyFileSync(file, join(dist, name));
    lines.push(line);
  }
  writeFileSync(join(dist, "SHA256SUMS.txt"), lines.join("\n") + "\n");
}

export function verifyAssets(assets, files) {
  const pending = new Set(files);
  for (const asset of assets) {
    if (!pending.delete(asset.name) || asset.state !== "uploaded" ||
        asset.digest !== digest(join("dist", asset.name))) {
      throw new Error("Unverified release asset: " + asset.name);
    }
  }
  if (pending.size) throw new Error("Missing release assets: " + [...pending]);
}

function publish(version) {
  const sha = process.env.GITHUB_SHA;
  if (process.env.GITHUB_REPOSITORY !== repo || process.env.GITHUB_REF !== "refs/heads/main" ||
      process.env.EXPECTED_SHA !== sha || !/^[a-f0-9]{40}$/.test(sha)) {
    throw new Error("Unexpected repository or commit");
  }
  const gh = (...args) => execFileSync("gh", args, { encoding: "utf8" }).trim();
  const api = path => JSON.parse(gh("api", "repos/" + repo + "/" + path));
  const tag = "v" + version;
  const files = [...expectedPackages(version).keys(), "SHA256SUMS.txt"];
  const notes = [CHANGELOG.zh, CHANGELOG.en].map(file =>
    extractChangelogSection(readFileSync(file, "utf8"), version).trim());
  notes.push(`[Source and build scripts](https://github.com/${repo}/tree/${sha}) · GPL-3.0-or-later`);
  writeFileSync("notes.md", notes.join("\n\n---\n\n"));
  // Atomic create, never move a tag. Only edit the new draft returned by this call.
  if (api("git/ref/heads/main").object.sha !== sha) throw new Error("Branch moved");
  gh("api", "--method", "POST", "repos/" + repo + "/git/refs", "-f", "ref=refs/tags/" + tag, "-f", "sha=" + sha);
  const draft = JSON.parse(gh("api", "--method", "POST", "repos/" + repo + "/releases",
    "-f", "tag_name=" + tag, "-f", "target_commitish=" + sha, "-F", "draft=true",
    "-f", "name=Folio " + version, "-F", "body=@notes.md"));
  if (!draft.draft || draft.tag_name !== tag) throw new Error("Unexpected draft");
  gh("release", "upload", tag, "-R", repo, ...files.map(file => join("dist", file)));
  const path = "releases/" + draft.id;
  const ready = api(path);
  if (api("git/ref/heads/main").object.sha !== sha) throw new Error("Branch moved");
  if (!ready.draft || ready.tag_name !== tag || api("git/ref/tags/" + tag).object.sha !== sha) {
    throw new Error("Draft or tag changed");
  }
  verifyAssets(ready.assets, files);
  gh("api", "--method", "PATCH", "repos/" + repo + "/" + path, "-F", "draft=false");
  const finished = api(path);
  if (finished.draft || !finished.published_at) throw new Error("Publication incomplete");
  verifyAssets(finished.assets, files);
  console.log(finished.html_url);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const version = workspaceVersion();
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error("Expected stable VERSION");
  if (process.argv[2] === "--publish") publish(version);
  else collect(version, "packages", "dist");
}
