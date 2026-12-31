import { create } from "zustand";
import type { DownloadProgress } from "../components/TopBar";

/**
 * Downloads, checked every few seconds while one runs. Kept out of App so the
 * percentage only re-renders the button showing it, not the whole app.
 */
interface DownloadState {
  /** Null when nothing is downloading. */
  download: DownloadProgress | null;
  set: (next: DownloadProgress | null) => void;
}

export const useDownloadStore = create<DownloadState>((set, get) => ({
  download: null,
  set: (next) => {
    const prev = get().download;
    if (prev?.count !== next?.count || prev?.percent !== next?.percent) set({ download: next });
  },
}));
