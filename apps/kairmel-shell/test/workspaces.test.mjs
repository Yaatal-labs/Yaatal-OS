import { describe, expect, it } from "vitest";
import { routeSummary } from "../src/box.mjs";
import { renderToolkits } from "../src/toolkits.mjs";
import { workspaceEntries } from "../src/launcher.mjs";

describe("workspace launcher", () => {
  const links = {
    kairmel: "https://kairmel.example/create",
    comma: "https://comma.example/",
    bocalines: "https://bocalines.example/agents",
    gloop: "https://growthlooplab.com/",
    box: "box.html",
    toolkits: "toolkits.html",
  };

  it("uses configured links and opens the bundled Local box and Toolkits pages", () => {
    expect(workspaceEntries(links)).toEqual([
      ["Kairmel", links.kairmel],
      ["Boo Teams", links.comma],
      ["Bocalines (agent builder)", links.bocalines],
      ["Gloop / Boo", links.gloop],
      ["Local box", links.box],
      ["Toolkits", links.toolkits],
    ]);
  });

  it("omits Boo Teams when it is unset", () => {
    expect(workspaceEntries({ ...links, comma: null }).map(([label]) => label))
      .toEqual(["Kairmel", "Bocalines (agent builder)", "Gloop / Boo", "Local box", "Toolkits"]);
  });

  it("omits Bocalines when it is unset", () => {
    expect(workspaceEntries({ ...links, bocalines: null }).map(([label]) => label))
      .toEqual(["Kairmel", "Boo Teams", "Gloop / Boo", "Local box", "Toolkits"]);
  });

  it("omits both optional workspaces when both are unset", () => {
    expect(workspaceEntries({ ...links, comma: null, bocalines: null }).map(([label]) => label))
      .toEqual(["Kairmel", "Gloop / Boo", "Local box", "Toolkits"]);
  });
});

describe("box route status", () => {
  it("keeps model discovery separate from route health", () => {
    expect(routeSummary({ id: "yaatal-brain", listed: true, up: null }))
      .toBe("yaatal-brain (llama.cpp): Health unknown · Listed by /v1/models");
    expect(routeSummary({ id: "ears", listed: false, up: false })).toBe("Ears: Down");
    expect(routeSummary({ id: "mouth", listed: null, up: true })).toBe("Mouth: Up");
  });
});

describe("Toolkits page", () => {
  const gloop = "https://gloop.example:8443/boo";
  const engine = "https://engine.example";

  function pageFixture() {
    const elements = new Map([
      ["#gloop-app", {}],
      ["#gloop-api", {}],
      ["#engine-status", {}],
      ["#sdk-version", { textContent: "SDK target 0.3.0-beta.1" }],
    ]);
    const querySelector = (selector) => elements.get(selector);
    return { querySelector };
  }

  it("renders Gloop links and skips loading the SDK when Engine is unset", async () => {
    const page = pageFixture();
    let loaded = false;
    await renderToolkits(page, { gloop, engine: null }, () => {
      loaded = true;
    });
    expect(page.querySelector("#gloop-app").href).toBe("https://gloop.example:8443/app");
    expect(page.querySelector("#gloop-api").href).toBe("https://gloop.example:8443/api");
    expect(page.querySelector("#engine-status").textContent).toBe("Engine not configured");
    expect(page.querySelector("#sdk-version").textContent).toBe("SDK target 0.3.0-beta.1");
    expect(loaded).toBe(false);
  });

  it.each([
    [true, "Engine reachable"],
    [false, "Engine check unavailable"],
  ])("renders SDK version and reachability when the probe succeeds: %s", async (reachable, status) => {
    const page = pageFixture();
    let clientOptions;
    let searchOptions;
    const createYaatalClient = (options) => {
      clientOptions = options;
      return {
        search: {
          products: async (params) => {
            searchOptions = params;
            if (!reachable) throw new Error("offline");
          },
        },
      };
    };

    await renderToolkits(page, { gloop, engine }, async () => ({
      createYaatalClient,
      sdkVersion: "0.3.0-beta.2",
    }));
    expect(clientOptions).toEqual({ baseUrl: engine });
    expect(searchOptions).toEqual({ q: "toolkits", limit: 1 });
    expect(page.querySelector("#sdk-version").textContent).toBe("SDK 0.3.0-beta.2");
    expect(page.querySelector("#engine-status").textContent).toBe(status);
  });
});

describe("brand", () => {
  it("keeps the shell's built-in domains equal to the one brand source", async () => {
    const { readFile } = await import("node:fs/promises");
    const brand = JSON.parse(await readFile(new URL("../node_modules/@yaatal-labs/client/brand/brand.json", import.meta.url), "utf8"));
    const rust = await readFile(new URL("../src-tauri/src/kairmel.rs", import.meta.url), "utf8");
    expect(rust).toContain(`DEFAULT_KAIRMEL_URL: &str = "https://${brand.domains.site}"`);
    expect(rust).toContain(`DEFAULT_COMMA_URL: &str = "https://${brand.domains.teams}"`);
  });
});
