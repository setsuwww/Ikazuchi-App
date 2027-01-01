import crypto from "node:crypto";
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
    const raw = fs.readFileSync(
      path.join(packageRoot, "package.json"),
      "utf8",
    );

    return JSON.parse(raw).version || "0.1.0";
  } catch {
    return "0.1.0";
  }
}

export function getPlatformKey() {
  return `${process.platform}-${process.arch}`;
}

export function getBinaryAssetName(
  platformKey = getPlatformKey(),
) {
  return ASSET_MAP[platformKey] || null;
}

export function getInstalledBinaryPath() {
  const executable =
    process.platform === "win32" ? "ikz.exe" : "ikz";

  return path.join(__dirname, executable);
}

export function getDownloadUrl(version, assetName) {
  if (process.env.IKAZUCHI_BINARY_URL) {
    return process.env.IKAZUCHI_BINARY_URL;
  }

  const cleanVersion = String(
    version || readPackageVersion(),
  ).replace(/^v/, "");

  return (
    `https://github.com/${GITHUB_REPO}/releases/download/` +
    `cli-v${cleanVersion}/${assetName}`
  );
}

function getChecksumUrl(version) {
  if (process.env.IKAZUCHI_CHECKSUM_URL) {
    return process.env.IKAZUCHI_CHECKSUM_URL;
  }

  if (process.env.IKAZUCHI_BINARY_URL) {
    throw new Error(
      "Custom binary URL requires IKAZUCHI_CHECKSUM_URL.",
    );
  }

  const cleanVersion = String(
    version || readPackageVersion(),
  ).replace(/^v/, "");

  return (
    `https://github.com/${GITHUB_REPO}/releases/download/` +
    `cli-v${cleanVersion}/SHA256SUMS`
  );
}

async function fetchBuffer(url, version) {
  const response = await fetch(url, {
    headers: {
      "User-Agent": `ikz-cli/${version}`,
    },
    redirect: "follow",
  });

  if (!response.ok) {
    throw new Error(
      `HTTP ${response.status} while downloading ${url}`,
    );
  }

  return Buffer.from(await response.arrayBuffer());
}

function parseExpectedChecksum(content, assetName) {
  const line = content
    .split(/\r?\n/)
    .find((entry) => {
      const parts = entry.trim().split(/\s+/);
      return parts.at(-1) === assetName;
    });

  if (!line) {
    throw new Error(
      `Checksum entry not found for ${assetName}.`,
    );
  }

  const expected = line.trim().split(/\s+/)[0];

  if (!/^[a-f0-9]{64}$/i.test(expected)) {
    throw new Error(
      `Invalid SHA-256 checksum for ${assetName}.`,
    );
  }

  return expected.toLowerCase();
}

function verifyChecksum(buffer, expected, assetName) {
  const actual = crypto
    .createHash("sha256")
    .update(buffer)
    .digest("hex");

  if (actual !== expected) {
    throw new Error(
      `SHA-256 verification failed for ${assetName}. ` +
      "The downloaded binary does not match its checksum.",
    );
  }
}

export async function downloadBinaryIfNeeded({
  version = readPackageVersion(),
  quiet = false,
} = {}) {
  if (process.env.IKAZUCHI_SKIP_DOWNLOAD === "1") {
    return null;
  }

  const destination = getInstalledBinaryPath();

  if (fs.existsSync(destination)) {
    return destination;
  }

  const platformKey = getPlatformKey();
  const assetName = getBinaryAssetName(platformKey);

  if (!assetName) {
    throw new Error(
      `No prebuilt binary for ${platformKey}.`,
    );
  }

  const binaryUrl = getDownloadUrl(version, assetName);
  const checksumUrl = getChecksumUrl(version);

  if (!quiet) {
    console.log(
      `Downloading ikz CLI v${version} (${platformKey})...`,
    );
  }

  const [checksumBuffer, binaryBuffer] = await Promise.all([
    fetchBuffer(checksumUrl, version),
    fetchBuffer(binaryUrl, version),
  ]);

  const expected = parseExpectedChecksum(
    checksumBuffer.toString("utf8"),
    assetName,
  );

  verifyChecksum(binaryBuffer, expected, assetName);

  const temporaryPath = `${destination}.tmp-${process.pid}`;

  try {
    fs.mkdirSync(__dirname, { recursive: true });
    fs.writeFileSync(temporaryPath, binaryBuffer);

    if (process.platform !== "win32") {
      fs.chmodSync(temporaryPath, 0o755);
    }

    fs.renameSync(temporaryPath, destination);
  } finally {
    if (fs.existsSync(temporaryPath)) {
      fs.rmSync(temporaryPath, { force: true });
    }
  }

  if (!quiet) {
    console.log("Binary downloaded and SHA-256 verified.");
  }

  return destination;
}

function isDirectCliInvocation() {
  if (!process.argv[1]) return false;

  try {
    return (
      pathToFileURL(fs.realpathSync(process.argv[1])).href ===
      import.meta.url
    );
  } catch {
    return path.resolve(process.argv[1]) === path.resolve(__filename);
  }
}

if (isDirectCliInvocation()) {
  downloadBinaryIfNeeded({ quiet: false })
    .then(() => process.exit(0))
    .catch((error) => {
      console.error(`ikz: ${error.message}`);
      process.exit(1);
    });
}
