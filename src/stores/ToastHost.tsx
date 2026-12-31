import { Toast } from "../components/Toast";
import { useToastStore } from "./toastStore";

/** Renders the current toast; the only component that re-renders for it. */
export function ToastHost() {
  const toast = useToastStore((s) => s.toast);
  const dismiss = useToastStore((s) => s.dismiss);
  return <Toast toast={toast} onDismiss={dismiss} />;
}
