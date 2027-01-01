import fs from "node:fs";
import path from "node:path";
import process from "node:process";

const PLATFORM_MATCHERS = {
  darwinAarch64: (name) => /aarch64|arm64/i.test(name),
  darwinX64: (name) => /x86_64|x64|amd64/i.test(name),
  windowsX64: (name) => /x86_64|x64|amd64/i.test(name),
  linuxX64: (name) => /x86_64|x64|amd64/i.test(name),
};

function parseArgs(argv) {
  const args = {};

  for (let index = 0; index < argv.length; index += 1) {
    const key = argv[index];

    if (!key.startsWith("--")) continue;

    const value = argv[index + 1];

    if (value === undefined || value.startsWith("--")) {
      throw new Error(`Missing value for argument: ${key}`);
    }

    args[key.slice(2)] = value;
    index += 1;
  }

  return args;
}

function readSignature(dir, filename) {
  const signatureName = `${filename}.sig`;
  const signaturePath = path.join(dir, signatureName);

  if (!fs.existsSync(signaturePath)) return null;

  const signature = fs.readFileSync(signaturePath, "utf8").trim();

  if (!signature) {
    throw new Error(`Signature file is empty: ${signatureName}`);
  }

  return signature;
}

function getFiles(dir) {
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => entry.name)
    .filter((name) => !name.endsWith(".sig"))
    .sort();
}

function findSignedCandidates(dir, files, predicate) {
  return files.filter(
    (filename) =>
      predicate(filename) &&
      fs.existsSync(path.join(dir, `${filename}.sig`)),
  );
}

function selectUniqueCandidate(candidates, label) {
  if (candidates.length === 0) {
    throw new Error(`Missing signed updater artifact for ${label}`);
  }

  if (candidates.length > 1) {
    throw new Error(
      `Ambiguous updater artifacts for ${label}: ${candidates.join(", ")}`,
    );
  }

  return candidates[0];
}

function pickMacArtifact(dir, files, architecture, label) {
  const candidates = findSignedCandidates(
    dir,
    files,
    (filename) =>
      filename.endsWith(".app.tar.gz") &&
      PLATFORM_MATCHERS[architecture](filename),
  );

  const filename = selectUniqueCandidate(candidates, label);
  const signature = readSignature(dir, filename);

  return { filename, signature };
}

function pickWindowsArtifact(dir, files) {
  const nsisCandidates = findSignedCandidates(
    dir,
    files,
    (filename) =>
      PLATFORM_MATCHERS.windowsX64(filename) &&
      /-setup\.exe$/i.test(filename),
  );

  if (nsisCandidates.length > 0) {
    const filename = selectUniqueCandidate(
      nsisCandidates,
      "windows-x86_64 NSIS",
    );

    return {
      filename,
      signature: readSignature(dir, filename),
    };
  }

  const msiCandidates = findSignedCandidates(
    dir,
    files,
    (filename) =>
      PLATFORM_MATCHERS.windowsX64(filename) &&
      /\.msi$/i.test(filename),
  );

  const filename = selectUniqueCandidate(
    msiCandidates,
    "windows-x86_64 MSI",
  );

  return {
    filename,
    signature: readSignature(dir, filename),
  };
}

function pickLinuxArtifact(dir, files) {
  const candidates = findSignedCandidates(
    dir,
    files,
    (filename) =>
      /\.AppImage$/i.test(filename) &&
      !/aarch64|arm64/i.test(filename) &&
      PLATFORM_MATCHERS.linuxX64(filename),
  );

  const filename = selectUniqueCandidate(candidates, "linux-x86_64 AppImage");

  return {
    filename,
    signature: readSignature(dir, filename),
  };
}

function validateInputs({ dir, repo, tag, version }) {
  if (!dir || !fs.existsSync(dir) || !fs.statSync(dir).isDirectory()) {
    throw new Error(`Assets directory does not exist: ${dir}`);
  }

  if (!repo || !/^[^/]+\/[^/]+$/.test(repo)) {
    throw new Error(`Invalid repository slug: ${repo}`);
  }

  if (!tag || !version) {
    throw new Error("Both --tag and --version are required.");
  }
}

export function buildUpdaterManifest({
  dir,
  repo,
  tag,
  version,
  notes = "",
  pubDate = new Date().toISOString(),
}) {
  validateInputs({ dir, repo, tag, version });

  const files = getFiles(dir);

  const darwinAarch64 = pickMacArtifact(
    dir,
    files,
    "darwinAarch64",
    "darwin-aarch64",
  );

  const darwinX64 = pickMacArtifact(
    dir,
    files,
    "darwinX64",
    "darwin-x86_64",
  );

  const windowsX64 = pickWindowsArtifact(dir, files);
  const linuxX64 = pickLinuxArtifact(dir, files);

  const assetUrl = (filename) =>
    `https://github.com/${repo}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(filename)}`;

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

  const notes =
    args.notesFile && fs.existsSync(args.notesFile)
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
  fs.writeFileSync(
    outPath,
    `${JSON.stringify(manifest, null, 2)}\n`,
    "utf8",
  );

  console.log(`Generated updater manifest at ${outPath}`);
}

const entryPath = process.argv[1]
  ? path.resolve(process.argv[1])
  : null;

const modulePath = decodeURIComponent(new URL(import.meta.url).pathname);

if (entryPath === modulePath) {
  try {
    main();
  } catch (error) {
    console.error(`Updater manifest generation failed: ${error.message}`);
    process.exit(1);
  }
}
