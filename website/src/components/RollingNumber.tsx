import type { CSSProperties } from "react";

/**
 * A number whose digits roll into place like an odometer: on first paint (plain
 * CSS, no JavaScript needed), then again whenever the value changes.
 */
export function RollingNumber({ value, locale, delay = 0 }: { value: number; locale: string; delay?: number }) {
  const text = value.toLocaleString(locale);
  return (
    <>
      <span className="sr-only">{text}</span>
      <span aria-hidden="true" className="kuro-roll">
        {[...text].map((char, i) => {
          // Counted from the right, so units stay units when the number gets longer
          const key = text.length - i;
          if (!/\d/.test(char)) return <span key={key}>{char}</span>;
          const style = { "--digit": Number(char), "--delay": `${delay + i * 70}ms` } as CSSProperties;
          return (
            <span key={key} className="kuro-roll-digit" style={style}>
              <span className="kuro-roll-reel" />
            </span>
          );
        })}
      </span>
    </>
  );
}
