import type { PaletteConfig } from "../data/kuroData";
import type { PrivacyText } from "../privacy";
import { MarkdownRenderer } from "./MarkdownRenderer";

export function PrivacyPage({ text, palette }: { text: PrivacyText; palette: PaletteConfig }) {
  return (
    <main className="kuro-rise w-full max-w-[780px] mx-auto px-5 sm:px-8 pt-10 sm:pt-14 pb-16">
      <h1
        className="font-semibold text-[32px] sm:text-[46px] leading-[1.04] tracking-[-0.045em] text-[#f5f5f5]"
        style={{ textWrap: "balance" }}
      >
        {text.title}
      </h1>
      <p className="mt-4 mb-10 text-[14px] text-[#a6a6a6]">{text.updated}</p>
      <div className="[overflow-wrap:anywhere]">
        <MarkdownRenderer content={text.markdown} palette={palette} />
      </div>
    </main>
  );
}
