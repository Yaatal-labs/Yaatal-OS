const names = {
  "yaatal-brain": "yaatal-brain (llama.cpp)",
  "mimo-9b": "mimo-9b (SGLang)",
  ears: "Ears",
  mouth: "Mouth",
};

export function routeSummary({ id, up, listed }) {
  const state = up === true ? "Up" : up === false ? "Down" : "Health unknown";
  const availability = listed === true ? " · Listed by /v1/models" : "";
  return `${names[id]}: ${state}${availability}`;
}

if (typeof document !== "undefined") {
  const invoke = (command) => window.__TAURI_INTERNALS__.invoke(command);
  const endpoints = document.querySelector("#endpoints");
  const routes = document.querySelector("#routes");
  const refresh = document.querySelector("#refresh");
  async function update() {
    refresh.disabled = true;
    endpoints.textContent = "Checking box…";
    routes.replaceChildren();
    try {
      const status = await invoke("box_status");
      const result = (responded) => responded ? "OK" : "Unavailable";
      endpoints.textContent = `/v1/box: ${result(status.boxResponded)} · /v1/models: ${result(status.modelsResponded)}`;
      for (const route of status.routes) {
        const item = document.createElement("li");
        item.textContent = routeSummary(route);
        routes.append(item);
      }
    } catch {
      endpoints.textContent = "Box status unavailable.";
    } finally {
      refresh.disabled = false;
    }
  }

  invoke("workspace_links").then(({ box }) => {
    const link = document.querySelector("#open-box");
    link.href = box;
    link.hidden = false;
  }).catch(() => {});
  refresh.addEventListener("click", update);
  update();
}
