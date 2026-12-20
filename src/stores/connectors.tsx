import type { ReactNode } from "react";
import type { SteamSocialData } from "../types";
import { useDownloadsStore, useRunningStore, useSocialStore } from "./liveStores";

/**
 * Render-prop bridges from the live stores to components that take the data
 * as props: when the data changes, only what's inside re-renders.
 *
 *   <WithRunning>{(ids) => <HomeShelf runningGameIds={ids} … />}</WithRunning>
 */

export function WithRunning({ children }: { children: (ids: Set<string>) => ReactNode }) {
  return <>{children(useRunningStore((s) => s.ids))}</>;
}

export function WithSocial({ children }: { children: (social: SteamSocialData | null) => ReactNode }) {
  return <>{children(useSocialStore((s) => s.social))}</>;
}

export function WithDownloads({ children }: { children: (active: number) => ReactNode }) {
  return <>{children(useDownloadsStore((s) => s.active))}</>;
}
