import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const packageRoot = path.resolve(__dirname, "..");

const GITHUB_REPO = "setsuwww/Ikazuchi-App";

const ASSET_MAP = {
  "win32-x64": "ikz-win32-x64.exe",
  "darwin-arm64": "ikz-darwin-arm64",
  "darwin-x64": "ikz-darwin-x64",
  "linux-x64": "ikz-linux-x64",
  "linux-arm64": "ikz-linux-arm64",
};

export function readPackageVersion() {
  try {
    const raw = fs.readFileSync(path.join(packageRoot, "package.json"), "utf8");
    const parsed = JSON.parse(raw);
    return parsed.version || "0.1.0";
  } catch {
    return "0.1.0";
  }
}

export function getPlatformKey() {
  return `${process.platform}-${process.arch}`;
}

export function getBinaryAssetName(platformKey = getPlatformKey()) {
  return ASSET_MAP[platformKey] || null;
}

export function getInstalledBinaryPath() {
  const exeName = process.platform === "win32" ? "ikz.exe" : "ikz";
  return path.join(__dirname, exeName);
}

function hasLocalRepoCargoBinary() {
  const exeName = process.platform === "win32" ? "ikz.exe" : "ikz";
  const repoRoot = path.resolve(packageRoot, "../..");
  const candidates = [
    path.join(repoRoot, "target", "release", exeName),
    path.join(repoRoot, "target", "debug", exeName),
  ];
  return candidates.some((candidate) => fs.existsSync(candidate));
}

export function getDownloadUrl(version, assetName) {
  if (process.env.IKAZUCHI_BINARY_URL) {
    return process.env.IKAZUCHI_BINARY_URL;
  }
  const cleanVersion = String(version || readPackageVersion()).replace(/^v/, "");
  return `https://github.com/${GITHUB_REPO}/releases/download/cli-v${cleanVersion}/${assetName}`;
}

export async function downloadBinaryIfNeeded({
  version = readPackageVersion(),
  quiet = false,
} = {}) {
  if (process.env.IKAZUCHI_SKIP_DOWNLOAD === "1") {
    return null;
  }

  const destPath = getInstalledBinaryPath();
  if (fs.existsSync(destPath)) {
    return destPath;
  }

  const platformKey = getPlatformKey();
  const assetName = getBinaryAssetName(platformKey);
  if (!assetName) {
    if (!quiet) {
      console.warn(
        `ikz: No prebuilt binary for platform ${platformKey}. Build locally with \`cargo build -p ikazuchi-cli --release\`.`,
      );
    }
    return null;
  }

  const url = getDownloadUrl(version, assetName);
  if (!quiet) {
    console.log(`Downloading ikz CLI v${version} (${platformKey})...`);
  }

  const response = await fetch(url, {
    headers: { "User-Agent": `ikz-cli/${version}` },
    redirect: "follow",
  });

  if (!response.ok) {
    throw new Error(`HTTP ${response.status} while downloading ${url}`);
  }

  const buffer = Buffer.from(await response.arrayBuffer());
  const tmpPath = `${destPath}.tmp-${process.pid}`;
  fs.mkdirSync(__dirname, { recursive: true });
  fs.writeFileSync(tmpPath, buffer);
  if (process.platform !== "win32") {
    fs.chmodSync(tmpPath, 0o755);
  }
  fs.renameSync(tmpPath, destPath);
  return destPath;
}

function isDirectCliInvocation() {
  if (!process.argv[1]) return false;
  try {
    return pathToFileURL(fs.realpathSync(process.argv[1])).href === import.meta.url;
  } catch {
    return path.resolve(process.argv[1]) === path.resolve(__filename);
  }
}

if (isDirectCliInvocation()) {
  if (process.env.IKAZUCHI_BIN || hasLocalRepoCargoBinary()) {
    process.exit(0);
  }

  downloadBinaryIfNeeded({ quiet: false })
    .then(() => {
      process.exit(0);
    })
    .catch((error) => {
      console.warn(
        `ikz: Could not pre-download native binary (${error.message}). It will retry on first run or use a local Cargo build.`,
      );
      process.exit(0);
    });
}
