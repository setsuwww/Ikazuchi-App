import fs from "node:fs";
import path from "node:path";
import process from "node:process";

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i += 1) {
    const key = argv[i];
    if (!key.startsWith("--")) continue;
    const value = argv[i + 1];
    if (value === undefined || value.startsWith("--")) {
      throw new Error(`Missing value for argument: ${key}`);
    }
    args[key.slice(2)] = value;
    i += 1;
  }
  return args;
}

function readSignature(dir, filename) {
  const sigName = `${filename}.sig`;
  const sigPath = path.join(dir, sigName);
  if (!fs.existsSync(sigPath)) return null;
  const content = fs.readFileSync(sigPath, "utf8").trim();
  if (!content) {
    throw new Error(`Signature file is empty: ${sigName}`);
  }
  return content;
}

function pickSignedAsset(dir, files, matchers, label) {
  for (const matcher of matchers) {
    const candidate = files.find(
      (file) => matcher(file) && !file.endsWith(".sig") && fs.existsSync(path.join(dir, `${file}.sig`)),
    );
    if (candidate) {
      const signature = readSignature(dir, candidate);
      if (signature) {
        return { filename: candidate, signature };
      }
    }
  }
  throw new Error(`Missing signed updater artifact for ${label}`);
}

export function buildUpdaterManifest({
  dir,
  repo,
  tag,
  version,
  notes = "",
  pubDate = new Date().toISOString(),
}) {
  if (!dir || !fs.existsSync(dir)) {
    throw new Error(`Assets directory does not exist: ${dir}`);
  }
  if (!repo || !repo.includes("/")) {
    throw new Error(`Invalid repository slug: ${repo}`);
  }
  if (!tag || !version) {
    throw new Error("Both --tag and --version are required.");
  }

  const files = fs
    .readdirSync(dir)
    .filter((name) => fs.statSync(path.join(dir, name)).isFile())
    .sort();

  const assetUrl = (filename) =>
    `https://github.com/${repo}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(filename)}`;

  const darwinAarch64 = pickSignedAsset(
    dir,
    files,
    [
      (f) => /aarch64|arm64/i.test(f) && f.endsWith(".app.tar.gz"),
    ],
    "darwin-aarch64",
  );

  const darwinX64 = pickSignedAsset(
    dir,
    files,
    [
      (f) => /x86_64|x64/i.test(f) && f.endsWith(".app.tar.gz"),
    ],
    "darwin-x86_64",
  );

  // Prefer NSIS setup installer on Windows; fall back to MSI if NSIS is absent.
  const windowsX64 = pickSignedAsset(
    dir,
    files,
    [
      (f) => /x64|x86_64/i.test(f) && /-setup\.exe$/i.test(f),
      (f) => /-setup\.exe$/i.test(f),
      (f) => /x64|x86_64/i.test(f) && /\.nsis\.zip$/i.test(f),
      (f) => /x64|x86_64/i.test(f) && /\.msi$/i.test(f),
      (f) => /\.msi$/i.test(f),
    ],
    "windows-x86_64",
  );

  const linuxX64 = pickSignedAsset(
    dir,
    files,
    [
      (f) => /\.AppImage$/i.test(f) && !/aarch64|arm64/i.test(f),
      (f) => /\.AppImage\.tar\.gz$/i.test(f) && !/aarch64|arm64/i.test(f),
    ],
    "linux-x86_64",
  );

  return {
    version,
    notes,
    pub_date: pubDate,
    platforms: {
      "darwin-aarch64": {
        signature: darwinAarch64.signature,
        url: assetUrl(darwinAarch64.filename),
      },
      "darwin-x86_64": {
        signature: darwinX64.signature,
        url: assetUrl(darwinX64.filename),
      },
      "windows-x86_64": {
        signature: windowsX64.signature,
        url: assetUrl(windowsX64.filename),
      },
      "linux-x86_64": {
        signature: linuxX64.signature,
        url: assetUrl(linuxX64.filename),
      },
    },
  };
}

function main() {
  const args = parseArgs(process.argv.slice(2));
  const outPath = args.out || path.join(args.dir || ".", "latest.json");
  const notes = args.notesFile && fs.existsSync(args.notesFile)
    ? fs.readFileSync(args.notesFile, "utf8").trim()
    : args.notes || "";

  const manifest = buildUpdaterManifest({
    dir: args.dir,
    repo: args.repo,
    tag: args.tag,
    version: args.version,
    notes,
  });

  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");
  console.log(`Generated updater manifest at ${outPath}`);
}

const isEntrypoint =
  process.argv[1] &&
  path.resolve(process.argv[1]) === path.resolve(new URL(import.meta.url).pathname);

if (isEntrypoint) {
  try {
    main();
  } catch (error) {
    console.error(`Updater manifest generation failed: ${error.message}`);
    process.exit(1);
  }
}
