import { useEffect, useId, useRef, useState } from "react";

const HEX = "M12 2.5L21 8.2V15.8L12 21.5L3 15.8V8.2Z";
const ARROW = "M12 6.8L16.8 14.8H13.4L12 12.1L10.6 14.8H7.2Z";
// Two waves of 6 units, repeated: shifting by 12 loops without a jump.
const WAVE = `M-24 0${"q3 -1.5 6 0t6 0".repeat(6)}V40H-24z`;

const EMPTY_Y = 22;
const FULL_Y = 0.6;

interface KuroLoaderProps {
  /** True once the app is ready: the logo fills up, then the screen goes away. */
  done: boolean;
  /** Real progress from 0 to 1. Without it, the level rises on its own and waits near 90 %. */
  progress?: number;
  message?: string;
  /** Kuro's "reduced motion" setting. The system setting is followed too. */
  reducedMotion?: boolean;
}

interface LiquidLogoProps {
  done: boolean;
  progress?: number;
  reducedMotion?: boolean;
  /** Without `progress`: the level is at 57 % after this many milliseconds. */
  pace?: number;
  /** Called once, when the logo is full. */
  onFull?: () => void;
  className?: string;
}

/** The Kuro logo filling up like a liquid. */
export function LiquidLogo({ done, progress, reducedMotion = false, pace = 1800, onFull, className = "" }: LiquidLogoProps) {
  const clipId = useId();
  const wave = useRef<SVGPathElement>(null);
  // Read at each frame: a setting that arrives while loading must not restart the filling.
  const latest = useRef({ done, progress, reducedMotion, pace, onFull });
  latest.current = { done, progress, reducedMotion, pace, onFull };

  useEffect(() => {
    const systemStill = window.matchMedia("(prefers-reduced-motion: reduce)");
    const start = performance.now();
    let last = start;
    let level = 0;
    let frame = 0;

    const tick = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      const { done, progress, reducedMotion, pace } = latest.current;
      const estimate = 0.9 * (1 - Math.exp(-(now - start) / pace));
      const target = done ? 1 : Math.min(1, Math.max(0, progress ?? estimate));
      // Never goes back down, and catches up quickly at the end.
      level = Math.max(level, level + (target - level) * (1 - Math.exp(-dt * (done ? 12 : 6))));

      const x = reducedMotion || systemStill.matches ? 0 : (((now - start) / 1500) * 12) % 12;
      const y = EMPTY_Y + (FULL_Y - EMPTY_Y) * level;
      wave.current?.setAttribute("transform", `translate(${x} ${y})`);

      if (done && level > 0.995) latest.current.onFull?.();
      else frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, []);

  return (
    <svg
      viewBox="0 0 24 24"
      aria-hidden="true"
      className={`overflow-visible pointer-events-none ${className}`}
    >
      <clipPath id={clipId}>
        <path ref={wave} d={WAVE} transform={`translate(0 ${EMPTY_Y})`} />
      </clipPath>
      {/* Empty logo */}
      <g opacity="0.28">
        <path d={HEX} fill="none" stroke="currentColor" strokeWidth="1" strokeLinejoin="round" />
        <path d={ARROW} fill="currentColor" />
        <circle cx="12" cy="17.2" r="1.15" fill="currentColor" />
      </g>
      {/* Full logo, seen only below the wave */}
      <g clipPath={`url(#${clipId})`}>
        <path d={HEX} fill="currentColor" stroke="currentColor" strokeWidth="1" strokeLinejoin="round" />
        <path d={ARROW} className="fill-zinc-950" />
        <circle cx="12" cy="17.2" r="1.15" className="fill-zinc-950" />
      </g>
    </svg>
  );
}

/** Startup screen: the Kuro logo fills up, then the screen goes away. */
export function KuroLoader({ done, progress, message, reducedMotion = false }: KuroLoaderProps) {
  const [phase, setPhase] = useState<"loading" | "leaving" | "gone">("loading");

  useEffect(() => {
    if (phase !== "leaving") return;
    const timer = window.setTimeout(() => setPhase("gone"), 420);
    return () => window.clearTimeout(timer);
  }, [phase]);

  if (phase === "gone") return null;
  const leaving = phase === "leaving";

  return (
    <div
      data-tauri-drag-region
      role="status"
      aria-label={message || "Kuro"}
      className={`fixed inset-0 z-[120] bg-zinc-950 flex items-center justify-center text-white select-none transition-opacity duration-[400ms] ${
        leaving ? "opacity-0 pointer-events-none" : "opacity-100"
      }`}
    >
      <LiquidLogo
        done={done}
        progress={progress}
        reducedMotion={reducedMotion}
        onFull={() => setPhase("leaving")}
        className={`w-40 h-40 transition-transform duration-[400ms] ease-in ${leaving && !reducedMotion ? "scale-[1.8]" : ""}`}
      />
      {message && (
        <span className="absolute inset-x-0 bottom-[9vh] text-center text-sm font-medium text-white/60 pointer-events-none">
          {message}
        </span>
      )}
    </div>
  );
}
