#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";
import {
  downloadBinaryIfNeeded,
  getInstalledBinaryPath,
  getPlatformKey,
  readPackageVersion,
} from "./postinstall.mjs";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const packageRoot = path.resolve(__dirname, "..");

const CONFIG_CANDIDATES = [
  "ikazuchi.config.js",
  "ikazuchi.config.mjs",
  "ikazuchi.config.cjs",
];

const ACCENT_COLORS = {
  violet: "\x1b[38;2;139;92;246m",
  amber: "\x1b[38;2;245;158;11m",
  cyan: "\x1b[38;2;34;211;238m",
  emerald: "\x1b[38;2;16;185;129m",
};

const ANSI = {
  reset: "\x1b[0m",
  bold: "\x1b[1m",
  dim: "\x1b[2m",
  yellow: "\x1b[38;2;253;224;71m",
  violet: "\x1b[38;2;139;92;246m",
  red: "\x1b[38;2;248;113;113m",
};

function supportsColor() {
  return process.stdout.isTTY && !process.env.NO_COLOR;
}

function colorize(text, code) {
  return supportsColor() ? `${code}${text}${ANSI.reset}` : text;
}

function buildDefaultConfigContent() {
  return `// ikazuchi.config.js
export default {
  // Pengaturan ikon & tampilan CLI di terminal
  branding: {
    showBanner: true,
    label: "IKAZUCHI",
    symbol: "⚡",
    accent: "violet", // "violet" | "amber" | "cyan" | "emerald"
    icon: "./node_modules/ikz/assets/ikazuchi-icon.svg",
  },

  // Lokasi output setelah menjalankan \`npx ikz optimize\`, \`simplify\`, atau \`components\`
  output: {
    optimize: "./dist-ikazuchi/optimize",
    simplify: "./dist-ikazuchi/simplify",
    components: "./dist-ikazuchi/reports/components.json",
    mode: "preserve_structure", // "preserve_structure" | "directory" | "overwrite_source"
  },

  // Pengaturan component scanner & folder ignore
  scanner: {
    threshold: 500,
    ignore: ["node_modules", ".git", "dist", "dist-ikazuchi", "target"],
  },

  // Batas maksimal ukuran file yang diproses (MB)
  processing: {
    maxFileSizeMb: 50,
  },

  // Opsional: folder penyimpanan history.json khusus project ini (null = pakai folder data OS)
  historyDir: null,
};
`;
}

function printBanner(config, command) {
  const branding = config?.branding ?? {};
  if (branding.showBanner === false || branding.showMascot === false) return;

  const symbol = branding.symbol || "⚡";
  const label = branding.label || "IKAZUCHI";
  const accentCode = ACCENT_COLORS[branding.accent] || ANSI.violet;
  const labelStyle = supportsColor() ? `${ANSI.bold}${accentCode}` : accentCode;
  const version = readPackageVersion();
  const iconHint = branding.icon ? ` ${colorize(`(${branding.icon})`, ANSI.dim)}` : "";

  const bolt = supportsColor() ? "\x1b[38;2;168;85;247m" : "";
  const white = supportsColor() ? "\x1b[1;38;2;248;250;252m" : "";
  const visor = supportsColor() ? "\x1b[48;2;22;14;34;38;2;168;85;247m" : "";
  const reset = supportsColor() ? ANSI.reset : "";

  const outputPreview =
    command === "optimize" || command === "simplify" || command === "components"
      ? config?.output?.[command] || null
      : null;

  console.log(
    `        ${bolt}_/${reset}              ${colorize(symbol, ANSI.yellow)} ${colorize(label, labelStyle)} ${colorize(`v${version}`, ANSI.dim)}${iconHint}`,
  );
  console.log(
    `    ${white}/\\__/${white}\\  ${bolt}//${reset}          ${colorize(`Command :: ${command}`, ANSI.dim)}`,
  );
  console.log(
    `   ${white}(${reset}${visor} > ─ ${reset}${white})${reset}              ${colorize(outputPreview ? `Output  :: ${outputPreview}` : "Engine  :: Rust Core", ANSI.dim)}`,
  );
  console.log(`   ${white}/( ${bolt}⚡${reset}${white} )\\${bolt}~${reset}`);
  console.log();
}

function findConfigFile(cwd, explicitPath) {
  if (explicitPath) {
    const resolved = path.resolve(cwd, explicitPath);
    if (!fs.existsSync(resolved)) {
      throw new Error(`Config file not found: ${resolved}`);
    }
    return resolved;
  }

  for (const name of CONFIG_CANDIDATES) {
    const candidate = path.join(cwd, name);
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }

  return null;
}

async function loadConfig(cwd, explicitPath) {
  const configPath = findConfigFile(cwd, explicitPath);
  if (!configPath) {
    return { config: null, configPath: null, configDir: cwd };
  }

  const fileUrl = `${pathToFileURL(configPath).href}?t=${Date.now()}`;
  const mod = await import(fileUrl);
  const config = mod?.default ?? mod ?? {};

  return {
    config,
    configPath,
    configDir: path.dirname(configPath),
  };
}

function extractWrapperArgs(rawArgs) {
  let configPath = null;
  const forwarded = [];

  for (let i = 0; i < rawArgs.length; i++) {
    const arg = rawArgs[i];
    if (arg === "--config" || arg === "-c") {
      const value = rawArgs[i + 1];
      if (!value) {
        throw new Error(`Missing value for option \`${arg}\`.`);
      }
      configPath = value;
      i++;
      continue;
    }
    if (arg.startsWith("--config=")) {
      configPath = arg.slice("--config=".length);
      continue;
    }
    forwarded.push(arg);
  }

  return { configPath, forwarded };
}

function hasFlag(args, names) {
  return args.some((arg) =>
    names.some((name) => arg === name || arg.startsWith(`${name}=`)),
  );
}

function resolveConfiguredPath(configDir, targetPath) {
  if (!targetPath || typeof targetPath !== "string") return null;
  return path.isAbsolute(targetPath)
    ? targetPath
    : path.resolve(configDir, targetPath);
}

async function resolveBinary({ quiet = false } = {}) {
  if (process.env.IKAZUCHI_BIN) {
    const custom = path.resolve(process.env.IKAZUCHI_BIN);
    if (fs.existsSync(custom)) return custom;
  }

  const exeName = process.platform === "win32" ? "ikz.exe" : "ikz";
  const repoRoot = path.resolve(packageRoot, "../..");
  const localCandidates = [
    getInstalledBinaryPath(),
    path.join(repoRoot, "target", "release", exeName),
    path.join(repoRoot, "target", "debug", exeName),
    path.join(repoRoot, "src-tauri", "target", "release", exeName),
    path.join(repoRoot, "src-tauri", "target", "debug", exeName),
  ];

  for (const candidate of localCandidates) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }

  try {
    return await downloadBinaryIfNeeded({ quiet });
  } catch (error) {
    if (!quiet) {
      console.error(
        colorize(`Failed to download Ikazuchi CLI binary: ${error.message}`, ANSI.red),
      );
    }
    return null;
  }
}

function handleInit(cwd, args) {
  const force = args.includes("--force") || args.includes("-f");
  const targetPath = path.join(cwd, "ikazuchi.config.js");

  if (fs.existsSync(targetPath) && !force) {
    console.log(
      `ikazuchi.config.js already exists at ${targetPath}. Use \`npx ikz init --force\` to overwrite.`,
    );
    return 0;
  }

  fs.writeFileSync(targetPath, buildDefaultConfigContent(), "utf8");
  console.log(`Created ${targetPath}`);
  return 0;
}

function printWrapperHelp() {
  console.log(`Ikazuchi CLI v${readPackageVersion()}

USAGE:
  npx ikz <command> [target] [options]

COMMANDS:
  init                  Create ikazuchi.config.js in the current directory
  optimize <target>     Minify HTML, CSS, JS, Vue, Svelte, Astro, JSON files
  simplify <target>     Simplify JavaScript/TypeScript AST patterns
  components <target>   Scan line counts across UI & script files
  history               View or clear saved history entries

TARGET SELECTORS (optimize, simplify, components):
  <folder>::all         Scan folder recursively (all subfolders included)
  <folder>::file        Scan top-level files inside folder only (non-recursive)

OPTIONS:
  -c, --config <file>   Path to custom ikazuchi.config.js
  -o, --output <path>   Override output folder (or report file for components)
  -m, --mode <mode>     preserve_structure | directory | overwrite_source
  --threshold <lines>   Line count threshold for components scanner
  --max-size <mb>       Max readable file size in MB
  --ignore <dirs>       Comma-separated folders to ignore
  --data-dir <dir>      Custom directory for history.json
  --limit <n>           Limit number of history rows shown
  --clear               Clear history entries
  --json                Output machine-readable JSON
  -h, --help            Show help
  -V, --version         Show version`);
}

function buildFinalArgs(command, forwardedArgs, config, configDir) {
  const args = [...forwardedArgs];
  const outputConfig = config?.output ?? {};
  const scannerConfig = config?.scanner ?? {};
  const processingConfig = config?.processing ?? {};

  if (command === "optimize" || command === "simplify") {
    if (!hasFlag(args, ["-m", "--mode"]) && outputConfig.mode) {
      args.push("--mode", String(outputConfig.mode));
    }
    if (!hasFlag(args, ["-o", "--output"]) && outputConfig[command]) {
      args.push(
        "--output",
        resolveConfiguredPath(configDir, outputConfig[command]),
      );
    }
    if (
      !hasFlag(args, ["--max-size"]) &&
      typeof processingConfig.maxFileSizeMb === "number"
    ) {
      args.push("--max-size", String(processingConfig.maxFileSizeMb));
    }
    if (
      !hasFlag(args, ["--ignore"]) &&
      Array.isArray(scannerConfig.ignore) &&
      scannerConfig.ignore.length > 0
    ) {
      args.push("--ignore", scannerConfig.ignore.join(","));
    }
    if (!hasFlag(args, ["--data-dir"]) && config?.historyDir) {
      args.push(
        "--data-dir",
        resolveConfiguredPath(configDir, config.historyDir),
      );
    }
  } else if (command === "components") {
    if (!hasFlag(args, ["-o", "--output"]) && outputConfig.components) {
      args.push(
        "--output",
        resolveConfiguredPath(configDir, outputConfig.components),
      );
    }
    if (
      !hasFlag(args, ["--threshold"]) &&
      typeof scannerConfig.threshold === "number"
    ) {
      args.push("--threshold", String(scannerConfig.threshold));
    }
    if (
      !hasFlag(args, ["--max-size"]) &&
      typeof processingConfig.maxFileSizeMb === "number"
    ) {
      args.push("--max-size", String(processingConfig.maxFileSizeMb));
    }
    if (
      !hasFlag(args, ["--ignore"]) &&
      Array.isArray(scannerConfig.ignore) &&
      scannerConfig.ignore.length > 0
    ) {
      args.push("--ignore", scannerConfig.ignore.join(","));
    }
  } else if (command === "history") {
    if (!hasFlag(args, ["--data-dir"]) && config?.historyDir) {
      args.push(
        "--data-dir",
        resolveConfiguredPath(configDir, config.historyDir),
      );
    }
  }

  return args;
}

async function main() {
  const cwd = process.cwd();
  const { configPath, forwarded } = extractWrapperArgs(process.argv.slice(2));
  const command = forwarded[0];
  const jsonMode = forwarded.includes("--json");

  if (!command || command === "-h" || command === "--help" || command === "help") {
    printBanner(null, "help");
    printWrapperHelp();
    return 0;
  }

  if (command === "-V" || command === "--version" || command === "version") {
    console.log(`ikazuchi ${readPackageVersion()}`);
    return 0;
  }

  if (command === "init") {
    printBanner(null, "init");
    return handleInit(cwd, forwarded.slice(1));
  }

  const { config, configDir } = await loadConfig(cwd, configPath);

  if (!jsonMode) {
    printBanner(config, command);
  }

  const binary = await resolveBinary({ quiet: jsonMode });
  if (!binary) {
    const platformKey = getPlatformKey();
    console.error(
      colorize(
        `Native Ikazuchi binary not found for platform \`${platformKey}\`.`,
        ANSI.red,
      ),
    );
    console.error(
      "Check your internet connection or build locally with `cargo build -p ikazuchi-cli --release`.",
    );
    return 1;
  }

  const finalArgs = buildFinalArgs(command, forwarded, config, configDir);
  const result = spawnSync(binary, finalArgs, {
    stdio: "inherit",
    env: { ...process.env, IKAZUCHI_NO_BANNER: "1" },
  });

  if (result.error) {
    console.error(`Failed to launch Ikazuchi CLI: ${result.error.message}`);
    return 1;
  }

  return result.status ?? 1;
}

main()
  .then((code) => {
    process.exit(code);
  })
  .catch((error) => {
    console.error(`Error: ${error.message}`);
    process.exit(1);
  });
