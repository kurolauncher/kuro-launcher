import { AnimatePresence, motion } from "framer-motion";
import { AlertCircle, Check, Info } from "./icons";

export type ToastKind = "success" | "error" | "info";

export interface ToastMessage {
  id: number;
  text: string;
  kind: ToastKind;
  durationMs: number;
  /** One button, such as "Undo". */
  action?: { label: string; run: () => void };
}

/** How long an "Undo" stays on screen. */
export const UNDO_MS = 7000;

const ERROR_WORDS = ["erreur", "error", "impossible", "couldn't", "could not", "failed", "échec", "introuvable", "not found", "refus", "rejected", "invalid", "fehler", "błąd", "no se pudo", "fallo"];
const SUCCESS_WORDS = ["saved", "enregistr", "copied", "copié", "added", "ajouté", "updated", "mis à jour", "launched", "lancé", "removed", "supprim", "gespeichert", "guardad", "zapisan", "done", "terminé", "installed", "installé"];

/** Guesses the kind from the text, so existing showToast(text) calls keep working. */
export function toastKind(text: string): ToastKind {
  const t = text.toLowerCase();
  if (ERROR_WORDS.some((w) => t.includes(w))) return "error";
  if (SUCCESS_WORDS.some((w) => t.includes(w))) return "success";
  return "info";
}

/** App notification: a small card at the bottom center with a timer line. */
export function Toast({ toast, onDismiss }: { toast: ToastMessage | null; onDismiss: () => void }) {
  return (
    <div className="fixed inset-x-0 bottom-6 z-[90] flex justify-center pointer-events-none">
      <AnimatePresence mode="popLayout">
        {toast && (
          <motion.div
            key={toast.id}
            role="status"
            onClick={onDismiss}
            initial={{ opacity: 0, y: 16, scale: 0.96 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: 8, scale: 0.98, transition: { duration: 0.15 } }}
            transition={{ type: "spring", stiffness: 420, damping: 32 }}
            className="pointer-events-auto relative overflow-hidden max-w-[min(560px,calc(100vw-32px))] flex items-center gap-3 pl-3 pr-5 py-3 rounded-2xl bg-zinc-900 text-left shadow-[0_20px_50px_rgba(0,0,0,0.6)]"
          >
            <span
              className={`w-7 h-7 rounded-full flex items-center justify-center shrink-0 ${
                toast.kind === "error"
                  ? "bg-red-500/15 text-red-300"
                  : toast.kind === "success"
                    ? "bg-accent text-zinc-950"
                    : "bg-white/10 text-white/80"
              }`}
            >
              {toast.kind === "error" ? (
                <AlertCircle className="w-4 h-4" />
              ) : toast.kind === "success" ? (
                <Check className="w-4 h-4" strokeWidth={2.5} />
              ) : (
                <Info className="w-4 h-4" />
              )}
            </span>
            <span className="text-sm font-medium text-white leading-snug line-clamp-3">{toast.text}</span>
            {toast.action && (
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  toast.action?.run();
                  onDismiss();
                }}
                className="ml-1 -mr-2 h-8 px-3.5 rounded-xl bg-white/10 hover:bg-white/20 text-sm font-semibold text-white shrink-0 transition"
              >
                {toast.action.label}
              </button>
            )}
            {/* Time left */}
            <motion.span
              aria-hidden="true"
              initial={{ scaleX: 1 }}
              animate={{ scaleX: 0 }}
              transition={{ duration: toast.durationMs / 1000, ease: "linear" }}
              style={{ transformOrigin: "left" }}
              className="absolute left-0 bottom-0 h-0.5 w-full bg-white/25"
            />
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
