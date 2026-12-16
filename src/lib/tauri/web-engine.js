import {
  emitEvent,
  getPathExtension,
  getPathFileName,
  getVirtualFile,
  normalizePath,
  registerVirtualFile,
} from "./runtime.js";

const activeBatchCancellations = new Map();

function byteLength(text) {
  return new TextEncoder().encode(text).length;
}

function minifyJson(content) {
  const parsed = JSON.parse(content);
  return JSON.stringify(parsed);
}

function minifyCss(content) {
  let out = "";
  let i = 0;
  const len = content.length;

  while (i < len) {
    const ch = content[i];
    const next = content[i + 1];

    if (ch === "/" && next === "*") {
      i += 2;
      while (i < len && !(content[i] === "*" && content[i + 1] === "/")) {
        i++;
      }
      i += 2;
      continue;
    }

    if (ch === '"' || ch === "'") {
      const quote = ch;
      out += ch;
      i++;
      while (i < len) {
        if (content[i] === "\\" && i + 1 < len) {
          out += content[i] + content[i + 1];
          i += 2;
          continue;
        }
        out += content[i];
        if (content[i] === quote) {
          i++;
          break;
        }
        i++;
      }
      continue;
    }

    if (/\s/.test(ch)) {
      while (i < len && /\s/.test(content[i])) {
        i++;
      }
      const prev = out[out.length - 1] || "";
      const upcoming = content[i] || "";
      if (
        prev &&
        upcoming &&
        !/[{};:,>~+()]/.test(prev) &&
        !/[{};:,>~+()]/.test(upcoming)
      ) {
        out += " ";
      }
      continue;
    }

    out += ch;
    i++;
  }

  return out.replace(/;}/g, "}").trim();
}

function minifyJsLike(content) {
  let out = "";
  let i = 0;
  const len = content.length;
  let lastNonWs = "";

  const isIdentChar = (c) => /[a-zA-Z0-9_$]/.test(c);

  while (i < len) {
    const ch = content[i];
    const next = content[i + 1];

    // String or template literal
    if (ch === '"' || ch === "'" || ch === "`") {
      const quote = ch;
      out += ch;
      i++;
      while (i < len) {
        if (content[i] === "\\" && i + 1 < len) {
          out += content[i] + content[i + 1];
          i += 2;
          continue;
        }
        out += content[i];
        if (content[i] === quote) {
          lastNonWs = quote;
          i++;
          break;
        }
        i++;
      }
      continue;
    }

    // Line comment
    if (ch === "/" && next === "/") {
      i += 2;
      while (i < len && content[i] !== "\n") {
        i++;
      }
      continue;
    }

    // Block comment
    if (ch === "/" && next === "*") {
      i += 2;
      while (i < len && !(content[i] === "*" && content[i + 1] === "/")) {
        i++;
      }
      i += 2;
      continue;
    }

    // Regex literal heuristic
    if (
      ch === "/" &&
      (!lastNonWs || "(=[!:&|?,;{}\n".includes(lastNonWs))
    ) {
      out += ch;
      i++;
      let inClass = false;
      while (i < len) {
        if (content[i] === "\\" && i + 1 < len) {
          out += content[i] + content[i + 1];
          i += 2;
          continue;
        }
        if (content[i] === "[") inClass = true;
        if (content[i] === "]") inClass = false;
        out += content[i];
        if (content[i] === "/" && !inClass) {
          i++;
          while (i < len && /[a-z]/i.test(content[i])) {
            out += content[i];
            i++;
          }
          break;
        }
        if (content[i] === "\n") break;
        i++;
      }
      lastNonWs = "/";
      continue;
    }

    // Whitespace
    if (/\s/.test(ch)) {
      let hasNewline = false;
      while (i < len && /\s/.test(content[i])) {
        if (content[i] === "\n" || content[i] === "\r") {
          hasNewline = true;
        }
        i++;
      }

      const prev = out[out.length - 1] || "";
      const upcoming = content[i] || "";

      if (!prev || !upcoming) continue;

      if (
        (isIdentChar(prev) && isIdentChar(upcoming)) ||
        (prev === "+" && upcoming === "+") ||
        (prev === "-" && upcoming === "-")
      ) {
        out += " ";
      } else if (
        hasNewline &&
        /[a-zA-Z0-9_$)\]}"'`]/.test(prev) &&
        /[a-zA-Z0-9_$([\]{}"'`!]/.test(upcoming) &&
        !["return", "throw", "case", "export", "import", "const", "let", "var"].some(
          (kw) => out.endsWith(kw),
        )
      ) {
        // Keep a single newline where ASI might apply
        out += "\n";
      } else if (
        prev === "return" ||
        (isIdentChar(prev) && !/[;{}()[\],:.?=+\-*/<>!&|^~%]/.test(upcoming))
      ) {
        out += " ";
      }
      continue;
    }

    out += ch;
    lastNonWs = ch;
    i++;
  }

  return out.trim();
}

function minifyHtml(content) {
  let result = content.replace(/<!--[\s\S]*?-->/g, "");

  result = result.replace(
    /<style([^>]*)>([\s\S]*?)<\/style>/gi,
    (_, attrs, css) => `<style${attrs}>${minifyCss(css)}</style>`,
  );

  result = result.replace(
    /<script([^>]*)>([\s\S]*?)<\/script>/gi,
    (_, attrs, js) => `<script${attrs}>${minifyJsLike(js)}</script>`,
  );

  result = result
    .replace(/>\s+</g, "><")
    .replace(/\s{2,}/g, " ")
    .trim();

  return result;
}

function minifySfc(content) {
  let result = content.replace(/<!--[\s\S]*?-->/g, "");

  result = result.replace(
    /<style([^>]*)>([\s\S]*?)<\/style>/gi,
    (_, attrs, css) => `<style${attrs}>${minifyCss(css)}</style>`,
  );

  result = result.replace(
    /<script([^>]*)>([\s\S]*?)<\/script>/gi,
    (_, attrs, js) => `<script${attrs}>${minifyJsLike(js)}</script>`,
  );

  result = result.replace(
    /<template([^>]*)>([\s\S]*?)<\/template>/gi,
    (_, attrs, html) =>
      `<template${attrs}>${html
        .replace(/>\s+</g, "><")
        .replace(/\s{2,}/g, " ")
        .trim()}</template>`,
  );

  return result.trim();
}

function minifyAstro(content) {
  const frontmatterMatch = content.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/);
  if (frontmatterMatch) {
    const code = minifyJsLike(frontmatterMatch[1]);
    const rest = minifyHtml(content.slice(frontmatterMatch[0].length));
    return `---\n${code}\n---\n${rest}`.trim();
  }
  return minifyHtml(content);
}

export function optimizeContent(content, extension) {
  const ext = String(extension || "").toLowerCase().replace(/^\./, "");
  let output;

  switch (ext) {
    case "html":
    case "htm":
      output = minifyHtml(content);
      break;
    case "css":
      output = minifyCss(content);
      break;
    case "json":
      output = minifyJson(content);
      break;
    case "js":
    case "mjs":
    case "cjs":
    case "ts":
    case "tsx":
    case "jsx":
      output = minifyJsLike(content);
      break;
    case "vue":
    case "svelte":
      output = minifySfc(content);
      break;
    case "astro":
      output = minifyAstro(content);
      break;
    default:
      throw new Error(`Optimization is not available for .${ext} yet.`);
  }

  const original_size = byteLength(content);
  const optimized_size = byteLength(output);
  const saved_bytes = Math.max(0, original_size - optimized_size);
  const saved_percentage =
    original_size === 0 ? 0 : (saved_bytes / original_size) * 100;

  return {
    output,
    original_size,
    optimized_size,
    saved_bytes,
    saved_percentage,
    format: ext,
  };
}

export function simplifyContent(code, extension) {
  if (typeof code !== "string" || !code.trim()) {
    throw new Error("Source code cannot be empty.");
  }

  const ext = String(extension || "").toLowerCase().replace(/^\./, "");
  const allowed = new Set(["js", "mjs", "cjs", "jsx", "ts", "tsx"]);
  if (!allowed.has(ext)) {
    throw new Error(`Unsupported source type: .${ext}`);
  }

  let output = code;
  const transformations = [];

  // 1. Remove double negation in if conditions: if (!!expr) -> if (expr)
  const doubleNegRegex = /\bif\s*\(\s*!!\s*([a-zA-Z0-9_$.[\]()]+)\s*\)/g;
  if (doubleNegRegex.test(output)) {
    output = output.replace(doubleNegRegex, "if ($1)");
    transformations.push("Removed redundant double negation in if condition");
  }

  // 2. Simplify boolean return branches
  const boolBranchTrueFirst =
    /\bif\s*\(([^()\n]+)\)\s*\{\s*return\s+true\s*;?\s*\}\s*else\s*\{\s*return\s+false\s*;?\s*\}/g;
  if (boolBranchTrueFirst.test(output)) {
    output = output.replace(boolBranchTrueFirst, "return !!($1);");
    transformations.push("Simplified boolean return branches");
  }

  const boolBranchFalseFirst =
    /\bif\s*\(([^()\n]+)\)\s*\{\s*return\s+false\s*;?\s*\}\s*else\s*\{\s*return\s+true\s*;?\s*\}/g;
  if (boolBranchFalseFirst.test(output)) {
    output = output.replace(boolBranchFalseFirst, "return !($1);");
    transformations.push("Simplified boolean return branches");
  }

  // 3. Simplify boolean conditional expressions: cond ? true : false
  const ternaryTrue = /([a-zA-Z0-9_$.[\]()]+)\s*\?\s*true\s*:\s*false/g;
  if (ternaryTrue.test(output)) {
    output = output.replace(ternaryTrue, "!!($1)");
    transformations.push("Simplified boolean conditional expression");
  }

  const ternaryFalse = /([a-zA-Z0-9_$.[\]()]+)\s*\?\s*false\s*:\s*true/g;
  if (ternaryFalse.test(output)) {
    output = output.replace(ternaryFalse, "!($1)");
    transformations.push("Simplified boolean conditional expression");
  }

  // 4. Simplify literal-left logical expressions
  const trueAnd = /\btrue\s*&&\s*([a-zA-Z0-9_$.[\]()]+)/g;
  if (trueAnd.test(output)) {
    output = output.replace(trueAnd, "($1)");
    transformations.push("Simplified redundant boolean logical expression");
  }

  const falseOr = /\bfalse\s*\|\|\s*([a-zA-Z0-9_$.[\]()]+)/g;
  if (falseOr.test(output)) {
    output = output.replace(falseOr, "($1)");
    transformations.push("Simplified redundant boolean logical expression");
  }

  // 5. Convert simple immutable let declarations to const when identifier is never reassigned
  output = output.replace(
    /^([ \t]*)let\s+([a-zA-Z_$][a-zA-Z0-9_$]*)\s*=\s*([^;\n]+);/gm,
    (match, indent, ident, rhs) => {
      const assignPattern = new RegExp(
        `(?:\\b${ident}\\s*(?:[+\\-*/%&|^]?=(?!=)|\\+\\+|--)|(?:\\+\\+|--)\\s*\\b${ident}\\b)`,
        "g",
      );
      const matches = output.match(assignPattern) || [];
      // Only 1 occurrence means the declaration itself
      if (matches.length <= 1) {
        transformations.push("Changed immutable let declaration to const");
        return `${indent}const ${ident} = ${rhs};`;
      }
      return match;
    },
  );

  const originalSize = byteLength(code);
  const simplifiedSize = byteLength(output);

  return {
    success: true,
    originalCode: code,
    simplifiedCode: output,
    originalSize,
    simplifiedSize,
    savedBytes: originalSize - simplifiedSize,
    transformations,
  };
}

function buildOutputPath(sourcePath, outputDir, sourceRoot, outputMode) {
  if (outputMode === "overwrite_source") {
    return sourcePath;
  }

  const normalizedOut = normalizePath(outputDir || "/workspace/output");
  const fileName = getPathFileName(sourcePath);

  if (outputMode === "preserve_structure" && sourceRoot) {
    const normalizedRoot = normalizePath(sourceRoot);
    const normalizedSource = normalizePath(sourcePath);
    const relative = normalizedSource.startsWith(`${normalizedRoot}/`)
      ? normalizedSource.slice(normalizedRoot.length + 1)
      : fileName;
    return normalizePath(`${normalizedOut}/${relative}`);
  }

  return normalizePath(`${normalizedOut}/${fileName}`);
}

async function runBatchPipeline({
  batchId,
  paths,
  outputDir,
  sourceRoot,
  outputMode = "directory",
  maxSizeMb = 50,
  progressEvent,
  operation,
  processFile,
}) {
  if (!batchId || !String(batchId).trim()) {
    throw new Error("Batch ID cannot be empty.");
  }

  if (!Array.isArray(paths) || paths.length === 0) {
    throw new Error("At least one source file must be selected.");
  }

  const cancellation = { cancelled: false };
  activeBatchCancellations.set(batchId, cancellation);

  const results = [];
  let succeeded = 0;
  let failed = 0;
  let cancelled = 0;
  const maxBytes = maxSizeMb * 1024 * 1024;

  try {
    for (let index = 0; index < paths.length; index++) {
      const sourcePath = paths[index];
      let item;

      if (cancellation.cancelled) {
        cancelled += 1;
        item = {
          sourcePath,
          outputPath: null,
          status: "cancelled",
          format: null,
          originalSize: null,
          optimizedSize: null,
          savedBytes: null,
          savedPercentage: null,
          error: null,
        };
      } else {
        try {
          const entry = getVirtualFile(sourcePath);
          if (!entry) {
            throw new Error("Source file not found in workspace.");
          }
          if (entry.size > maxBytes) {
            throw new Error(`File exceeds the maximum size of ${maxSizeMb} MB.`);
          }

          const ext = getPathExtension(sourcePath);
          const processed = processFile(entry.content, ext);
          const outputPath = buildOutputPath(
            sourcePath,
            outputDir,
            sourceRoot,
            outputMode,
          );

          registerVirtualFile(outputPath, processed.output);

          if (operation) {
            addHistoryWeb({
              operation,
              before: {
                namaFile: getPathFileName(sourcePath),
                lokasiFile: sourcePath,
                extensi: ext,
                ukuranFile: processed.originalSize,
              },
              after: {
                nama: getPathFileName(outputPath),
                lokasi: outputPath,
                ukuran: processed.optimizedSize,
              },
            });
          }

          succeeded += 1;
          item = {
            sourcePath,
            outputPath,
            status: "success",
            format: processed.format,
            originalSize: processed.originalSize,
            optimizedSize: processed.optimizedSize,
            savedBytes: processed.savedBytes,
            savedPercentage: processed.savedPercentage,
            error: null,
          };
        } catch (error) {
          failed += 1;
          item = {
            sourcePath,
            outputPath: null,
            status: "failed",
            format: null,
            originalSize: null,
            optimizedSize: null,
            savedBytes: null,
            savedPercentage: null,
            error: error instanceof Error ? error.message : String(error),
          };
        }
      }

      results.push(item);

      emitEvent(progressEvent, {
        batchId,
        total: paths.length,
        completed: index + 1,
        succeeded,
        failed,
        cancelled,
        sourcePath: item.sourcePath,
        status: item.status,
        outputPath: item.outputPath,
        error: item.error,
      });

      await new Promise((resolve) => setTimeout(resolve, 15));
    }

    return {
      totalFiles: results.length,
      succeeded,
      failed,
      cancelled,
      results,
    };
  } finally {
    activeBatchCancellations.delete(batchId);
  }
}

const HISTORY_STORAGE_KEY = "ikazuchi.history.v1";
const MAX_HISTORY_ITEMS = 500;
let historyMemoryFallback = [];
let historySeq = 1;

function readHistoryStorage() {
  try {
    if (typeof window !== "undefined" && window.localStorage) {
      const raw = window.localStorage.getItem(HISTORY_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) return parsed;
      }
    }
  } catch {
    // Ignore storage access errors
  }

  return [...historyMemoryFallback];
}

function writeHistoryStorage(entries) {
  const trimmed = entries.slice(0, MAX_HISTORY_ITEMS);
  historyMemoryFallback = trimmed;

  try {
    if (typeof window !== "undefined" && window.localStorage) {
      window.localStorage.setItem(HISTORY_STORAGE_KEY, JSON.stringify(trimmed));
    }
  } catch {
    // Ignore storage access errors
  }

  return trimmed;
}

export function getHistoryWeb() {
  return readHistoryStorage();
}

export function addHistoryWeb(payload) {
  const now = new Date();
  const timestampMs = now.getTime();
  const pad = (n) => String(n).padStart(2, "0");
  const tanggal = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
  const jam = now.getHours();
  const menit = now.getMinutes();
  const detik = now.getSeconds();
  const waktu = `${pad(jam)}:${pad(menit)}:${pad(detik)}`;

  const beforeSize = Number(payload?.before?.ukuranFile ?? 0);
  const afterSize = Number(payload?.after?.ukuran ?? 0);
  const savedBytes = beforeSize - afterSize;
  const savedPercentage =
    beforeSize > 0 ? (savedBytes / beforeSize) * 100 : 0;

  const entry = {
    id: `his-${timestampMs}-${historySeq++}`,
    operation: payload?.operation || "optimize",
    before: {
      namaFile: payload?.before?.namaFile || "",
      lokasiFile: payload?.before?.lokasiFile || "",
      extensi: String(payload?.before?.extensi || "").toLowerCase(),
      ukuranFile: beforeSize,
    },
    after: {
      nama: payload?.after?.nama || "",
      lokasi: payload?.after?.lokasi || "",
      ukuran: afterSize,
    },
    savedBytes,
    savedPercentage,
    waktu: {
      timestampMs,
      tanggal,
      waktu,
      jam,
      menit,
      detik,
    },
  };

  const entries = readHistoryStorage();
  entries.unshift(entry);
  writeHistoryStorage(entries);
  return entry;
}

export function deleteHistoryItemWeb(id) {
  const entries = readHistoryStorage().filter((item) => item.id !== id);
  writeHistoryStorage(entries);
}

export function clearHistoryWeb() {
  writeHistoryStorage([]);
}

export async function runBatchOptimizationWeb(options) {
  return await runBatchPipeline({
    ...options,
    operation: "optimize",
    progressEvent: "batch-optimization-progress",
    processFile: (content, ext) => {
      const res = optimizeContent(content, ext);
      return {
        format: res.format,
        output: res.output,
        originalSize: res.original_size,
        optimizedSize: res.optimized_size,
        savedBytes: res.saved_bytes,
        savedPercentage: res.saved_percentage,
      };
    },
  });
}

export async function runBatchSimplificationWeb(options) {
  return await runBatchPipeline({
    ...options,
    operation: "simplify",
    progressEvent: "batch-simplification-progress",
    processFile: (content, ext) => {
      const res = simplifyContent(content, ext);
      const savedBytes = Math.max(0, res.savedBytes);
      const savedPercentage =
        res.originalSize === 0 ? 0 : (savedBytes / res.originalSize) * 100;
      return {
        format: ext,
        output: res.simplifiedCode,
        originalSize: res.originalSize,
        optimizedSize: res.simplifiedSize,
        savedBytes,
        savedPercentage,
      };
    },
  });
}

export function cancelBatchWeb(batchId) {
  const state = activeBatchCancellations.get(batchId);
  if (state) {
    state.cancelled = true;
  }
}
