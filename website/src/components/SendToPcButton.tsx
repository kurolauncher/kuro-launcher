import { useState } from "react";
import { Check, Send } from "lucide-react";
import { absoluteUrl } from "../data/seo";
import { useI18n } from "../i18n";

type ClarityWindow = Window & { clarity?: (method: "event", name: string) => void };

/** Kuro can't run on a phone: share the link (or copy it) so it can be opened on the PC. */
export function SendToPcButton({ className }: { className: string }) {
  const { locale, t } = useI18n();
  const [copied, setCopied] = useState(false);

  const send = async () => {
    (window as ClarityWindow).clarity?.("event", "send_to_pc");
    const url = absoluteUrl(`${locale === "en" ? "" : `${locale}/`}?utm_source=send-to-pc`);
    if (navigator.share) {
      // Rejects when the visitor closes the share sheet
      await navigator.share({ title: "Kuro Launcher for PC", url }).catch(() => {});
      return;
    }
    try {
      await navigator.clipboard.writeText(url);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2500);
    } catch {
      // Clipboard blocked: nothing else to offer
    }
  };

  return (
    <button type="button" onClick={send} className={className}>
      {copied ? <Check className="w-[18px] h-[18px]" /> : <Send className="w-[18px] h-[18px]" />}
      <span aria-live="polite">{copied ? t.sendToPc.copied : t.sendToPc.send}</span>
    </button>
  );
}
