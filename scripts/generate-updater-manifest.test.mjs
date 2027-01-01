import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { buildUpdaterManifest } from "./generate-updater-manifest.mjs";

function withTempAssets(files, run) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "ikazuchi-updater-test-"));
  try {
    for (const [name, content] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), content, "utf8");
    }
    return run(dir);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

test("builds manifest for all 4 signed platforms and prefers NSIS on Windows", () => {
  const files = {
    "Ikazuchi_aarch64.app.tar.gz": "bin",
    "Ikazuchi_aarch64.app.tar.gz.sig": "sig-mac-arm64\n",
    "Ikazuchi_x64.app.tar.gz": "bin",
    "Ikazuchi_x64.app.tar.gz.sig": "sig-mac-x64",
    "Ikazuchi_0.1.1_x64-setup.exe": "bin",
    "Ikazuchi_0.1.1_x64-setup.exe.sig": "sig-win-nsis",
    "Ikazuchi_0.1.1_x64_en-US.msi": "bin",
    "Ikazuchi_0.1.1_x64_en-US.msi.sig": "sig-win-msi",
    "Ikazuchi_0.1.1_amd64.AppImage": "bin",
    "Ikazuchi_0.1.1_amd64.AppImage.sig": "sig-linux-appimage",
  };

  withTempAssets(files, (dir) => {
    const manifest = buildUpdaterManifest({
      dir,
      repo: "setsuwww/Ikazuchi-App",
      tag: "desktop-v0.1.1",
      version: "0.1.1",
      notes: "Bug fixes",
      pubDate: "2027-01-01T00:00:00.000Z",
    });

    assert.equal(manifest.version, "0.1.1");
    assert.equal(manifest.notes, "Bug fixes");
    assert.equal(manifest.pub_date, "2027-01-01T00:00:00.000Z");
    assert.equal(manifest.platforms["darwin-aarch64"].signature, "sig-mac-arm64");
    assert.equal(manifest.platforms["darwin-x86_64"].signature, "sig-mac-x64");
    assert.equal(manifest.platforms["windows-x86_64"].signature, "sig-win-nsis");
    assert.match(
      manifest.platforms["windows-x86_64"].url,
      /\/releases\/download\/desktop-v0\.1\.1\/Ikazuchi_0\.1\.1_x64-setup\.exe$/,
    );
    assert.equal(manifest.platforms["linux-x86_64"].signature, "sig-linux-appimage");
  });
});

test("rejects release when a required platform signature is missing", () => {
  const files = {
    "Ikazuchi_aarch64.app.tar.gz": "bin",
    "Ikazuchi_aarch64.app.tar.gz.sig": "sig-mac-arm64",
    "Ikazuchi_x64.app.tar.gz": "bin",
    "Ikazuchi_x64.app.tar.gz.sig": "sig-mac-x64",
    "Ikazuchi_0.1.1_x64-setup.exe": "bin",
    "Ikazuchi_0.1.1_x64-setup.exe.sig": "sig-win-nsis",
    "Ikazuchi_0.1.1_amd64.AppImage": "bin",
  };

  withTempAssets(files, (dir) => {
    assert.throws(
      () =>
        buildUpdaterManifest({
          dir,
          repo: "setsuwww/Ikazuchi-App",
          tag: "desktop-v0.1.1",
          version: "0.1.1",
        }),
      /linux-x86_64/,
    );
  });
});

test("rejects empty signature files", () => {
  const files = {
    "Ikazuchi_aarch64.app.tar.gz": "bin",
    "Ikazuchi_aarch64.app.tar.gz.sig": "   \n",
    "Ikazuchi_x64.app.tar.gz": "bin",
    "Ikazuchi_x64.app.tar.gz.sig": "sig-mac-x64",
    "Ikazuchi_0.1.1_x64-setup.exe": "bin",
    "Ikazuchi_0.1.1_x64-setup.exe.sig": "sig-win-nsis",
    "Ikazuchi_0.1.1_amd64.AppImage": "bin",
    "Ikazuchi_0.1.1_amd64.AppImage.sig": "sig-linux-appimage",
  };

  withTempAssets(files, (dir) => {
    assert.throws(
      () =>
        buildUpdaterManifest({
          dir,
          repo: "setsuwww/Ikazuchi-App",
          tag: "desktop-v0.1.1",
          version: "0.1.1",
        }),
      /empty|darwin-aarch64/i,
    );
  });
});
