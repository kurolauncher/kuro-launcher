import { create } from "zustand";
import type { ReplayStatus } from "../types";

/**
 * Replay status (buffered seconds, encoder, audio…) is polled every few seconds
 * on the Clips page: kept here so only the views showing it re-render.
 */
const INITIAL: ReplayStatus = {
  active: false,
  encoder: "",
  ffmpeg_available: true,
  replay_duration: 30,
  fps: 60,
  clip_hotkey: "F9",
  screenshot_hotkey: "F8",
  bookmark_hotkey: "F10",
  buffered_secs: 0,
  audio_active: false,
  mic_active: false,
  audio_device: "",
  audio_missing: false,
  clips_enabled: true,
  manual: false,
  active_game: null,
  last_error: null,
  last_event: null,
};

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

interface ReplayState {
  status: ReplayStatus;
  /** A new status, or an update from the current one; unchanged data keeps the old object. */
  set: (next: ReplayStatus | ((prev: ReplayStatus) => ReplayStatus)) => void;
}

export const useReplayStore = create<ReplayState>((set, get) => ({
  status: INITIAL,
  set: (next) => {
    const prev = get().status;
    const value = typeof next === "function" ? next(prev) : next;
    if (!same(prev, value)) set({ status: value });
  },
}));
