#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, "..");

const args = process.argv.slice(2);
const quiet = args.includes("--quiet") || args.includes("-q");
const arg = args.find((a) => !a.startsWith("-"));

if (!arg) {
  console.error("Usage: node scripts/bump-version.mjs <patch|minor|major|X.Y.Z> [--quiet]");
  process.exit(1);
}

const tauriConfPath = path.join(repoRoot, "mdedit", "src-tauri", "tauri.conf.json");
const packageJsonPath = path.join(repoRoot, "mdedit", "package.json");
const packageLockPath = path.join(repoRoot, "mdedit", "package-lock.json");
const cargoTomlPath = path.join(repoRoot, "mdedit", "src-tauri", "Cargo.toml");

const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, "utf8"));
const currentVersion = String(tauriConf.version || "1.0.0").trim();
const match = currentVersion.match(/^(\d+)\.(\d+)\.(\d+)$/);
if (!match) {
  console.error(`Invalid current version in tauri.conf.json: ${currentVersion}`);
  process.exit(1);
}

let [, majStr, minStr, patStr] = match;
let major = Number(majStr);
let minor = Number(minStr);
let patch = Number(patStr);

let nextVersion = "";
if (arg === "patch") {
  nextVersion = `${major}.${minor}.${patch + 1}`;
} else if (arg === "minor") {
  nextVersion = `${major}.${minor + 1}.0`;
} else if (arg === "major") {
  nextVersion = `${major + 1}.0.0`;
} else if (/^\d+\.\d+\.\d+$/.test(arg)) {
  nextVersion = arg;
} else {
  console.error(`Unsupported version/bump argument: ${arg}. Use patch, minor, major, or X.Y.Z.`);
  process.exit(1);
}

// 1. Update mdedit/src-tauri/tauri.conf.json
tauriConf.version = nextVersion;
fs.writeFileSync(tauriConfPath, JSON.stringify(tauriConf, null, 2) + "\n", "utf8");

// 2. Update mdedit/package.json
const pkg = JSON.parse(fs.readFileSync(packageJsonPath, "utf8"));
pkg.version = nextVersion;
fs.writeFileSync(packageJsonPath, JSON.stringify(pkg, null, 2) + "\n", "utf8");

// 3. Update mdedit/package-lock.json root metadata if present
if (fs.existsSync(packageLockPath)) {
  const lock = JSON.parse(fs.readFileSync(packageLockPath, "utf8"));
  lock.version = nextVersion;
  if (lock.packages && lock.packages[""]) {
    lock.packages[""].version = nextVersion;
  }
  fs.writeFileSync(packageLockPath, JSON.stringify(lock, null, 2) + "\n", "utf8");
}

// 4. Update ONLY [package] version in mdedit/src-tauri/Cargo.toml (preserve dependency versions)
const cargoLines = fs.readFileSync(cargoTomlPath, "utf8").split(/\r?\n/);
let inPackageSection = false;
let updatedCargo = false;
const nextCargoLines = cargoLines.map((line) => {
  const trimmed = line.trim();
  if (trimmed.startsWith("[")) {
    inPackageSection = trimmed === "[package]";
    return line;
  }
  if (inPackageSection && !updatedCargo && /^version\s*=\s*"[^"]*"/.test(trimmed)) {
    updatedCargo = true;
    return `version = "${nextVersion}"`;
  }
  return line;
});

if (!updatedCargo) {
  console.error("Failed to locate [package] version in mdedit/src-tauri/Cargo.toml");
  process.exit(1);
}
fs.writeFileSync(cargoTomlPath, nextCargoLines.join("\n"), "utf8");

if (quiet) {
  process.stdout.write(nextVersion + "\n");
} else {
  console.log(`Bumped Tildex version: ${currentVersion} -> ${nextVersion}`);
  console.log(`  - mdedit/package.json`);
  console.log(`  - mdedit/src-tauri/Cargo.toml`);
  console.log(`  - mdedit/src-tauri/tauri.conf.json`);
}
