import { memo, useRef, type ComponentType } from "react";

/**
 * React.memo for components that receive inline callbacks: every function prop
 * is swapped for a stable proxy that calls the latest one, so the component
 * only re-renders when its data props change, and never runs a stale callback.
 */
export function memoStable<P extends object>(Component: ComponentType<P>): ComponentType<P> {
  const Inner = memo(Component) as unknown as ComponentType<P>;
  function Stable(props: P) {
    const latest = useRef(props);
    latest.current = props;
    const proxies = useRef<Record<string, (...args: unknown[]) => unknown>>({});
    const next: Record<string, unknown> = {};
    for (const [key, value] of Object.entries(props)) {
      if (typeof value === "function") {
        proxies.current[key] ??= (...args: unknown[]) =>
          (latest.current as Record<string, (...a: unknown[]) => unknown>)[key](...args);
        next[key] = proxies.current[key];
      } else {
        next[key] = value;
      }
    }
    return <Inner {...(next as P)} />;
  }
  Stable.displayName = `memoStable(${Component.displayName || Component.name || "Component"})`;
  return Stable;
}
