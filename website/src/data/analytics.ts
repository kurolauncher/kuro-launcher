/**
 * Microsoft Clarity (heatmaps, scroll depth, session replays; project "Kuro Launcher").
 * In Europe it loads only once the visitor accepts. Keep src/privacy/ in step.
 */
const CLARITY_ID = "zt25womnj2";
const STORAGE_KEY = "kuro-analytics";
/** Ask again after six months, whatever the answer was. */
const CHOICE_LIFETIME = 182 * 86_400_000;
const OPEN_EVENT = "kuro-analytics-choices";

/** EEA, its territories with their own country code, French territories, UK and Switzerland. */
const CONSENT_COUNTRIES = new Set(
  (
    "AT BE BG HR CY CZ DK EE FI FR DE GR HU IE IT LV LT LU MT NL PL PT RO SK SI ES SE IS LI NO " +
    "AX GF GP MQ RE YT MF BL PM NC PF WF GB GG JE IM GI CH"
  ).split(" ")
);

export type Choice = "granted" | "denied";
type Clarity = ((...args: unknown[]) => void) & { q?: unknown[] };
type AnalyticsWindow = Window & { clarity?: Clarity };
const win = () => window as AnalyticsWindow;

function savedChoice(): Choice | null {
  try {
    const { choice, at } = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null") ?? {};
    const valid = (choice === "granted" || choice === "denied") && Date.now() - at < CHOICE_LIFETIME;
    return valid ? choice : null;
  } catch {
    return null;
  }
}

/** Unknown country (GitHub Pages mirror, blocked request): ask, to be safe. */
async function needsConsent(): Promise<boolean> {
  try {
    const res = await fetch("/cdn-cgi/trace");
    const country = res.ok ? /^loc=([A-Z]{2})$/m.exec(await res.text())?.[1] : undefined;
    return !country || CONSENT_COUNTRIES.has(country);
  } catch {
    return true;
  }
}

function loadClarity() {
  if (win().clarity) return;
  const queue: unknown[] = [];
  win().clarity = Object.assign((...args: unknown[]) => void queue.push(args), { q: queue });
  const script = document.createElement("script");
  script.async = true;
  script.src = `https://www.clarity.ms/tag/${CLARITY_ID}`;
  document.head.appendChild(script);
}

function sendConsent(analytics: Choice) {
  win().clarity?.("consentv2", { ad_Storage: "denied", analytics_Storage: analytics });
}

export function trackEvent(name: string) {
  win().clarity?.("event", name);
}

/** Loads Clarity when allowed. Resolves to true when the visitor has to be asked. */
export async function startAnalytics(): Promise<boolean> {
  // After the page has loaded, so it never competes with the first render
  if (document.readyState !== "complete") {
    await new Promise((resolve) => window.addEventListener("load", resolve, { once: true }));
  }
  const choice = savedChoice();
  if (choice === "denied") return false;
  if (choice === "granted") {
    loadClarity();
    sendConsent("granted");
    return false;
  }
  // The browser already says no
  if ((navigator as Navigator & { globalPrivacyControl?: boolean }).globalPrivacyControl) return false;
  if (await needsConsent()) return true;
  loadClarity();
  return false;
}

export function chooseAnalytics(choice: Choice) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ choice, at: Date.now() }));
  } catch {
    // Storage blocked: the choice lasts for this visit
  }
  if (choice === "granted") {
    loadClarity();
    sendConsent("granted");
  } else if (win().clarity) {
    // Already recording: drop its cookies, then reload without it
    sendConsent("denied");
    for (const name of ["_clck", "_clsk"]) {
      for (const domain of ["", `; domain=.${location.hostname}`]) {
        document.cookie = `${name}=; max-age=0; path=/${domain}`;
      }
    }
    location.reload();
  }
}

/** Reopens the banner, from the footer. */
export function openAnalyticsChoices() {
  window.dispatchEvent(new Event(OPEN_EVENT));
}

export function onOpenAnalyticsChoices(open: () => void): () => void {
  window.addEventListener(OPEN_EVENT, open);
  return () => window.removeEventListener(OPEN_EVENT, open);
}
