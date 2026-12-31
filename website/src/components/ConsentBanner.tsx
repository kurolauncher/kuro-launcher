import { useEffect, useRef, useState } from "react";
import {
  chooseAnalytics,
  onOpenAnalyticsChoices,
  openAnalyticsChoices,
  startAnalytics,
  trackEvent,
  type Choice,
} from "../data/analytics";
import { getPrivacyHref } from "../data/seo";
import { useI18n } from "../i18n";

/** Asks European visitors before Microsoft Clarity loads. Refusing is as easy as accepting. */
export function ConsentBanner() {
  const { locale, t } = useI18n();
  const [open, setOpen] = useState<"asked" | "reopened" | null>(null);
  const ref = useRef<HTMLElement | null>(null);

  useEffect(() => {
    let active = true;
    void startAnalytics().then((ask) => {
      if (ask && active) setOpen((current) => current ?? "asked");
    });
    const stopListening = onOpenAnalyticsChoices(() => setOpen("reopened"));
    // Tag every installer click so Clarity can filter sessions that downloaded
    const onClick = (e: MouseEvent) => {
      const link = (e.target as Element | null)?.closest?.('a[href*="/download/"]');
      if (link) trackEvent(`download_${link.getAttribute("href")!.split("/download/")[1]}`);
    };
    document.addEventListener("click", onClick, true);
    return () => {
      active = false;
      stopListening();
      document.removeEventListener("click", onClick, true);
    };
  }, []);

  // Only when the visitor asked for it: the first display must not steal the focus
  useEffect(() => {
    if (open === "reopened") ref.current?.focus();
  }, [open]);

  if (!open) return null;

  const choose = (choice: Choice) => {
    setOpen(null);
    chooseAnalytics(choice);
  };

  return (
    <aside
      ref={ref}
      tabIndex={-1}
      aria-labelledby="consent-title"
      className="kuro-fade fixed z-40 left-3 right-3 bottom-3 sm:left-6 sm:right-auto sm:bottom-6 sm:w-[380px] lg:inset-x-0 lg:bottom-3 lg:mx-auto lg:w-[960px] lg:flex lg:items-center lg:gap-8 rounded-[22px] bg-[#2e2e2e] p-4 lg:py-3 lg:px-5 shadow-[0_18px_48px_rgba(0,0,0,0.5)] outline-none"
    >
      <div className="lg:flex-1">
        <p id="consent-title" className="text-[15px] font-semibold text-[#f5f5f5]">
          {t.consent.title}
        </p>
        <p className="mt-1.5 lg:mt-0.5 text-[13px] leading-[1.5] text-[#d4d4d4]">
          {t.consent.text}{" "}
          <a
            href={getPrivacyHref(locale)}
            className="text-white underline decoration-white/40 underline-offset-[3px] hover:decoration-white"
          >
            {t.footer.privacy}
          </a>
        </p>
      </div>
      <div className="mt-3.5 lg:mt-0 grid grid-cols-2 gap-2 lg:w-[250px] lg:shrink-0">
        {(["denied", "granted"] as const).map((choice) => (
          <button
            key={choice}
            type="button"
            onClick={() => choose(choice)}
            className="kuro-press min-h-[42px] rounded-full bg-[#454545] px-4 text-[14px] font-semibold text-white hover:bg-[#525252]"
          >
            {choice === "denied" ? t.consent.refuse : t.consent.accept}
          </button>
        ))}
      </div>
    </aside>
  );
}

/** Footer links: the privacy policy, and a way to change one's mind. */
export function PrivacyLinks({ current }: { current?: boolean }) {
  const { locale, t } = useI18n();
  const link = "text-left text-[#b4b4b4] hover:text-white transition-colors";
  return (
    <div className="flex flex-wrap gap-x-6 gap-y-3">
      <a href={getPrivacyHref(locale)} aria-current={current ? "page" : undefined} className={link}>
        {t.footer.privacy}
      </a>
      <button type="button" onClick={openAnalyticsChoices} className={link}>
        {t.consent.change}
      </button>
    </div>
  );
}
