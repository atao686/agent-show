import fs from "node:fs";
import path from "node:path";
import process from "node:process";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const failures = [];

function readJson(relativePath) {
  return JSON.parse(fs.readFileSync(path.join(root, relativePath), "utf8"));
}

function requireCondition(condition, message) {
  if (!condition) failures.push(message);
}

const packageJson = readJson("package.json");
const packageLock = readJson("package-lock.json");
const cargoToml = fs.readFileSync(path.join(root, "src-tauri/Cargo.toml"), "utf8");
const tauriConfig = readJson("src-tauri/tauri.conf.json");
const capability = readJson("src-tauri/capabilities/default.json");
const desktopSource = fs.readFileSync(path.join(root, "src-tauri/src/desktop.rs"), "utf8");
const frontendFiles = walk(path.join(root, "src"))
  .filter((file) => /\.(css|html|tsx?|jsx?)$/i.test(file))
  .map((file) => [file, fs.readFileSync(file, "utf8")]);
frontendFiles.push([
  path.join(root, "index.html"),
  fs.readFileSync(path.join(root, "index.html"), "utf8"),
]);

for (const file of ["LICENSE", "NOTICE"]) {
  requireCondition(fs.existsSync(path.join(root, file)), `${file} is missing`);
}

const resources = tauriConfig.bundle?.resources ?? {};
requireCondition(resources["../LICENSE"] === "LICENSE", "LICENSE is not bundled");
requireCondition(resources["../NOTICE"] === "NOTICE", "NOTICE is not bundled");

const csp = tauriConfig.app?.security?.csp ?? "";
requireCondition(csp.includes("default-src 'self'"), "CSP must default to local resources");
requireCondition(csp.includes("object-src 'none'"), "CSP must block objects");
const cspWithoutIpc = csp.replaceAll("http://ipc.localhost", "");
requireCondition(
  !/\bhttps?:\/\//i.test(cspWithoutIpc),
  "CSP must not allow remote HTTP(S) origins",
);

requireCondition(
  JSON.stringify(capability.permissions) === JSON.stringify(["core:event:default"]),
  "main window capability must remain event-only",
);
requireCondition(
  /^tauri-plugin-dialog\s*=\s*"2"$/m.test(cargoToml),
  "Rust dialog plugin must be present and major-version pinned",
);
requireCondition(
  /^default-run\s*=\s*"agent-show"$/m.test(cargoToml),
  "Cargo default-run must remain the desktop application",
);

const forbiddenCargo = ["reqwest", "ureq", "hyper", "tauri-plugin-updater"];
for (const dependency of forbiddenCargo) {
  requireCondition(
    !new RegExp(`^${dependency}\\s*=`, "m").test(cargoToml),
    `forbidden direct Cargo dependency: ${dependency}`,
  );
}
const npmDependencies = {
  ...(packageJson.dependencies ?? {}),
  ...(packageJson.optionalDependencies ?? {}),
};
requireCondition(
  !("@tauri-apps/plugin-dialog" in npmDependencies),
  "WebView dialog plugin must remain absent",
);
for (const dependency of ["axios", "electron-updater", "node-fetch", "ws"]) {
  requireCondition(!(dependency in npmDependencies), `forbidden npm dependency: ${dependency}`);
}

const npmPackages = Object.entries(packageLock.packages ?? {}).filter(([location]) => location);
for (const [location, metadata] of npmPackages) {
  requireCondition(Boolean(metadata.license), `npm package has no license metadata: ${location}`);
}
const cargoMetadata = spawnSync(
  "cargo",
  [
    "metadata",
    "--locked",
    "--format-version",
    "1",
    "--manifest-path",
    path.join(root, "src-tauri/Cargo.toml"),
  ],
  { cwd: root, encoding: "utf8", maxBuffer: 20 * 1024 * 1024 },
);
requireCondition(cargoMetadata.status === 0, "cargo metadata failed during license audit");
let cargoPackages = [];
if (cargoMetadata.status === 0) {
  cargoPackages = JSON.parse(cargoMetadata.stdout).packages;
  for (const metadata of cargoPackages) {
    requireCondition(
      Boolean(metadata.license),
      `Cargo package has no license metadata: ${metadata.name}@${metadata.version}`,
    );
  }
}

for (const token of ["TrayIcon", "tauri_plugin_updater", "UpdaterExt"]) {
  requireCondition(!desktopSource.includes(token), `forbidden desktop integration: ${token}`);
}
requireCondition(!("plugins" in tauriConfig), "Tauri plugins must be absent in v1");

const remoteAssetPatterns = [
  /(?:src|href)\s*=\s*["']https?:\/\//i,
  /url\(\s*["']?https?:\/\//i,
  /\b(?:fetch|XMLHttpRequest|WebSocket|EventSource)\s*\(/,
  /navigator\.sendBeacon\s*\(/,
];
for (const [file, source] of frontendFiles) {
  requireCondition(
    !source.includes("@tauri-apps/plugin-dialog"),
    `WebView dialog import in ${path.relative(root, file)}`,
  );
  for (const pattern of remoteAssetPatterns) {
    requireCondition(
      !pattern.test(source),
      `remote UI/network pattern ${pattern} in ${path.relative(root, file)}`,
    );
  }
}

if (failures.length > 0) {
  for (const failure of failures) console.error(`release-audit: ${failure}`);
  process.exit(1);
}
console.log(
  `release-audit: passed (${frontendFiles.length} frontend files, ${npmPackages.length} npm licenses, ${cargoPackages.length} Cargo licenses, Rust-only dialog, event-only capability, local-only CSP)`,
);

function walk(directory) {
  return fs.readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const target = path.join(directory, entry.name);
    return entry.isDirectory() ? walk(target) : [target];
  });
}
