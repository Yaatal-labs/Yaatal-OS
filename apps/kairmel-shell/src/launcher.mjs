import { wireRetryButton } from "./offline.mjs";

export function workspaceEntries(links) {
  return [
    ["Kairmel", links.kairmel],
    ["Boo Teams", links.comma],
    ["Bocalines (agent builder)", links.bocalines],
    ["Gloop / Boo", links.gloop],
    ["Local box", links.box],
    ["Toolkits", links.toolkits],
  ].filter(([, href]) => href);
}

async function initialize() {
  const links = await window.__TAURI_INTERNALS__.invoke("workspace_links");
  const list = document.querySelector("#workspaces");
  for (const [label, href] of workspaceEntries(links)) {
    const item = document.createElement("li");
    const link = document.createElement("a");
    link.textContent = label;
    link.href = href;
    item.append(link);
    list.append(item);
  }

  if (!/Android/i.test(navigator.userAgent)) {
    const retry = document.querySelector("#retry");
    retry.hidden = false;
    wireRetryButton({
      button: retry,
      kairmelUrl: links.kairmel,
      navigate: (url) => window.location.assign(url),
    });
  }
}

if (typeof document !== "undefined") {
  initialize().catch(() => {
    document.querySelector("#message").textContent = "Les espaces sont indisponibles.";
  });
}
