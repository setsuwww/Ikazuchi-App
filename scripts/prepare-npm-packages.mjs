import crypto from "node:crypto";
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

function parseArgs(args) {
  const options = {
    artifacts: "dist-cli",
    out: "dist-cli-assets",
    version: null,
  };

  for (let i = 0; i < args.length; i++) {
    const arg = args[i];

    if (arg === "--artifacts" && args[i + 1]) {
      options.artifacts = args[++i];
    } else if (arg === "--out" && args[i + 1]) {
      options.out = args[++i];
    } else if (arg === "--version" && args[i + 1]) {
      options.version = args[++i]
        .replace(/^cli-v/, "")
        .replace(/^v/, "");
    } else {
      throw new Error(`Unknown or incomplete argument: ${arg}`);
    }
  }

  return options;
}

function sha256(filePath) {
  return crypto
    .createHash("sha256")
    .update(fs.readFileSync(filePath))
    .digest("hex");
}

function main() {
  const options = parseArgs(process.argv.slice(2));
  const rootDir = process.cwd();

  const packagePath = path.join(
    rootDir,
    "packages",
    "ikazuchi",
    "package.json",
  );

  const packageJson = JSON.parse(
    fs.readFileSync(packagePath, "utf8"),
  );

  const version = options.version || packageJson.version;

  if (!/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version)) {
    throw new Error(`Invalid release version: ${version}`);
  }

  const artifactsRoot = path.resolve(rootDir, options.artifacts);
  const outputDir = path.resolve(rootDir, options.out);

  // Validate every artifact before changing anything.
  const validated = TARGETS.map((target) => {
    const source = path.join(
      artifactsRoot,
      target.artifactDir,
      target.bin,
    );

    if (!fs.existsSync(source)) {
      throw new Error(`Required binary is missing: ${source}`);
    }

    const stat = fs.statSync(source);

    if (!stat.isFile() || stat.size === 0) {
      throw new Error(`Invalid or empty binary: ${source}`);
    }

    return { ...target, source };
  });

  // Only mutate package metadata after all binaries are available.
  packageJson.version = version;

  const staged = [];

  fs.rmSync(outputDir, { recursive: true, force: true });
  fs.mkdirSync(outputDir, { recursive: true });

  for (const target of validated) {
    const destination = path.join(outputDir, target.asset);

    fs.copyFileSync(target.source, destination);

    if (target.unix) {
      fs.chmodSync(destination, 0o755);
    }

    staged.push({
      asset: target.asset,
      checksum: sha256(destination),
    });

    console.log(`Staged: ${target.asset}`);
  }

  const checksumContent = staged
    .map(({ asset, checksum }) => `${checksum}  ${asset}`)
    .join("\n");

  fs.writeFileSync(
    path.join(outputDir, "SHA256SUMS"),
    `${checksumContent}\n`,
    "utf8",
  );

  fs.writeFileSync(
    packagePath,
    `${JSON.stringify(packageJson, null, 2)}\n`,
    "utf8",
  );

  console.log(`\nCLI v${version} staging complete.`);
  console.log(`Staged binaries: ${staged.length}`);
  console.log("Generated: SHA256SUMS");
}

try {
  main();
} catch (error) {
  console.error(`Release staging failed: ${error.message}`);
  process.exit(1);
}
