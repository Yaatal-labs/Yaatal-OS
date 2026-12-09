export async function renderToolkits(page, { gloop, engine }, loadSdk) {
  page.querySelector("#gloop-app").href = new URL("/app", gloop).href;
  page.querySelector("#gloop-api").href = new URL("/api", gloop).href;

  const status = page.querySelector("#engine-status");
  if (!engine) {
    status.textContent = "Engine not configured";
    return;
  }

  status.textContent = "Checking Engine…";
  try {
    const { createYaatalClient, sdkVersion } = await loadSdk();
    page.querySelector("#sdk-version").textContent = `SDK ${sdkVersion}`;
    const client = createYaatalClient({ baseUrl: engine });
    await client.search.products({ q: "toolkits", limit: 1 });
    status.textContent = "Engine reachable";
  } catch {
    status.textContent = "Engine check unavailable";
  }
}

if (typeof document !== "undefined") {
  window.__TAURI_INTERNALS__.invoke("workspace_links")
    .then((links) => renderToolkits(document, links, () => import("./engine-sdk.mjs")))
    .catch(() => {
      document.querySelector("#engine-status").textContent = "Toolkit configuration unavailable";
    });
}
