import { create } from "zustand";
import { toastKind, UNDO_MS, type ToastMessage } from "../components/Toast";

/**
 * The toast lives outside App: showing or hiding it only re-renders the toast,
 * not the whole app (home shelf, library, nav…).
 */
interface ToastState {
  toast: ToastMessage | null;
  show: (message: string, action?: ToastMessage["action"]) => void;
  dismiss: () => void;
}

export const useToastStore = create<ToastState>((set, get) => ({
  toast: null,
  show: (message, action) => {
    const kind = toastKind(message);
    // Errors stay a bit longer: they usually need reading.
    const durationMs = action ? UNDO_MS : kind === "error" ? Math.max(5500, message.length * 60) : Math.min(6000, 2800 + message.length * 25);
    const id = Date.now() + Math.random();
    set({ toast: { id, text: message, kind, durationMs, action } });
    setTimeout(() => {
      if (get().toast?.id === id) set({ toast: null });
    }, durationMs);
  },
  dismiss: () => set({ toast: null }),
}));
