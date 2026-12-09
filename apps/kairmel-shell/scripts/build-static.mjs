// Generates `dist/`: the tiny bundle of local, first-party assets the Tauri
// window falls back to when Kairmel is unreachable. There is no framework
// here on purpose - this is the whole frontend build.
import { mkdir, readFile, writeFile, copyFile, rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");
const srcDir = path.join(root, "src");
const distDir = path.join(root, "dist");

const DEFAULT_KAIRMEL_URL = "https://kairmel.com";

function kairmelUrl() {
  const raw = process.env.KAIRMEL_URL?.trim() || DEFAULT_KAIRMEL_URL;
  // Validated for real on the Rust side (see src-tauri/src/kairmel.rs); this
  // build script only needs it well-formed enough to embed in the page.
  return new URL(raw).toString();
}

async function buildToolkits() {
  const engine = process.env.ENGINE_URL;
  const sdkBundle = path.join(distDir, "engine-sdk.mjs");
  let connectSource = "";
  if (engine === undefined) {
    await rm(sdkBundle, { force: true });
  } else {
    const origin = new URL(engine).origin;
    // The Rust configuration validates the URL before use. Restrict the
    // serialized origin here as well, since it becomes a CSP source.
    if (!/^https?:\/\/[a-z0-9.:[\]-]+$/i.test(origin)) {
      throw new Error("ENGINE_URL must have a valid HTTP(S) origin");
    }
    connectSource = ` ${origin}`;
    const { version } = JSON.parse(await readFile(
      path.join(root, "node_modules", "@yaatal-labs", "client", "package.json"), "utf8",
    ));
    const { build } = await import("esbuild");
    await build({
      stdin: {
        contents: `export { createYaatalClient } from "@yaatal-labs/client";
export const sdkVersion = ${JSON.stringify(version)};`,
        resolveDir: root,
      },
      bundle: true,
      platform: "browser",
      format: "esm",
      outfile: sdkBundle,
    });
  }

  const template = await readFile(path.join(srcDir, "toolkits.template.html"), "utf8");
  await writeFile(
    path.join(distDir, "toolkits.html"),
    template.replace("__ENGINE_CONNECT_SOURCE__", connectSource),
  );
}

async function main() {
  await mkdir(distDir, { recursive: true });

  const url = kairmelUrl();
  const origin = new URL(url).origin;

  const template = await readFile(path.join(srcDir, "offline.template.html"), "utf8");
  const page = template.replaceAll("__KAIRMEL_ORIGIN__", origin);

  await writeFile(path.join(distDir, "offline.html"), page, "utf8");
  await buildToolkits();
  for (const file of [
    "offline.mjs", "launcher.mjs", "box.html", "box.mjs", "toolkits.mjs", "workspace.css",
  ]) {
    await copyFile(path.join(srcDir, file), path.join(distDir, file));
  }
  // One brand source for Kairmel, this shell and Gloop: @yaatal-labs/client/brand.css.
  await copyFile(path.join(root, "node_modules", "@yaatal-labs", "client", "brand", "brand.css"), path.join(distDir, "brand.css"));
}

main().catch((error) => {
  console.error("[kairmel-shell] build-static failed:", error);
  process.exitCode = 1;
});
