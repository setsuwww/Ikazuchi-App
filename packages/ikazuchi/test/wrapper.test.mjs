import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const packageRoot = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "..",
);

const wrapper = path.join(packageRoot, "bin", "ikz.js");

function run(args, options = {}) {
  return spawnSync(process.execPath, [wrapper, ...args], {
    encoding: "utf8",
    ...options,
  });
}

test("prints help without requiring a native binary", () => {
  const result = run(["--help"]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /Ikazuchi CLI v/);
  assert.match(result.stdout, /COMMANDS:/);
});

test("prints version without requiring a native binary", () => {
  const result = run(["--version"]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /ikazuchi \d+.\d+.\d+/);
});

test("rejects a missing IKAZUCHI_BIN", () => {
  const result = run(["components", "."], {
    env: {
      ...process.env,
      IKAZUCHI_BIN: path.join(os.tmpdir(), "ikz-binary-does-not-exist"),
    },
  });

  assert.equal(result.status, 1);
  assert.match(result.stderr, /IKAZUCHI_BIN points to a missing file/);
});

test("rejects a directory as IKAZUCHI_BIN", () => {
  const result = run(["components", "."], {
    env: {
      ...process.env,
      IKAZUCHI_BIN: os.tmpdir(),
    },
  });

  assert.equal(result.status, 1);
  assert.match(result.stderr, /not an executable file/);
});

test("creates default configuration", () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), "ikz-wrapper-test-"));

  try {
    const result = run(["init"], { cwd });

    assert.equal(result.status, 0);

    const configPath = path.join(cwd, "ikazuchi.config.js");

    assert.equal(fs.existsSync(configPath), true);

    const content = fs.readFileSync(configPath, "utf8");

    assert.match(content, /branding:/);
    assert.match(content, /scanner:/);
    assert.match(content, /historyDir: null/);
  } finally {
    fs.rmSync(cwd, {
      recursive: true,
      force: true,
    });
  }
});

test("does not overwrite existing config without --force", () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), "ikz-wrapper-test-"));

  try {
    const configPath = path.join(cwd, "ikazuchi.config.js");

    fs.writeFileSync(configPath, "original config");

    const result = run(["init"], { cwd });

    assert.equal(result.status, 0);
    assert.equal(fs.readFileSync(configPath, "utf8"), "original config");
  } finally {
    fs.rmSync(cwd, {
      recursive: true,
      force: true,
    });
  }
});

test("reports missing explicit config", () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), "ikz-wrapper-test-"));

  try {
    const result = run(["--config", "missing.config.js", "components", "."], {
      cwd,
      env: {
        ...process.env,
        IKAZUCHI_BIN: path.join(os.tmpdir(), "ikz-binary-does-not-exist"),
      },
    });

    assert.equal(result.status, 1);
    assert.match(result.stderr, /Config file not found/);
  } finally {
    fs.rmSync(cwd, {
      recursive: true,
      force: true,
    });
  }
});
