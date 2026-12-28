import { useEffect, useState } from "react";
import type { DownloadOs } from "./seo";

export type Platform = DownloadOs | "mobile";

/** The visitor's platform. Windows is ~90% of downloads, so it is also the prerendered default. */
export function usePlatform(): Platform {
  const [platform, setPlatform] = useState<Platform>("windows");

  useEffect(() => {
    const ua = navigator.userAgent;
    // iPadOS presents itself as a Mac, but no Mac has a touch screen
    const isIpad = /Macintosh/i.test(ua) && navigator.maxTouchPoints > 1;
    if (isIpad || /Android|iPhone|iPad|iPod|Mobile/i.test(ua)) setPlatform("mobile");
    else if (/Mac OS X|Macintosh/i.test(ua)) setPlatform("macos");
    else if (/Linux|X11|CrOS/i.test(ua)) setPlatform("linux");
  }, []);

  return platform;
}
