import { describe, expect, it } from "vitest";
import { routeSummary } from "../src/box.mjs";
import { renderToolkits } from "../src/toolkits.mjs";
import { lastUsed, liveLine, pickText, workspaceEntries } from "../src/launcher.mjs";

describe("workspace launcher", () => {
  const links = {
    kairmel: "https://kairmel.example/create",
    comma: "https://comma.example/",
    bocalines: "https://bocalines.example/agents",
    gloop: "https://growthlooplab.com/",
    box: "box.html",
    toolkits: "toolkits.html",
  };

  it("uses configured links and opens the bundled Box and Toolkits pages", () => {
    expect(workspaceEntries(links)).toEqual([
      ["Boo", links.gloop],
      ["Build", links.kairmel],
      ["Team", links.comma],
      ["Front Desk agents", links.bocalines],
      ["Box", links.box],
      ["Toolkits", links.toolkits],
    ]);
  });

  it("omits Team when it is unset", () => {
    expect(workspaceEntries({ ...links, comma: null }).map(([label]) => label))
      .toEqual(["Boo", "Build", "Front Desk agents", "Box", "Toolkits"]);
  });

  it("omits Front Desk agents when it is unset", () => {
    expect(workspaceEntries({ ...links, bocalines: null }).map(([label]) => label))
      .toEqual(["Boo", "Build", "Team", "Box", "Toolkits"]);
  });

  it("omits both optional workspaces when both are unset", () => {
    expect(workspaceEntries({ ...links, comma: null, bocalines: null }).map(([label]) => label))
      .toEqual(["Boo", "Build", "Box", "Toolkits"]);
  });
});

describe("Boo Home", () => {
  const entries = [["Boo", "https://growthlooplab.com/app"], ["Build", "https://kairmel.com/"], ["Box", "box.html"], ["Toolkits", "toolkits.html"]];

  it("offers the add-on used last, never Toolkits or one that is gone", () => {
    expect(lastUsed(entries, "Build")).toEqual(["Build", "https://kairmel.com/"]);
    expect(lastUsed(entries, "Toolkits")).toBeNull();
    expect(lastUsed(entries, "Team")).toBeNull();
    expect(lastUsed(entries, null)).toBeNull();
  });

  it("shows no invented counts and reads Box from its status", () => {
    const en = pickText("en-US");
    expect(liveLine("Front Desk agents", en)).toBe("Calls today: coming soon");
    expect(liveLine("Boo", en)).toBe("New orders: coming soon");
    expect(liveLine("Box", en)).toBe("Box: checking…");
    expect(liveLine("Box", en, true)).toBe("Box online");
    expect(liveLine("Box", en, false)).toBe("Box offline");
    expect(liveLine("Build", en)).toBe("");
  });

  it("speaks French to French systems and English otherwise", () => {
    expect(liveLine("Box", pickText("fr-SN"), true)).toBe("Box en ligne");
    expect(liveLine("Box", pickText("wo"), true)).toBe("Box online");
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
