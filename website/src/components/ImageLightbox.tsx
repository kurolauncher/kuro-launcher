import { useEffect } from "react";
import { X } from "lucide-react";
import { useI18n } from "../i18n";

export interface LightboxImage {
  src: string;
  alt: string;
  caption?: string;
}

interface ImageLightboxProps {
  image: LightboxImage | null;
  onClose: () => void;
}

export function ImageLightbox({ image, onClose }: ImageLightboxProps) {
  const { t } = useI18n();
  useEffect(() => {
    if (!image) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [image, onClose]);

  return (
    <>
      {image && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-8"
          role="dialog"
          aria-modal="true"
          aria-label={image.alt}
        >
          <div
            onClick={onClose}
            className="kuro-fade fixed inset-0 bg-black/85 backdrop-blur-md"
          />

          <div
            className="kuro-pop relative z-10 max-w-6xl w-full flex flex-col items-center gap-3"
          >
            <div className="w-full flex items-center justify-between gap-4 px-1">
              <p className="text-sm font-medium text-zinc-200 truncate">
                {image.caption ?? image.alt}
              </p>
              <button
                type="button"
                onClick={onClose}
                aria-label={t.lightboxClose}
                className="w-9 h-9 rounded-full bg-[#2a2a2a] hover:bg-[#3a3a3a] flex items-center justify-center text-white transition-colors shrink-0"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <img
              src={image.src}
              alt={image.alt}
              className="w-full max-h-[82vh] object-contain rounded-[18px] shadow-[0_32px_90px_rgba(0,0,0,0.8)] bg-black"
            />
          </div>
        </div>
      )}
    </>
  );
}
