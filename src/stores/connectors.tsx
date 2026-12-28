import type { ReactNode } from "react";
import type { DownloadProgress } from "../components/TopBar";
import { useDownloadStore } from "./liveStores";

/** Gives the downloads to a component that takes them as props: only what's inside re-renders. */
export function WithDownload({ children }: { children: (download: DownloadProgress | null) => ReactNode }) {
  return <>{children(useDownloadStore((s) => s.download))}</>;
}
