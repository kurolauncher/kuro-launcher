import type { Locale } from "../i18n/locales";

export interface PrivacyText {
  seoTitle: string;
  seoDescription: string;
  title: string;
  updated: string;
  markdown: string;
}

/** Separate chunks: only the privacy page downloads its text. */
const LOADERS: Record<Locale, () => Promise<PrivacyText>> = {
  en: async () => (await import("./en")).privacy,
  fr: async () => (await import("./fr")).privacy,
  de: async () => (await import("./de")).privacy,
  es: async () => (await import("./es")).privacy,
};

export function loadPrivacy(locale: Locale): Promise<PrivacyText> {
  return LOADERS[locale]();
}
