import { createContext, useContext } from "react";
import { getHomeHref, getPrivacyHref } from "../data/seo";
import { en, type Messages } from "./en";
import type { Locale } from "./locales";

export type { Messages } from "./en";

/** Other languages are separate chunks, so each visitor only downloads their own. */
const LOADERS: Record<Locale, () => Promise<Messages>> = {
  en: async () => en,
  fr: async () => (await import("./fr")).fr,
  de: async () => (await import("./de")).de,
  es: async () => (await import("./es")).es,
};

export function loadMessages(locale: Locale): Promise<Messages> {
  return LOADERS[locale]();
}

export interface I18n {
  locale: Locale;
  t: Messages;
  /** On the privacy page, language links stay on that page. */
  onPrivacyPage?: boolean;
}

export const I18nContext = createContext<I18n>({ locale: "en", t: en });

export function useI18n() {
  const { locale, t, onPrivacyPage } = useContext(I18nContext);
  return {
    locale,
    t,
    homeHref: (hash?: string) => getHomeHref(hash, locale),
    languageHref: (l: Locale) => (onPrivacyPage ? getPrivacyHref(l) : getHomeHref(undefined, l)),
  };
}
