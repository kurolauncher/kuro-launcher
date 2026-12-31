import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, type PadKind } from "./tauri";

/** Buttons by position, like the backend reads them: "south" is A, ✕ or B depending on the pad. */
export type PadButtonId = "south" | "east" | "west" | "north" | "l1" | "r1" | "start";

const LABELS: Record<PadKind, Record<PadButtonId, string>> = {
  xbox: { south: "A", east: "B", west: "X", north: "Y", l1: "LB", r1: "RB", start: "Menu" },
  playstation: { south: "✕", east: "○", west: "□", north: "△", l1: "L1", r1: "R1", start: "Options" },
  nintendo: { south: "B", east: "A", west: "Y", north: "X", l1: "L", r1: "R", start: "+" },
};

/** What is printed on the button, for texts. */
export function padLabel(kind: PadKind, button: PadButtonId): string {
  return LABELS[kind][button];
}

/** The pad used last, or null when none is connected. */
export function usePadKind(): PadKind | null {
  const [kind, setKind] = useState<PadKind | null>(null);
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void api.getGamepadKind().then((k) => !disposed && setKind(k)).catch(() => {});
    void listen<PadKind | null>("gamepad-kind", ({ payload }) => setKind(payload)).then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
  return kind;
}

/** PlayStation shapes are drawn: fonts render ✕ ○ □ △ in different sizes. */
const SHAPES: Partial<Record<PadButtonId, React.ReactNode>> = {
  south: <path d="M7.5 7.5l9 9m0-9l-9 9" />,
  east: <circle cx="12" cy="12" r="5" />,
  west: <rect x="7.4" y="7.4" width="9.2" height="9.2" />,
  north: <path d="M12 6.6l5.4 9.3H6.6z" />,
};

export function PadButton({ kind, button }: { kind: PadKind; button: PadButtonId }) {
  const shape = kind === "playstation" ? SHAPES[button] : undefined;
  const label = padLabel(kind, button);
  return shape ? (
    <span role="img" aria-label={label} className="inline-flex w-7 h-7 rounded-full bg-white/15 items-center justify-center">
      <svg viewBox="0 0 24 24" className="w-6 h-6" fill="none" stroke="currentColor" strokeWidth={1.9} strokeLinejoin="round" strokeLinecap="round">
        {shape}
      </svg>
    </span>
  ) : (
    <span
      className={`inline-flex h-7 items-center justify-center bg-white/15 font-bold leading-none ${
        label.length > 1 ? "px-2 rounded-lg text-[11px]" : "w-7 rounded-full text-[13px]"
      }`}
    >
      {label}
    </span>
  );
}

/** "✕ Select   ○ Back": what the buttons do right now. */
export function PadHints({ kind, hints }: { kind: PadKind; hints: { buttons: PadButtonId[]; label: string }[] }) {
  return (
    <div className="flex flex-wrap items-center gap-x-6 gap-y-2 text-sm font-medium text-white/85">
      {hints.map((h) => (
        <span key={h.buttons.join()} className="inline-flex items-center gap-2">
          {h.buttons.map((b) => (
            <PadButton key={b} kind={kind} button={b} />
          ))}
          <span>{h.label}</span>
        </span>
      ))}
    </div>
  );
}
