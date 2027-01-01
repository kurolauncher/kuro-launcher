import { useSyncExternalStore } from "react";
import { createPortal } from "react-dom";
import { AnimatePresence, motion } from "framer-motion";
import { useI18n } from "../lib/i18n";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";

interface ConfirmRequest {
  title: string;
  text: string;
  /** Label of the button that goes ahead: say what it does, not "OK". */
  action: string;
  /** Red button: something is lost. */
  danger?: boolean;
  /** Label of the other button (default: "Cancel"). */
  decline?: string;
  /** A real question: both answers look the same, and closing is no answer. */
  choice?: boolean;
}

interface Pending extends ConfirmRequest {
  askedAt: number;
  resolve: (ok: boolean | null) => void;
}

let pending: Pending | null = null;
const listeners = new Set<() => void>();
const set = (next: Pending | null) => {
  pending = next;
  listeners.forEach((l) => l());
};

/** Asks before doing something that can't be undone. False when cancelled. */
export function askConfirm(request: ConfirmRequest): Promise<boolean> {
  return ask(request).then((ok) => ok === true);
}

/** Yes, no, or null when closed without an answer. */
export function askChoice(request: ConfirmRequest & { decline: string }): Promise<boolean | null> {
  return ask({ ...request, choice: true });
}

function ask(request: ConfirmRequest): Promise<boolean | null> {
  pending?.resolve(null);
  return new Promise((resolve) => set({ ...request, resolve, askedAt: performance.now() }));
}

/** Something is already being asked. */
export const isAsking = () => pending !== null;

/** A question comes up by itself: a click meant for what was there is no answer. */
const TOO_SOON_MS = 700;

const answer = (ok: boolean | null) => {
  if (pending?.choice && performance.now() - pending.askedAt < TOO_SOON_MS) return;
  pending?.resolve(ok);
  set(null);
};

/** Mounted once, in App. */
export function ConfirmHost() {
  const { pick } = useI18n();
  const request = useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => pending
  );
  useEscape(ESCAPE_LAYER.dialog, request !== null, () => answer(null));

  return createPortal(
    <AnimatePresence>
      {request && (
        <motion.div
          data-pad-scope
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.15 }}
          onClick={() => answer(null)}
          className="fixed inset-0 z-[110] bg-black/70 flex items-center justify-center p-8 text-white select-none"
        >
          <motion.div
            role="alertdialog"
            aria-modal="true"
            aria-label={request.title}
            initial={{ scale: 0.96, y: 8 }}
            animate={{ scale: 1, y: 0 }}
            exit={{ scale: 0.98 }}
            transition={{ duration: 0.18, ease: [0.22, 1, 0.36, 1] }}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-md rounded-3xl bg-zinc-900 p-6 shadow-[0_32px_80px_rgba(0,0,0,0.8)]"
          >
            <h2 className="text-lg font-bold">{request.title}</h2>
            <p className="mt-2 text-sm text-white/65 leading-relaxed whitespace-pre-line">{request.text}</p>
            <div className="mt-6 flex justify-end gap-2">
              <button
                type="button"
                onClick={() => answer(false)}
                className={
                  request.choice
                    ? "h-10 px-5 rounded-xl bg-white hover:bg-zinc-200 text-zinc-950 text-sm font-bold transition"
                    : "h-10 px-5 rounded-xl bg-white/[0.08] hover:bg-white/[0.14] text-sm font-semibold transition"
                }
              >
                {request.decline ?? pick("Annuler", "Cancel", "Cancelar", "Abbrechen", "Anuluj")}
              </button>
              <button
                type="button"
                autoFocus={!request.choice}
                data-pad-default={request.choice ? undefined : true}
                onClick={() => answer(true)}
                className={`h-10 px-5 rounded-xl text-sm font-bold transition ${
                  request.danger ? "bg-red-500 hover:bg-red-400 text-white" : "bg-white hover:bg-zinc-200 text-zinc-950"
                }`}
              >
                {request.action}
              </button>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>,
    document.body
  );
}
