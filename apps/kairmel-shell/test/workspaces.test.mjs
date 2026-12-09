import { describe, expect, it } from "vitest";
import { routeSummary } from "../src/box.mjs";
import { workspaceEntries } from "../src/launcher.mjs";

describe("workspace launcher", () => {
  const links = {
    kairmel: "https://kairmel.example/create",
    comma: "https://comma.example/",
    bocalines: "https://bocalines.example/agents",
    gloop: "https://growthlooplab.com/",
    box: "box.html",
  };

  it("uses the configured links and opens Local box on its bundled status page", () => {
    expect(workspaceEntries(links)).toEqual([
      ["Kairmel", links.kairmel],
      ["Comma", links.comma],
      ["Bocalines (agent builder)", links.bocalines],
      ["Gloop / Boo", links.gloop],
      ["Local box", links.box],
    ]);
  });

  it("omits Comma when it is unset", () => {
    expect(workspaceEntries({ ...links, comma: null }).map(([label]) => label))
      .toEqual(["Kairmel", "Bocalines (agent builder)", "Gloop / Boo", "Local box"]);
  });

  it("omits Bocalines when it is unset", () => {
    expect(workspaceEntries({ ...links, bocalines: null }).map(([label]) => label))
      .toEqual(["Kairmel", "Comma", "Gloop / Boo", "Local box"]);
  });

  it("omits both optional workspaces when both are unset", () => {
    expect(workspaceEntries({ ...links, comma: null, bocalines: null }).map(([label]) => label))
      .toEqual(["Kairmel", "Gloop / Boo", "Local box"]);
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
