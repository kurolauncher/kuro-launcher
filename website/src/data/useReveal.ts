import { useEffect } from "react";

/**
 * Blocks marked `data-reveal` ease in the first time they scroll into view.
 * Only blocks still below the screen are hidden, and only once JavaScript runs:
 * the prerendered page stays readable without it, and nothing visible flashes.
 * `page` re-arms the blocks when the view changes.
 */
export function useReveal(page: unknown) {
  useEffect(() => {
    if (!("IntersectionObserver" in window)) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const blocks = [...document.querySelectorAll<HTMLElement>("[data-reveal]")];
    const observer = new IntersectionObserver(
      (entries) => {
        entries
          .filter((entry) => entry.isIntersecting)
          .forEach((entry, i) => {
            const block = entry.target as HTMLElement;
            // Blocks arriving together follow each other
            block.style.setProperty("--reveal-delay", `${Math.min(i, 5) * 90}ms`);
            block.dataset.reveal = "in";
            observer.unobserve(block);
          });
      },
      { rootMargin: "0px 0px -8% 0px" }
    );

    for (const block of blocks) {
      const below = block.getBoundingClientRect().top > window.innerHeight;
      block.dataset.reveal = below ? "wait" : "";
      if (below) observer.observe(block);
    }

    return () => {
      observer.disconnect();
      for (const block of blocks) block.dataset.reveal = "";
    };
  }, [page]);
}
