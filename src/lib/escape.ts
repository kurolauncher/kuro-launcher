import { useEffect, useRef } from "react";

/**
 * One Escape press closes one thing: the topmost open layer.
 *
 * Every page, sheet or popover registers what Escape does for it, and only the
 * highest layer runs. Between two of the same layer, the last opened wins.
 */
export const ESCAPE_LAYER = {
  /** A page of the app (library, catalog…): back to Home. */
  page: 0,
  /** A sheet inside a page. */
  sheet: 1,
  /** The game page, over any page. */
  gamePage: 2,
  /** A dialog or an image viewer over the game page. */
  dialog: 3,
  /** Menus and popovers. */
  popover: 4,
  /** The launch screen, over everything. */
  launch: 5,
} as const;

type Layer = (typeof ESCAPE_LAYER)[keyof typeof ESCAPE_LAYER];

interface Entry {
  layer: Layer;
  run: () => void;
}

const entries: Entry[] = [];

const isTextField = (t: EventTarget | null): t is HTMLElement =>
  t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement;

function topmost(): Entry | null {
  let top: Entry | null = null;
  for (const e of entries) if (!top || e.layer >= top.layer) top = e;
  return top;
}

// Sheets, dialogs and menus come before any other listener, so a page below
// never sees the press.
function onCapture(e: KeyboardEvent) {
  if (e.key !== "Escape" || isTextField(e.target)) return;
  const top = topmost();
  if (!top || top.layer === ESCAPE_LAYER.page) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  top.run();
}

// Pages come last: a component of the page that handles Escape itself (clip
// preview, shortcut recorder) stops the event before it gets here.
function onBubble(e: KeyboardEvent) {
  if (e.key !== "Escape") return;
  // In a text field, the first press only leaves the field.
  if (isTextField(e.target)) {
    e.target.blur();
    return;
  }
  const top = topmost();
  if (top?.layer === ESCAPE_LAYER.page) top.run();
}

function add(entry: Entry) {
  if (entries.length === 0) {
    window.addEventListener("keydown", onCapture, true);
    window.addEventListener("keydown", onBubble);
  }
  entries.push(entry);
}

function remove(entry: Entry) {
  const at = entries.indexOf(entry);
  if (at >= 0) entries.splice(at, 1);
  if (entries.length === 0) {
    window.removeEventListener("keydown", onCapture, true);
    window.removeEventListener("keydown", onBubble);
  }
}

/** Runs `onEscape` when Escape is pressed and this is the topmost open layer. */
export function useEscape(layer: Layer, active: boolean, onEscape: () => void) {
  const latest = useRef(onEscape);
  latest.current = onEscape;
  useEffect(() => {
    if (!active) return;
    const entry: Entry = { layer, run: () => latest.current() };
    add(entry);
    return () => remove(entry);
  }, [layer, active]);
}
