// Boo Home: the bundled first screen of the Boo app. It lists the add-ons as
// tiles, offers the one used last, and still works with no connection
// because it ships inside the app.

export const LAST_KEY = "boo.lastAddon";

export function workspaceEntries(links) {
  return [
    ["Boo", links.gloop],
    ["Build", links.kairmel],
    ["Team", links.comma],
    ["Front Desk agents", links.bocalines],
    ["Box", links.box],
    ["Toolkits", links.toolkits],
  ].filter(([, href]) => href);
}

const TEXT = {
  fr: {
    offline: "Hors ligne : Box marche toujours sur cet ordinateur.",
    unavailable: "Les add-ons sont indisponibles.",
    continue: (name) => `Continuer dans ${name}`,
    calls: "Appels du jour : bientôt",
    orders: "Nouvelles commandes : bientôt",
    boxChecking: "Box : vérification…",
    boxOn: "Box en ligne",
    boxOff: "Box hors ligne",
  },
  en: {
    offline: "Offline: Box still works on this computer.",
    unavailable: "Add-ons are unavailable.",
    continue: (name) => `Continue in ${name}`,
    calls: "Calls today: coming soon",
    orders: "New orders: coming soon",
    boxChecking: "Box: checking…",
    boxOn: "Box online",
    boxOff: "Box offline",
  },
};

export function pickText(language) {
  return /^fr\b/i.test(language || "") ? TEXT.fr : TEXT.en;
}

/** The live line under a tile. Calls and orders stay "coming soon" until the
 * Home reads the workspace registry and the Engine; no number is invented. */
export function liveLine(label, text, boxUp) {
  if (label === "Front Desk agents") return text.calls;
  if (label === "Boo") return text.orders;
  if (label === "Box") return boxUp === undefined ? text.boxChecking : boxUp ? text.boxOn : text.boxOff;
  return "";
}

/** The add-on to offer first: the one used last, if it is still listed. */
export function lastUsed(entries, stored) {
  return entries.find(([label]) => label === stored && label !== "Toolkits") ?? null;
}

function remember(label) {
  try { localStorage.setItem(LAST_KEY, label); } catch {}
}

function recalled() {
  try { return localStorage.getItem(LAST_KEY); } catch { return null; }
}

async function initialize() {
  const text = pickText(navigator.language);
  const invoke = (command) => window.__TAURI_INTERNALS__.invoke(command);
  const links = await invoke("workspace_links");
  const entries = workspaceEntries(links);
  const list = document.querySelector("#workspaces");
  const lines = new Map();

  for (const [label, href] of entries) {
    if (label === "Toolkits") {
      const toolkits = document.querySelector("#toolkits");
      toolkits.href = href;
      toolkits.hidden = false;
      continue;
    }
    const item = document.createElement("li");
    const link = document.createElement("a");
    link.className = "tile";
    link.href = href;
    link.addEventListener("click", () => remember(label));
    const name = document.createElement("strong");
    name.textContent = label;
    const line = document.createElement("span");
    line.textContent = liveLine(label, text);
    lines.set(label, line);
    link.append(name, line);
    item.append(link);
    list.append(item);
  }

  const last = lastUsed(entries, recalled());
  if (last) {
    const link = document.querySelector("#continue-link");
    link.textContent = text.continue(last[0]);
    link.href = last[1];
    document.querySelector("#continue").hidden = false;
  }

  if (!navigator.onLine) document.querySelector("#message").textContent = text.offline;

  if (lines.has("Box")) {
    invoke("box_status")
      .then((status) => { lines.get("Box").textContent = liveLine("Box", text, Boolean(status.boxResponded)); })
      .catch(() => { lines.get("Box").textContent = liveLine("Box", text, false); });
  }
}

if (typeof document !== "undefined") {
  initialize().catch(() => {
    document.querySelector("#message").textContent = pickText(navigator.language).unavailable;
  });
}
