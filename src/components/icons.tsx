import { forwardRef, useId, type ForwardRefExoticComponent, type ReactNode, type RefAttributes, type SVGProps } from "react";

/**
 * Kuro's own icons: solid, rounded glyphs on a 24 px grid.
 *
 * - `solid`: filled shapes. `holes` are strokes or shapes cut out of them, so the
 *   icon works on any background.
 * - `line`: thick round strokes, for signs with no inside (arrows, check, cross).
 * - `toggle`: an outline that fills up with a `fill-*` class (star, heart…).
 */
export type IconProps = SVGProps<SVGSVGElement>;
export type Icon = ForwardRefExoticComponent<IconProps & RefAttributes<SVGSVGElement>>;

const BASE = { xmlns: "http://www.w3.org/2000/svg", width: 24, height: 24, viewBox: "0 0 24 24", "aria-hidden": true } as const;
const ROUND = { strokeLinecap: "round", strokeLinejoin: "round" } as const;

function solid(name: string, shape: ReactNode, holes?: ReactNode, holeWidth = 2): Icon {
  const C = forwardRef<SVGSVGElement, IconProps>(function SolidIcon({ strokeWidth: _, ...props }, ref) {
    const id = useId();
    return (
      <svg ref={ref} {...BASE} fill="currentColor" stroke="none" {...props}>
        {holes ? (
          <>
            <mask id={id} maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">
              <rect width="24" height="24" fill="#fff" />
              <g fill="none" stroke="#000" strokeWidth={holeWidth} {...ROUND}>
                {holes}
              </g>
            </mask>
            <g mask={`url(#${id})`}>{shape}</g>
          </>
        ) : (
          shape
        )}
      </svg>
    );
  });
  C.displayName = name;
  return C;
}

function line(name: string, shape: ReactNode, width = 2.6): Icon {
  const C = forwardRef<SVGSVGElement, IconProps>(function LineIcon({ strokeWidth: _, ...props }, ref) {
    return (
      <svg ref={ref} {...BASE} fill="none" stroke="currentColor" strokeWidth={width} {...ROUND} {...props}>
        {shape}
      </svg>
    );
  });
  C.displayName = name;
  return C;
}

const toggle = (name: string, shape: ReactNode) => line(name, shape, 2.2);

/** Filled cut-out: dots and small shapes inside a solid. */
const dot = (cx: number, cy: number, r: number) => <circle key={`${cx}-${cy}`} cx={cx} cy={cy} r={r} fill="#000" stroke="none" />;
/** Thick round stroke added to a solid (a mic stand, an arrow…). */
const bar = (d: string, w = 2.6) => <path key={d} d={d} fill="none" stroke="currentColor" strokeWidth={w} {...ROUND} />;

// Navigation
export const Home = solid("Home", <path d="M10.1 2.9a3 3 0 0 1 3.8 0l6 4.9A3 3 0 0 1 21 10.1V18a3.5 3.5 0 0 1-3.5 3.5h-11A3.5 3.5 0 0 1 3 18v-7.9a3 3 0 0 1 1.1-2.3z" />, <path d="M12 21v-5" />, 3.4);
export const LibraryBig = solid(
  "LibraryBig",
  <>
    <rect x="2.5" y="3" width="5.5" height="18" rx="2" />
    <rect x="9.25" y="3" width="5.5" height="18" rx="2" />
    <rect x="16.3" y="3.4" width="5" height="17.6" rx="2" transform="rotate(-10 18.8 12.2)" />
  </>,
  <path d="M5.25 7v2M12 7v2" />,
  1.7
);
export const Library = LibraryBig;
export const Store = solid(
  "Store",
  <>
    {bar("M8 9V6.5a4 4 0 0 1 8 0V9", 2.3)}
    <path d="M6.3 7.5h11.400a2.5 2.5 0 0 1 2.5 2.3l.7 8.200a3.5 3.5 0 0 1-3.5 3.800H6.600A3.5 3.5 0 0 1 3.100 18l.7-8.200a2.5 2.5 0 0 1 2.5-2.3z" />
  </>,
  <path d="M8.7 12a3.3 3.3 0 0 0 6.600 0" />
);
export const Clapperboard = solid(
  "Clapperboard",
  <path d="M6 3h12a3.5 3.5 0 0 1 3.5 3.5v11A3.5 3.5 0 0 1 18 21H6a3.5 3.5 0 0 1-3.5-3.5v-11A3.5 3.5 0 0 1 6 3z" />,
  <>
    <path d="M2.5 8.8h19M8.5 3.2 6.8 8.5M14.5 3.2l-1.7 5.3" strokeWidth="1.7" />
    <path d="m10.5 12.7 4 2.3-4 2.3z" fill="#000" strokeWidth="1.2" />
  </>
);
export const Settings = solid(
  "Settings",
  <path d="M10 2.9a2 2 0 0 1 1.9-1.4h.2A2 2 0 0 1 14 2.9l.4 1.3 1.3.6 1.3-.6a2 2 0 0 1 2.3.4l.1.1a2 2 0 0 1 .400 2.3l-.6 1.3.500 1.3 1.3.400A2 2 0 0 1 22.5 12a2 2 0 0 1-1.5 2l-1.3.400-.500 1.3.6 1.3a2 2 0 0 1-.4 2.3l-.1.1a2 2 0 0 1-2.3.400l-1.3-.600-1.3.500-.400 1.3a2 2 0 0 1-1.9 1.5h-.2A2 2 0 0 1 10 21l-.4-1.3-1.3-.500-1.3.6a2 2 0 0 1-2.3-.4l-.1-.100a2 2 0 0 1-.4-2.3l.6-1.3-.5-1.3L3 14a2 2 0 0 1-1.5-2A2 2 0 0 1 3 10l1.3-.4.5-1.3L4.2 7a2 2 0 0 1 .4-2.3l.1-.1A2 2 0 0 1 7 4.2l1.3.6 1.3-.6z" />,
  dot(12, 12, 3.4)
);
export const Settings2 = Settings;
export const Compass = solid("Compass", <circle cx="12" cy="12" r="10" />, <path d="m15.8 8.2-2.2 5.4-5.4 2.2 2.2-5.4z" fill="#000" strokeWidth="1.4" />);
export const LayoutGrid = solid(
  "LayoutGrid",
  <>
    <rect x="2.5" y="2.5" width="8.5" height="8.5" rx="2.8" />
    <rect x="13" y="2.5" width="8.5" height="8.5" rx="2.8" />
    <rect x="2.5" y="13" width="8.5" height="8.5" rx="2.8" />
    <rect x="13" y="13" width="8.5" height="8.5" rx="2.8" />
  </>
);
export const List = solid(
  "List",
  <>
    <rect x="2.5" y="3.5" width="4.5" height="4.5" rx="1.6" />
    <rect x="2.5" y="9.75" width="4.5" height="4.5" rx="1.6" />
    <rect x="2.5" y="16" width="4.5" height="4.5" rx="1.6" />
    <rect x="9" y="4.25" width="12.5" height="3" rx="1.5" />
    <rect x="9" y="10.5" width="12.5" height="3" rx="1.5" />
    <rect x="9" y="16.75" width="12.5" height="3" rx="1.5" />
  </>
);
export const Rows3 = solid(
  "Rows3",
  <>
    <rect x="2.5" y="3" width="19" height="5" rx="2" />
    <rect x="2.5" y="9.5" width="19" height="5" rx="2" />
    <rect x="2.5" y="16" width="19" height="5" rx="2" />
  </>
);
export const SlidersHorizontal = solid(
  "SlidersHorizontal",
  <>
    {bar("M3.5 7h17M3.5 17h17")}
    <circle cx="15.5" cy="7" r="4" />
    <circle cx="8.5" cy="17" r="4" />
  </>,
  <>
    {dot(15.5, 7, 1.5)}
    {dot(8.5, 17, 1.5)}
  </>
);
export const MoreHorizontal = solid(
  "MoreHorizontal",
  <>
    <circle cx="5" cy="12" r="2.3" />
    <circle cx="12" cy="12" r="2.3" />
    <circle cx="19" cy="12" r="2.3" />
  </>
);
export const Search = line("Search", <path d="M10.5 17.5a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20.5 20.5l-5-5" />, 2.8);

// Signs
export const Check = line("Check", <path d="m4.5 12.8 4.8 4.7L19.5 7" />, 3);
export const X = line("X", <path d="m6 6 12 12M18 6 6 18" />, 2.8);
export const Plus = line("Plus", <path d="M12 4.5v15M4.5 12h15" />, 3);
export const Minus = line("Minus", <path d="M5 12h14" />, 2.8);
export const ChevronDown = line("ChevronDown", <path d="m6 9.5 6 6 6-6" />, 2.8);
export const ChevronLeft = line("ChevronLeft", <path d="m14.5 6-6 6 6 6" />, 2.8);
export const ChevronRight = line("ChevronRight", <path d="m9.5 6 6 6-6 6" />, 2.8);
export const ArrowLeft = line("ArrowLeft", <path d="M19.5 12h-15M11 5.5 4.5 12l6.5 6.5" />, 2.8);
export const Loader2 = line("Loader2", <path d="M12 3.5a8.5 8.5 0 1 0 8.5 8.5" />, 3);
export const RefreshCw = line("RefreshCw", <path d="M4 11a8.2 8.2 0 0 1 14.5-4L20 8.5M20 3.5v5h-5M20 13a8.2 8.2 0 0 1-14.5 4L4 15.5M4 20.5v-5h5" />, 2.5);
export const RotateCw = line("RotateCw", <path d="M20.5 12a8.5 8.5 0 1 1-2.5-6l2.5 2.5M20.5 3.5v5h-5" />);
export const RotateCcw = line("RotateCcw", <path d="M3.5 12A8.5 8.5 0 1 0 6 6L3.5 8.5M3.5 3.5v5h5" />);
export const Undo2 = line("Undo2", <path d="M8.5 13.5 4 9l4.5-4.5M4 9h10a5.5 5.5 0 0 1 0 11h-3" />);
export const Maximize2 = line("Maximize2", <path d="M14.5 4H20v5.5M9.5 20H4v-5.5M20 4l-6.5 6.5M4 20l6.5-6.5" />);
export const Maximize = line("Maximize", <path d="M4 9V6.5A2.5 2.5 0 0 1 6.5 4H9M15 4h2.5A2.5 2.5 0 0 1 20 6.5V9M20 15v2.5a2.5 2.5 0 0 1-2.5 2.5H15M9 20H6.5A2.5 2.5 0 0 1 4 17.5V15" />);
export const Minimize = line("Minimize", <path d="M9 4v2.5A2.5 2.5 0 0 1 6.5 9H4M20 9h-2.5A2.5 2.5 0 0 1 15 6.5V4M15 20v-2.5a2.5 2.5 0 0 1 2.5-2.5H20M4 15h2.5A2.5 2.5 0 0 1 9 17.5V20" />);
export const Link2 = line("Link2", <path d="M9.5 17H7A5 5 0 0 1 7 7h2.5M14.5 7H17a5 5 0 0 1 0 10h-2.5M8.5 12h7" />);
export const Activity = line("Activity", <path d="M3 12.5h3.8l3-8 4.4 15 3-7H21" />);
export const ExternalLink = solid(
  "ExternalLink",
  <>
    <path d="M10 5H7a4 4 0 0 0-4 4v8a4 4 0 0 0 4 4h8a4 4 0 0 0 4-4v-3" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" />
    {bar("M14.5 3.5h6v6M20 4l-8 8")}
  </>
);
export const Download = solid(
  "Download",
  <>
    {bar("M12 3.5v11M6.8 10l5.2 5.2 5.2-5.2", 3)}
    <rect x="3.5" y="18.2" width="17" height="3.3" rx="1.65" />
  </>
);
export const Upload = solid(
  "Upload",
  <>
    {bar("M12 15.5v-11M6.8 9 12 3.8 17.2 9", 3)}
    <rect x="3.5" y="18.2" width="17" height="3.3" rx="1.65" />
  </>
);

const Disc = <circle cx="12" cy="12" r="10" />;
export const CheckCircle2 = solid("CheckCircle2", Disc, <path d="m7.5 12.5 3 3 6-6.5" />, 2.6);
export const AlertCircle = solid("AlertCircle", Disc, <><path d="M12 7v5.5" />{dot(12, 16.7, 1.5)}</>, 2.6);
export const Info = solid("Info", Disc, <><path d="M12 11.5V17" />{dot(12, 7.4, 1.5)}</>, 2.6);
export const Clock3 = solid("Clock3", Disc, <path d="M12 6.5V12h4.5" />, 2.4);
export const TriangleAlert = solid(
  "TriangleAlert",
  <path d="M9 3.8a3.45 3.45 0 0 1 6 0l6.7 11.7a3.45 3.45 0 0 1-3 5.2H5.3a3.45 3.45 0 0 1-3-5.2z" />,
  <><path d="M12 8.5v4.3" />{dot(12, 16.8, 1.4)}</>,
  2.5
);
export const AlertTriangle = TriangleAlert;
export const ShieldAlert = solid(
  "ShieldAlert",
  <path d="M10.8 2a3.2 3.2 0 0 1 2.4 0l5.2 2.1A3.2 3.2 0 0 1 20.5 7v4.5c0 4.6-3 8.3-7.3 10a3.2 3.2 0 0 1-2.4 0c-4.3-1.7-7.3-5.4-7.3-10V7a3.2 3.2 0 0 1 2.1-2.9z" />,
  <><path d="M12 7.5v4.5" />{dot(12, 16, 1.4)}</>,
  2.5
);

// Games
export const Play = solid("Play", <path d="M6 5.2c0-2.2 2.4-3.5 4.2-2.4l10.5 6.8a2.85 2.85 0 0 1 0 4.8l-10.5 6.8C8.4 22.3 6 21 6 18.8z" />);
export const Pause = solid("Pause", <><rect x="4.5" y="3" width="6" height="18" rx="2.2" /><rect x="13.5" y="3" width="6" height="18" rx="2.2" /></>);
export const Square = solid("Square", <rect x="3" y="3" width="18" height="18" rx="5" />);
export const Gamepad2 = solid(
  "Gamepad2",
  <path d="M7.5 5h9a5.5 5.5 0 0 1 5.4 4.5l1 5.7a3.7 3.7 0 0 1-6.3 3.2L14.5 16.2h-5l-2.1 2.2a3.7 3.7 0 0 1-6.3-3.2l1-5.7A5.5 5.5 0 0 1 7.5 5z" />,
  <><path d="M8 8.8v4M6 10.8h4" />{dot(15, 12.2, 1.35)}{dot(17.6, 9.4, 1.35)}</>,
  1.9
);
export const Trophy = solid(
  "Trophy",
  <>
    <path d="M8 2.5h8A1.5 1.5 0 0 1 17.5 4v5.5a5.5 5.5 0 0 1-11 0V4A1.5 1.5 0 0 1 8 2.5z" />
    {bar("M6.5 5H3.8v2a3.5 3.5 0 0 0 3.4 3.5M17.5 5h2.7v2a3.5 3.5 0 0 1-3.4 3.5", 2.1)}
    <path d="M10.5 14.5h3l.4 3.5h1.6a1.75 1.75 0 0 1 0 3.5h-7a1.75 1.75 0 0 1 0-3.5h1.6z" />
  </>
);
export const Flame = solid(
  "Flame",
  <path d="M12.2 1.9c.6-.6 1.6-.4 2 .4.7 1.7 1.9 3 3.2 4.5 1.6 1.9 2.9 4 2.9 7a8.3 8.3 0 0 1-16.6 0c0-2.4 1-4.4 2.3-5.9.700-.8 1.9-.500 2.3.4.3.7.7 1.1 1.2 1.4.500-2.9 1-5.6 2.7-7.8z" />,
  <path d="M12 13.5c-1.5 1.3-2.3 2.3-2.3 3.5a2.3 2.3 0 0 0 4.6 0c0-1.2-.8-2.2-2.3-3.5z" fill="#000" strokeWidth=".8" />
);
export const Gift = solid(
  "Gift",
  <>
    <rect x="2.5" y="7" width="19" height="6" rx="2" />
    <path d="M4 14.2h16V18a3.5 3.5 0 0 1-3.5 3.5h-9A3.5 3.5 0 0 1 4 18z" />
    {bar("M12 7C9 7 6.8 6 6.8 4.4c0-2.6 4-2.2 5.2 2.6 1.2-4.8 5.2-5.2 5.2-2.6C17.2 6 15 7 12 7z", 2)}
  </>,
  <path d="M12 8v13" />
);
export const Timer = solid("Timer", <><circle cx="12" cy="13.5" r="8.5" /><rect x="8.5" y="1.5" width="7" height="3" rx="1.5" />{bar("m18.5 6.5 1.3-1.3")}</>, <path d="M12 9.5v4.5" />, 2.4);
export const Gauge = solid("Gauge", <path d="M12 3.5A10 10 0 0 0 3.6 19a2.5 2.5 0 0 0 2.1 1.1h12.6a2.5 2.5 0 0 0 2.1-1.1A10 10 0 0 0 12 3.5z" />, <><path d="m12 14.5 4-5" />{dot(12, 14.8, 2)}</>, 2.4);
export const Cpu = solid(
  "Cpu",
  <>
    <rect x="4.5" y="4.5" width="15" height="15" rx="4" />
    {bar("M9 2.5v2M15 2.5v2M9 19.5v2M15 19.5v2M2.5 9h2M2.5 15h2M19.5 9h2M19.5 15h2", 2.2)}
  </>,
  <rect x="9.5" y="9.5" width="5" height="5" rx="1.3" fill="#000" stroke="none" />
);
export const HardDrive = solid("HardDrive", <path d="M7 3.5h10a3 3 0 0 1 2.8 2l1.5 5a5 5 0 0 1 .2 1.5v5a3.5 3.5 0 0 1-3.5 3.5H6A3.5 3.5 0 0 1 2.5 17v-5a5 5 0 0 1 .2-1.5l1.5-5a3 3 0 0 1 2.8-2z" />, <><path d="M2.5 12.5h19" strokeWidth="1.8" />{dot(17.5, 16.5, 1.3)}{dot(13.5, 16.5, 1.3)}</>);
export const Star = toggle("Star", <path d="M10.7 3.6a1.45 1.45 0 0 1 2.6 0l2 4.2 4.6.6a1.45 1.45 0 0 1 .8 2.5l-3.4 3.2.9 4.5a1.45 1.45 0 0 1-2.1 1.5L12 17.9l-4.1 2.2a1.45 1.45 0 0 1-2.1-1.5l.9-4.5-3.4-3.2a1.45 1.45 0 0 1 .8-2.5l4.6-.6z" />);
export const Heart = toggle("Heart", <path d="M12 20.5 4.3 12.7a5 5 0 0 1 7-7.1l.7.7.7-.7a5 5 0 0 1 7 7.1z" />);
export const Bookmark = toggle("Bookmark", <path d="M8 3.5h8A2.5 2.5 0 0 1 18.5 6v14.5L12 16l-6.5 4.5V6A2.5 2.5 0 0 1 8 3.5z" />);

// Files and pictures
const Folder = <path d="M6 3.5h2.8a3.5 3.5 0 0 1 2.7 1.3l1 1.2H18A3.5 3.5 0 0 1 21.5 9.5V17a3.5 3.5 0 0 1-3.5 3.5H6A3.5 3.5 0 0 1 2.5 17V7A3.5 3.5 0 0 1 6 3.5z" />;
export const FolderOpen = solid("FolderOpen", Folder, <path d="M2.5 10h19" />, 1.8);
export const FolderPlus = solid("FolderPlus", Folder, <path d="M12 10v6M9 13h6" />, 2.2);
const Page = <path d="M7.5 2h5.4a3.5 3.5 0 0 1 2.5 1l3.6 3.7a3.5 3.5 0 0 1 1 2.5v9.3A3.5 3.5 0 0 1 16.5 22h-9A3.5 3.5 0 0 1 4 18.5v-13A3.5 3.5 0 0 1 7.5 2z" />;
export const FileUp = solid("FileUp", Page, <path d="M12 17.5v-6M9.3 13.8l2.7-2.7 2.7 2.7" />, 2.2);
export const Copy = solid("Copy", <><rect x="8" y="8" width="13.5" height="13.5" rx="3.5" /><path d="M6.3 16H6a3.5 3.5 0 0 1-3.5-3.5V6A3.5 3.5 0 0 1 6 2.5h6.5A3.5 3.5 0 0 1 16 6v.300H10A3.7 3.7 0 0 0 6.3 10z" /></>);
const Picture = <rect x="2.5" y="3.5" width="19" height="17" rx="4" />;
const Hills = <><path d="m3.5 17.5 4.7-4.7a1.5 1.5 0 0 1 2.1 0l6.2 6.7M13.5 16.2l2-2a1.5 1.5 0 0 1 2.1 0l3 3" />{dot(15.7, 8.7, 1.7)}</>;
export const Image = solid("Image", Picture, Hills, 1.8);
export const ImageOff = solid("ImageOff", <>{Picture}{bar("m3 3 18 18", 2)}</>, <path d="m4.8 2.4 18 18" />, 1.8);
export const ImagePlus = solid("ImagePlus", Picture, <path d="M12 8v8M8 12h8" />, 2.4);
export const Trash2 = solid("Trash2", <><rect x="3" y="4.5" width="18" height="3" rx="1.5" /><path d="M9 5V4a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v1zM4.8 8.8h14.4l-.8 10a3.5 3.5 0 0 1-3.5 3.2H9.1a3.5 3.5 0 0 1-3.5-3.2z" /></>, <path d="M10 12.5v5M14 12.5v5" />);
export const Package = solid("Package", <path d="M10.3 2.3a3.5 3.5 0 0 1 3.4 0l6 3.4A3.5 3.5 0 0 1 21.5 8.7v6.6a3.5 3.5 0 0 1-1.8 3l-6 3.4a3.5 3.5 0 0 1-3.4 0l-6-3.4a3.5 3.5 0 0 1-1.8-3V8.7a3.5 3.5 0 0 1 1.8-3z" />, <path d="m3.5 7.5 8.5 4.7 8.5-4.7M12 12.2V22M7.8 4.6l8.5 4.8" />, 1.7);
export const Blocks = solid("Blocks", <><rect x="2.5" y="8" width="13.5" height="13.5" rx="3.5" /><rect x="14.5" y="2.5" width="7" height="7" rx="2.2" /></>, <><path d="M2.5 14.8H16M9.25 8v13.5" strokeWidth="1.7" /></>);
export const Puzzle = solid("Puzzle", <path d="M9.2 5.5a2.8 2.8 0 1 1 5.6 0H17A2.5 2.5 0 0 1 19.5 8v2.2a2.8 2.8 0 0 1 0 5.6V19a2.5 2.5 0 0 1-2.5 2.5h-3.2a2.5 2.5 0 0 0-5 0H5.5A2.5 2.5 0 0 1 3 19v-3.3a2.5 2.5 0 0 0 0-5V8a2.5 2.5 0 0 1 2.5-2.5z" />);
export const Pin = solid("Pin", <><path d="M8.5 2h7a1.5 1.5 0 0 1 .8 2.8l-.6.4.6 5 2.2 2.2a1.5 1.5 0 0 1-1 2.6H6.5a1.5 1.5 0 0 1-1-2.6l2.2-2.2.6-5-.6-.4A1.5 1.5 0 0 1 8.5 2z" />{bar("M12 15.5V21")}</>);
export const Lock = solid("Lock", <><rect x="3.5" y="9.5" width="17" height="12.5" rx="4" />{bar("M7.5 10V7a4.5 4.5 0 0 1 9 0v3")}</>, <path d="M12 14.5v2.5" />, 2.4);
export const Palette = solid("Palette", <path d="M12 2a10 10 0 1 0 0 20c1.7 0 2.6-1.2 2.6-2.4 0-1.3-.9-1.8-.9-3 0-1.3 1-2.1 2.3-2.1h2.2a3.8 3.8 0 0 0 3.8-3.8C22 5.8 17.5 2 12 2z" />, <>{dot(7, 12.5, 1.5)}{dot(9, 7.6, 1.5)}{dot(14.3, 6.7, 1.5)}</>);
export const Hammer = solid("Hammer", <><path d="M8.5 3.5h6a7 7 0 0 1 6 3.5.900.9 0 0 1-.8 1.4h-3.2v1.1a1.5 1.5 0 0 1-1.5 1.5h-5A1.5 1.5 0 0 1 8.5 9.5V9H5a1.5 1.5 0 0 1-1.5-1.5v-2A1.5 1.5 0 0 1 5 4z" /><rect x="10.2" y="11.8" width="4.6" height="10.2" rx="2" /></>);
export const Keyboard = solid("Keyboard", <rect x="1.5" y="5" width="21" height="14" rx="4" />, <>{dot(6, 9.7, 1.2)}{dot(10, 9.7, 1.2)}{dot(14, 9.7, 1.2)}{dot(18, 9.7, 1.2)}<path d="M8 14.5h8" /></>, 2.2);
export const Dices = solid("Dices", <rect x="2.5" y="2.5" width="19" height="19" rx="5.5" />, <>{dot(7.8, 7.8, 1.7)}{dot(16.2, 7.8, 1.7)}{dot(12, 12, 1.7)}{dot(7.8, 16.2, 1.7)}{dot(16.2, 16.2, 1.7)}</>);
export const Sparkles = solid("Sparkles", <><path d="M9.2 4.4c.3-1 1.7-1 2 0l1 3a5 5 0 0 0 3.3 3.3l3 1c1 .3 1 1.7 0 2l-3 1a5 5 0 0 0-3.3 3.3l-1 3c-.3 1-1.7 1-2 0l-1-3a5 5 0 0 0-3.3-3.3l-3-1c-1-.3-1-1.7 0-2l3-1a5 5 0 0 0 3.3-3.3z" /><path d="M18.3 2.2c.2-.6 1.2-.6 1.4 0l.4 1.3c.1.3.4.6.7.7l1.2.4c.6.2.6 1.1 0 1.3l-1.2.4a1.1 1.1 0 0 0-.7.7l-.4 1.3c-.2.6-1.2.6-1.4 0l-.4-1.3a1.1 1.1 0 0 0-.7-.7L16 5.9c-.6-.2-.6-1.1 0-1.3l1.2-.4c.3-.1.6-.4.7-.7z" /></>);

// Recording
export const Camera = solid("Camera", <path d="M9.7 3h4.6a2.5 2.5 0 0 1 2 1.1L17.5 6h.500A3.5 3.5 0 0 1 21.5 9.5V17a3.5 3.5 0 0 1-3.5 3.5H6A3.5 3.5 0 0 1 2.5 17V9.5A3.5 3.5 0 0 1 6 6h.5l1.2-1.9a2.5 2.5 0 0 1 2-1.1z" />, <circle cx="12" cy="13" r="3.5" />, 2.2);
export const Video = solid("Video", <><rect x="1.5" y="5" width="14" height="14" rx="4" /><path d="m17 10.3 3.3-2.6a1.35 1.35 0 0 1 2.2 1v6.6a1.35 1.35 0 0 1-2.2 1L17 13.7z" /></>);
export const Mic = solid("Mic", <><rect x="8" y="2" width="8" height="13" rx="4" />{bar("M4.8 11.5a7.2 7.2 0 0 0 14.4 0M12 18.7V21.5", 2.4)}</>);
export const Scissors = solid("Scissors", <><circle cx="6" cy="6" r="3.7" /><circle cx="6" cy="18" r="3.7" />{bar("M8.7 8.3 20 18.5M8.7 15.7 20 5.5")}</>, <>{dot(6, 6, 1.3)}{dot(6, 18, 1.3)}</>);
export const Send = solid("Send", <path d="M3.9 3.2 20.7 10a2.15 2.15 0 0 1 0 4L3.9 20.8a1.75 1.75 0 0 1-2.3-2.2L4 12 1.6 5.4a1.75 1.75 0 0 1 2.3-2.2z" />, <path d="M4.5 12H11" />, 2.2);
const Speaker = <path d="M11 4.3c1-.8 2.5-.1 2.5 1.2v13c0 1.3-1.5 2-2.5 1.2L6.8 16.5H5A3 3 0 0 1 2 13.5v-3a3 3 0 0 1 3-3h1.8z" />;
export const Volume2 = solid("Volume2", <>{Speaker}{bar("M16.8 9.3a4 4 0 0 1 0 5.4M19.6 6.5a8 8 0 0 1 0 11", 2.3)}</>);
export const VolumeX = solid("VolumeX", <>{Speaker}{bar("m17 9.7 4.6 4.6M21.6 9.7 17 14.3", 2.3)}</>);

// People
export const User = solid("User", <><circle cx="12" cy="7.3" r="4.8" /><path d="M12 13.8c4.7 0 8.5 2.6 8.5 5.7 0 1.4-1.2 2.3-2.6 2.3H6.1c-1.4 0-2.6-.9-2.6-2.3 0-3.1 3.8-5.7 8.5-5.7z" /></>);
export const Users = solid("Users", <><circle cx="8.7" cy="8" r="4.2" /><path d="M8.7 13.7c4 0 7.2 2.2 7.2 4.9 0 1.3-1 2.1-2.3 2.1H3.8c-1.3 0-2.3-.8-2.3-2.1 0-2.7 3.2-4.9 7.2-4.9z" /><path d="M15.5 12a4.2 4.2 0 0 0 0-8c-.4-.1-.7.3-.5.6a6.3 6.3 0 0 1 0 6.8c-.2.3.1.7.5.6zM17.7 20.7h2.5c1.3 0 2.3-.8 2.3-2.1 0-2.3-2-4-4.7-4.6-.5-.1-.7.4-.4.7 1.2 1 1.9 2.3 1.9 3.9 0 .6-.1 1-.3 1.5-.1.3-.1.6.7.6z" /></>);
export const LogOut = solid("LogOut", <><path d="M10.5 3H7a4 4 0 0 0-4 4v10a4 4 0 0 0 4 4h3.5A1.5 1.5 0 0 0 12 19.5v-15A1.5 1.5 0 0 0 10.5 3z" />{bar("M14.5 12H21M18 8.5l3.5 3.5-3.5 3.5")}</>);
export const Pencil = solid("Pencil", <path d="M15.2 3.6a3.1 3.1 0 0 1 4.4 0l.8.8a3.1 3.1 0 0 1 0 4.4L9.7 19.5a3 3 0 0 1-1.4.8l-4 1a1.3 1.3 0 0 1-1.6-1.6l1-4a3 3 0 0 1 .8-1.4z" />, <path d="m13.5 6.5 4 4" />, 1.8);
const EyeShape = <path d="M12 4.5c4.7 0 8.3 3 10.2 6a2.8 2.8 0 0 1 0 3c-1.9 3-5.5 6-10.2 6s-8.3-3-10.2-6a2.8 2.8 0 0 1 0-3c1.9-3 5.5-6 10.2-6z" />;
export const Eye = solid("Eye", EyeShape, <circle cx="12" cy="12" r="3.2" />, 2.2);
export const EyeOff = solid("EyeOff", <>{EyeShape}{bar("m4 3.5 16 17", 2.2)}</>, <><circle cx="12" cy="12" r="3.2" strokeWidth="2.2" /><path d="m5.8 1.8 16 17" /></>, 2);
