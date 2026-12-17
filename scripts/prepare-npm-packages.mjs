import fs from "node:fs";
import path from "node:path";

const TARGETS = [
  {
    asset: "ikz-win32-x64.exe",
    artifactDir: "ikz-x86_64-pc-windows-msvc",
    bin: "ikz.exe",
    unix: false,
  },
  {
    asset: "ikz-darwin-arm64",
    artifactDir: "ikz-aarch64-apple-darwin",
    bin: "ikz",
    unix: true,
  },
  {
    asset: "ikz-darwin-x64",
    artifactDir: "ikz-x86_64-apple-darwin",
    bin: "ikz",
    unix: true,
  },
  {
    asset: "ikz-linux-x64",
    artifactDir: "ikz-x86_64-unknown-linux-gnu",
    bin: "ikz",
    unix: true,
  },
  {
    asset: "ikz-linux-arm64",
    artifactDir: "ikz-aarch64-unknown-linux-gnu",
    bin: "ikz",
    unix: true,
  },
];

function main() {
  const args = process.argv.slice(2);
  let artifactsRoot = "dist-cli";
  let assetsOut = "dist-cli-assets";
  let version = null;

  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--artifacts" && args[i + 1]) {
      artifactsRoot = args[++i];
    } else if (args[i] === "--out" && args[i + 1]) {
      assetsOut = args[++i];
    } else if (args[i] === "--version" && args[i + 1]) {
      version = args[++i].replace(/^cli-v/, "").replace(/^v/, "");
    }
  }

  const rootDir = process.cwd();
  const mainPkgPath = path.join(rootDir, "packages", "ikazuchi", "package.json");
  const mainPkg = JSON.parse(fs.readFileSync(mainPkgPath, "utf8"));
  const resolvedVersion = version || mainPkg.version;

  mainPkg.version = resolvedVersion;
  fs.writeFileSync(mainPkgPath, `${JSON.stringify(mainPkg, null, 2)}\n`, "utf8");

  const outDir = path.join(rootDir, assetsOut);
  fs.mkdirSync(outDir, { recursive: true });

  for (const target of TARGETS) {
    const sourceBin = path.join(rootDir, artifactsRoot, target.artifactDir, target.bin);
    if (!fs.existsSync(sourceBin)) {
      console.warn(`Skipping ${target.asset}: binary not found at ${sourceBin}`);
      continue;
    }

    const destBin = path.join(outDir, target.asset);
    fs.copyFileSync(sourceBin, destBin);
    if (target.unix) {
      fs.chmodSync(destBin, 0o755);
    }
    console.log(`Staged release asset -> ${destBin}`);
  }
}

main();
