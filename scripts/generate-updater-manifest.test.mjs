import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { buildUpdaterManifest } from "./generate-updater-manifest.mjs";

function withTempAssets(files, run) {
  const dir = fs.mkdtempSync(
    path.join(os.tmpdir(), "ikazuchi-updater-test-"),
  );

  try {
    for (const [name, content] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), content, "utf8");
    }

    return run(dir);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

function validAssets() {
  return {
    "Ikazuchi_aarch64.app.tar.gz": "mac-arm",
    "Ikazuchi_aarch64.app.tar.gz.sig": "sig-mac-arm",
    "Ikazuchi_x86_64.app.tar.gz": "mac-intel",
    "Ikazuchi_x86_64.app.tar.gz.sig": "sig-mac-intel",
    "Ikazuchi_0.1.1_x64-setup.exe": "windows-nsis",
    "Ikazuchi_0.1.1_x64-setup.exe.sig": "sig-windows-nsis",
    "Ikazuchi_0.1.1_x64_en-US.msi": "windows-msi",
    "Ikazuchi_0.1.1_x64_en-US.msi.sig": "sig-windows-msi",
    "Ikazuchi_0.1.1_amd64.AppImage": "linux",
    "Ikazuchi_0.1.1_amd64.AppImage.sig": "sig-linux",
  };
}

function createManifest(dir) {
  return buildUpdaterManifest({
    dir,
    repo: "setsuwww/Ikazuchi-App",
    tag: "desktop-v0.1.1",
    version: "0.1.1",
    notes: "Bug fixes",
    pubDate: "2027-01-01T00:00:00.000Z",
  });
}

test("builds a manifest for all four signed platforms", () => {
  withTempAssets(validAssets(), (dir) => {
    const manifest = createManifest(dir);

    assert.equal(manifest.version, "0.1.1");
    assert.equal(manifest.notes, "Bug fixes");
    assert.equal(manifest.pub_date, "2027-01-01T00:00:00.000Z");

    assert.equal(
      manifest.platforms["darwin-aarch64"].signature,
      "sig-mac-arm",
    );

    assert.equal(
      manifest.platforms["darwin-x86_64"].signature,
      "sig-mac-intel",
    );

    assert.equal(
      manifest.platforms["windows-x86_64"].signature,
      "sig-windows-nsis",
    );

    assert.equal(
      manifest.platforms["linux-x86_64"].signature,
      "sig-linux",
    );

    assert.match(
      manifest.platforms["windows-x86_64"].url,
      /Ikazuchi_0\.1\.1_x64-setup\.exe$/,
    );
  });
});

test("prefers NSIS over MSI on Windows", () => {
  withTempAssets(validAssets(), (dir) => {
    const manifest = createManifest(dir);

    assert.match(
      manifest.platforms["windows-x86_64"].url,
      /-setup\.exe$/,
    );
  });
});

test("falls back to MSI when no signed NSIS artifact exists", () => {
  const files = validAssets();

  delete files["Ikazuchi_0.1.1_x64-setup.exe"];
  delete files["Ikazuchi_0.1.1_x64-setup.exe.sig"];

  withTempAssets(files, (dir) => {
    const manifest = createManifest(dir);

    assert.match(
      manifest.platforms["windows-x86_64"].url,
      /\.msi$/,
    );

    assert.equal(
      manifest.platforms["windows-x86_64"].signature,
      "sig-windows-msi",
    );
  });
});

test("rejects a missing platform artifact", () => {
  const files = validAssets();

  delete files["Ikazuchi_0.1.1_amd64.AppImage"];
  delete files["Ikazuchi_0.1.1_amd64.AppImage.sig"];

  withTempAssets(files, (dir) => {
    assert.throws(
      () => createManifest(dir),
      /linux-x86_64 AppImage/,
    );
  });
});

test("rejects a missing signature", () => {
  const files = validAssets();

  delete files["Ikazuchi_aarch64.app.tar.gz.sig"];

  withTempAssets(files, (dir) => {
    assert.throws(
      () => createManifest(dir),
      /darwin-aarch64/,
    );
  });
});

test("rejects an empty signature", () => {
  const files = validAssets();

  files["Ikazuchi_aarch64.app.tar.gz.sig"] = "  \n";

  withTempAssets(files, (dir) => {
    assert.throws(
      () => createManifest(dir),
      /Signature file is empty/,
    );
  });
});

test("rejects ambiguous ARM64 artifacts", () => {
  const files = validAssets();

  files["Another_aarch64.app.tar.gz"] = "another";
  files["Another_aarch64.app.tar.gz.sig"] = "another-signature";

  withTempAssets(files, (dir) => {
    assert.throws(
      () => createManifest(dir),
      /Ambiguous updater artifacts for darwin-aarch64/,
    );
  });
});

test("rejects ambiguous Linux AppImage artifacts", () => {
  const files = validAssets();

  files["Another_amd64.AppImage"] = "another";
  files["Another_amd64.AppImage.sig"] = "another-signature";

  withTempAssets(files, (dir) => {
    assert.throws(
      () => createManifest(dir),
      /Ambiguous updater artifacts for linux-x86_64 AppImage/,
    );
  });
});

test("rejects a generic macOS artifact without architecture", () => {
  const files = validAssets();

  delete files["Ikazuchi_aarch64.app.tar.gz"];
  delete files["Ikazuchi_aarch64.app.tar.gz.sig"];

  files["Ikazuchi.app.tar.gz"] = "generic";
  files["Ikazuchi.app.tar.gz.sig"] = "generic-signature";

  withTempAssets(files, (dir) => {
    assert.throws(
      () => createManifest(dir),
      /darwin-aarch64/,
    );
  });
});

test("rejects a missing assets directory", () => {
  assert.throws(
    () =>
      buildUpdaterManifest({
        dir: "/tmp/ikazuchi-directory-that-does-not-exist",
        repo: "setsuwww/Ikazuchi-App",
        tag: "desktop-v0.1.1",
        version: "0.1.1",
      }),
    /Assets directory does not exist/,
  );
});

test("rejects an invalid repository slug", () => {
  withTempAssets(validAssets(), (dir) => {
    assert.throws(
      () =>
        buildUpdaterManifest({
          dir,
          repo: "invalid-repository",
          tag: "desktop-v0.1.1",
          version: "0.1.1",
        }),
      /Invalid repository slug/,
    );
  });
});
