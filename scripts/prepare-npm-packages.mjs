import fs from "node:fs";
import path from "node:path";

const TARGETS = [
  {
    pkg: "cli-win32-x64",
    os: "win32",
    cpu: "x64",
    bin: "ikz.exe",
    artifactDir: "ikz-x86_64-pc-windows-msvc",
  },
  {
    pkg: "cli-darwin-arm64",
    os: "darwin",
    cpu: "arm64",
    bin: "ikz",
    artifactDir: "ikz-aarch64-apple-darwin",
  },
  {
    pkg: "cli-darwin-x64",
    os: "darwin",
    cpu: "x64",
    bin: "ikz",
    artifactDir: "ikz-x86_64-apple-darwin",
  },
  {
    pkg: "cli-linux-x64",
    os: "linux",
    cpu: "x64",
    bin: "ikz",
    artifactDir: "ikz-x86_64-unknown-linux-gnu",
  },
  {
    pkg: "cli-linux-arm64",
    os: "linux",
    cpu: "arm64",
    bin: "ikz",
    artifactDir: "ikz-aarch64-unknown-linux-gnu",
  },
];

function main() {
  const args = process.argv.slice(2);
  let artifactsRoot = "dist-cli";
  let version = null;

  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--artifacts" && args[i + 1]) {
      artifactsRoot = args[++i];
    } else if (args[i] === "--version" && args[i + 1]) {
      version = args[++i].replace(/^v/, "");
    }
  }

  const rootDir = process.cwd();
  const mainPkgPath = path.join(rootDir, "packages", "ikazuchi", "package.json");
  const mainPkg = JSON.parse(fs.readFileSync(mainPkgPath, "utf8"));
  const resolvedVersion = version || mainPkg.version;

  mainPkg.version = resolvedVersion;
  for (const target of TARGETS) {
    const scopedName = `@ikazuchi/${target.pkg}`;
    mainPkg.optionalDependencies[scopedName] = resolvedVersion;
  }
  fs.writeFileSync(mainPkgPath, `${JSON.stringify(mainPkg, null, 2)}\n`, "utf8");

  for (const target of TARGETS) {
    const stageDir = path.join(rootDir, "packages", target.pkg);
    const binDir = path.join(stageDir, "bin");
    fs.mkdirSync(binDir, { recursive: true });

    const manifest = {
      name: `@ikazuchi/${target.pkg}`,
      version: resolvedVersion,
      description: `Prebuilt Ikazuchi CLI binary for ${target.os}-${target.cpu}`,
      license: "MIT",
      os: [target.os],
      cpu: [target.cpu],
      files: ["bin"],
      preferUnplugged: true,
    };

    fs.writeFileSync(
      path.join(stageDir, "package.json"),
      `${JSON.stringify(manifest, null, 2)}\n`,
      "utf8",
    );

    const sourceBin = path.join(rootDir, artifactsRoot, target.artifactDir, target.bin);
    if (fs.existsSync(sourceBin)) {
      const destBin = path.join(binDir, target.bin);
      fs.copyFileSync(sourceBin, destBin);
      if (target.os !== "win32") {
        fs.chmodSync(destBin, 0o755);
      }
      console.log(`Staged ${scopedDisplayName(target)} -> ${destBin}`);
    } else {
      console.warn(`Warning: binary not found at ${sourceBin}`);
    }
  }
}

function scopedDisplayName(target) {
  return `@ikazuchi/${target.pkg}`;
}

main();
