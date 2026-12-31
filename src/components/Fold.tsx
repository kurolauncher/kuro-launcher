import type { ReactNode } from "react";
import { ChevronDown, type Icon } from "./icons";

/**
 * A part of the settings that stays folded until it is needed: its title, and
 * in a few words how it is set now. What is inside only exists once unfolded.
 */
export function Fold({
  id,
  icon: FoldIcon,
  title,
  summary,
  open,
  onToggle,
  children,
}: {
  id: string;
  icon: Icon;
  title: string;
  summary?: string;
  open: boolean;
  onToggle: () => void;
  children: ReactNode;
}) {
  return (
    <section id={`fold-${id}`} className="rounded-2xl bg-white/[0.05]">
      <button
        type="button"
        onClick={onToggle}
        aria-expanded={open}
        className="w-full min-h-[68px] px-5 py-3 rounded-2xl flex items-center gap-4 text-left hover:bg-white/[0.04] transition"
      >
        <span className="w-9 h-9 rounded-xl bg-white/[0.08] flex items-center justify-center text-white/80 shrink-0">
          <FoldIcon className="w-[18px] h-[18px]" />
        </span>
        <span className="min-w-0 flex-1">
          <span className="block text-sm font-semibold text-white">{title}</span>
          {summary && <span className="block mt-0.5 text-xs text-white/55 truncate">{summary}</span>}
        </span>
        <ChevronDown className={`w-4 h-4 text-white/50 shrink-0 transition-transform ${open ? "rotate-180" : ""}`} />
      </button>
      {/* The cards inside lose their own background and heading: this is the card. */}
      {open && (
        <div className="px-0 pb-1 [&>.rounded-2xl]:bg-transparent [&>.rounded-2xl>.uppercase:first-child]:hidden">{children}</div>
      )}
    </section>
  );
}
