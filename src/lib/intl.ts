/**
 * Dates and prices as text, with the formatters kept: creating one takes about
 * as long as drawing a whole game card, and lists ask for hundreds.
 */
const dates = new Map<string, Intl.DateTimeFormat>();
const prices = new Map<string, Intl.NumberFormat>();

export function formatDate(date: Date, locale: string, options: Intl.DateTimeFormatOptions): string {
  const key = `${locale}|${JSON.stringify(options)}`;
  let f = dates.get(key);
  if (!f) dates.set(key, (f = new Intl.DateTimeFormat(locale, options)));
  return f.format(date);
}

/** Throws on an unknown currency code, like Intl.NumberFormat. */
export function formatPrice(amount: number, locale: string, currency: string): string {
  const key = `${locale}|${currency}`;
  let f = prices.get(key);
  if (!f) prices.set(key, (f = new Intl.NumberFormat(locale, { style: "currency", currency })));
  return f.format(amount);
}
