import { useEffect, useRef } from "react";
import type { ViewMode } from "../types";

/** A page of Kuro: the view, and the game page open over it. */
export interface Place {
  view: ViewMode;
  detailsId: string | null;
}

const MAX_ENTRIES = 50;
const samePlace = (a: Place, b: Place) => a.view === b.view && a.detailsId === b.detailsId;

/** Visited pages with a cursor, like a browser's history. */
export class PlaceHistory {
  private list: Place[];
  private at = 0;

  constructor(start: Place) {
    this.list = [start];
  }

  /** A page was opened: drops what was ahead. The current page again changes nothing. */
  visit(place: Place) {
    if (samePlace(this.list[this.at], place)) return;
    this.list = [...this.list.slice(0, this.at + 1), place].slice(-MAX_ENTRIES);
    this.at = this.list.length - 1;
  }

  /** Moves by one page; null at either end. */
  step(delta: -1 | 1): Place | null {
    const next = this.list[this.at + delta];
    if (!next) return null;
    this.at += delta;
    return next;
  }
}

/**
 * Side buttons of the mouse (and Alt+arrows, the keyboard's back / forward
 * keys) move between the pages of Kuro.
 *
 * `intercept` runs first: returning true means the press was handled (the
 * fullscreen mode has its own steps).
 */
export function useAppHistory(place: Place, restore: (place: Place) => void, intercept: (delta: -1 | 1) => boolean) {
  const history = useRef<PlaceHistory | null>(null);
  history.current ??= new PlaceHistory(place);
  const latest = useRef({ restore, intercept });
  latest.current = { restore, intercept };

  const { view, detailsId } = place;
  useEffect(() => {
    // Changing view closes the game page one render later: only record where it settles.
    const t = window.setTimeout(() => history.current?.visit({ view, detailsId }), 0);
    return () => window.clearTimeout(t);
  }, [view, detailsId]);

  useEffect(() => {
    const go = (delta: -1 | 1) => {
      if (latest.current.intercept(delta)) return;
      const target = history.current?.step(delta);
      if (target) latest.current.restore(target);
    };
    const onMouseUp = (e: MouseEvent) => {
      if (e.button !== 3 && e.button !== 4) return;
      // The web view would navigate its own page.
      e.preventDefault();
      go(e.button === 3 ? -1 : 1);
    };
    const onKeyDown = (e: KeyboardEvent) => {
      const alt = e.altKey && !e.ctrlKey && !e.shiftKey && !e.metaKey;
      if (e.key === "BrowserBack" || (alt && e.key === "ArrowLeft")) {
        e.preventDefault();
        go(-1);
      } else if (e.key === "BrowserForward" || (alt && e.key === "ArrowRight")) {
        e.preventDefault();
        go(1);
      }
    };
    window.addEventListener("mouseup", onMouseUp);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("mouseup", onMouseUp);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, []);
}
