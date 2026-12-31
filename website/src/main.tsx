import { StrictMode } from "react";
import { createRoot, hydrateRoot } from "react-dom/client";
import App from "./App";
import { parseRoutePath } from "./data/seo";
import { loadMessages } from "./i18n";
import { loadPrivacy } from "./privacy";
import "./index.css";

const rootEl = document.getElementById("root")!;
const hasPrerendered =
  rootEl.innerHTML.trim() !== "" &&
  !rootEl.innerHTML.includes("<!--app-html-->");

const route = parseRoutePath(window.location.pathname);

// Hydration needs the same language as the prerendered page, so load it first
void Promise.all([
  loadMessages("locale" in route ? route.locale : "en"),
  route.kind === "privacy" ? loadPrivacy(route.locale) : undefined,
]).then(([messages, privacy]) => {
  const app = (
    <StrictMode>
      <App messages={messages} privacy={privacy} />
    </StrictMode>
  );
  if (hasPrerendered) hydrateRoot(rootEl, app);
  else createRoot(rootEl).render(app);
});
