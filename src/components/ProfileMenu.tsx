import { useEffect, useRef, useState, type ReactNode } from "react";
import { open as openFile } from "@tauri-apps/plugin-dialog";
import { AnimatePresence, motion } from "framer-motion";
import {
  Activity,
  Camera,
  Check,
  ChevronLeft,
  ChevronRight,
  Image as ImageIcon,
  Loader2,
  Pencil,
  RotateCcw,
  RefreshCw,
  Settings,
  Trophy,
  User,
  Users,
  X,
  type Icon,
} from "./icons";
import type { ProfileAccentRing, ProfileCustomization, ProfileStatusMode, SteamProfile } from "../types";
import { api, personaStateLabel, resolveImageSrc, type SteamAccount } from "../lib/tauri";
import { getActiveLanguage, pickText, useI18n } from "../lib/i18n";
import { ESCAPE_LAYER, useEscape } from "../lib/escape";
import { askConfirm } from "./ConfirmDialog";

export type ProfilePage = "activity" | "achievements" | "general";

interface ProfileMenuProps {
  profile: SteamProfile | null;
  profileCustom?: ProfileCustomization;
  friends: SteamProfile[];
  showFriends: boolean;
  /** Off: a gear instead of the picture (the menu is also the way to Settings). */
  showAvatar: boolean;
  onOpenPage: (page: ProfilePage) => void;
  onRefreshSocial: () => void;
  onUpdateProfileCustom: (next: ProfileCustomization) => Promise<void>;
  onSteamAccountSwitched: (persona: string) => void;
}

type PickFn = (fr: string, en: string, es?: string, de?: string, pl?: string) => string;

const DEFAULT_PROFILE_CUSTOM: ProfileCustomization = {
  display_name: "",
  avatar_path: "",
  banner_path: "",
  status_mode: "auto",
  status_text: "",
  accent_ring: "none",
};

const RING_CLASSES: Record<ProfileAccentRing, string> = {
  none: "",
  white: "ring-2 ring-white/90",
  emerald: "ring-2 ring-emerald-400",
  sky: "ring-2 ring-sky-400",
  amber: "ring-2 ring-amber-400",
  violet: "ring-2 ring-violet-400",
};

const RING_SWATCHES: { id: ProfileAccentRing; label: string; bg: string }[] = [
  { id: "none", label: "Aucun", bg: "bg-zinc-800 border border-white/20" },
  { id: "white", label: "Blanc", bg: "bg-white" },
  { id: "emerald", label: "Vert", bg: "bg-emerald-400" },
  { id: "sky", label: "Bleu", bg: "bg-sky-400" },
  { id: "amber", label: "Ambre", bg: "bg-amber-400" },
  { id: "violet", label: "Violet", bg: "bg-violet-400" },
];

const STATUS_MODES: { id: ProfileStatusMode; label: string; dot: string }[] = [
  { id: "auto", label: "Auto", dot: "bg-zinc-400" },
  { id: "online", label: "En ligne", dot: "bg-emerald-400" },
  { id: "busy", label: "Occupé", dot: "bg-rose-400" },
  { id: "away", label: "Absent", dot: "bg-amber-400" },
  { id: "offline", label: "Hors ligne", dot: "bg-zinc-500" },
];

function ringLabel(id: ProfileAccentRing, pick: PickFn): string {
  switch (id) {
    case "white":
      return pick("Blanc", "White", "Blanco", "Weiß");
    case "emerald":
      return pick("Vert", "Green", "Verde", "Grün");
    case "sky":
      return pick("Bleu", "Blue", "Azul", "Blau");
    case "amber":
      return pick("Ambre", "Amber", "Ámbar", "Bernstein");
    case "violet":
      return pick("Violet", "Violet", "Violeta", "Violett");
    default:
      return pick("Aucun", "None", "Ninguno", "Keiner");
  }
}

function modeLabel(id: ProfileStatusMode, pick: PickFn): string {
  switch (id) {
    case "online":
      return pick("En ligne", "Online", "En línea", "Online");
    case "busy":
      return pick("Occupé", "Busy", "Ocupado", "Beschäftigt");
    case "away":
      return pick("Absent", "Away", "Ausente", "Abwesend");
    case "offline":
      return pick("Hors ligne", "Offline", "Desconectado", "Offline");
    default:
      return "Auto";
  }
}

function resolveStatusDisplay(
  profile: SteamProfile | null,
  custom: ProfileCustomization
): { dotClass: string; text: string } {
  const lang = getActiveLanguage();
  const pk: PickFn = (fr, en, es, de, pl) => pickText(lang, fr, en, es, de, pl);
  const manualText = custom.status_text.trim();
  if (custom.status_mode !== "auto") {
    switch (custom.status_mode) {
      case "online":
        return { dotClass: "bg-emerald-400", text: manualText || modeLabel("online", pk) };
      case "busy":
        return { dotClass: "bg-rose-400", text: manualText || modeLabel("busy", pk) };
      case "away":
        return { dotClass: "bg-amber-400", text: manualText || modeLabel("away", pk) };
      case "offline":
        return { dotClass: "bg-zinc-500", text: manualText || modeLabel("offline", pk) };
    }
  }

  const isInGame = Boolean(profile?.game_extra_info);
  const isOnline = (profile?.persona_state ?? 0) > 0;
  const dotClass = isInGame
    ? "bg-emerald-400"
    : isOnline
      ? "bg-sky-400"
      : "bg-zinc-500";
  const text =
    manualText ||
    (profile
      ? personaStateLabel(profile.persona_state, profile.game_extra_info)
      : pk("Détection...", "Detecting...", "Detectando...", "Erkennung..."));
  return { dotClass, text };
}


type View = "main" | "accounts" | "friends" | "edit";

/** One menu for everything about the player: Steam account, friends, stats and settings. */
export function ProfileMenu({
  profile,
  profileCustom,
  friends,
  showFriends,
  showAvatar,
  onOpenPage,
  onRefreshSocial,
  onUpdateProfileCustom,
  onSteamAccountSwitched,
}: ProfileMenuProps) {
  const { pick } = useI18n();
  const [isOpen, setIsOpen] = useState(false);
  const [view, setView] = useState<View>("main");
  const [savingProfile, setSavingProfile] = useState(false);
  const [accounts, setAccounts] = useState<SteamAccount[]>([]);
  const [switching, setSwitching] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState<ProfileCustomization>(profileCustom ?? DEFAULT_PROFILE_CUSTOM);
  const ref = useRef<HTMLDivElement>(null);
  const activeCustom = profileCustom ?? DEFAULT_PROFILE_CUSTOM;

  useEffect(() => {
    setDraft(activeCustom);
  }, [
    activeCustom.display_name,
    activeCustom.avatar_path,
    activeCustom.banner_path,
    activeCustom.status_mode,
    activeCustom.status_text,
    activeCustom.accent_ring,
  ]);

  const loadAccounts = () => void api.getSteamAccounts().then(setAccounts).catch(() => setAccounts([]));

  const toggle = () => {
    if (!isOpen) {
      setView("main");
      setError(null);
      setDraft(activeCustom);
      onRefreshSocial();
      loadAccounts();
    }
    setIsOpen(!isOpen);
  };

  useEffect(() => {
    if (!isOpen) return;
    const onDown = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setIsOpen(false);
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [isOpen]);
  // Escape goes back one step at a time.
  useEscape(ESCAPE_LAYER.popover, isOpen, () => (view === "main" ? setIsOpen(false) : setView("main")));

  const effectiveAvatar = resolveImageSrc(
    activeCustom.avatar_path || profile?.avatar_url
  );
  const effectiveName =
    activeCustom.display_name.trim() || profile?.persona_name || "Steam";
  const effectiveRingClass =
    RING_CLASSES[activeCustom.accent_ring] ?? RING_CLASSES.none;
  const effectiveStatus = resolveStatusDisplay(profile, activeCustom);

  const draftAvatar = resolveImageSrc(draft.avatar_path || profile?.avatar_url);
  const draftBanner = resolveImageSrc(draft.banner_path);
  const draftName = draft.display_name.trim() || profile?.persona_name || "Steam";
  const draftRingClass = RING_CLASSES[draft.accent_ring] ?? RING_CLASSES.none;
  const draftStatus = resolveStatusDisplay(profile, draft);

  const handleBrowseImage = async (target: "avatar_path" | "banner_path") => {
    const selected = await openFile({
      multiple: false,
      title:
        target === "avatar_path"
          ? pickText(getActiveLanguage(), "Choisir un avatar personnalisé", "Choose a custom avatar", "Elegir un avatar personalizado", "Eigenen Avatar wählen", "Wybierz własny awatar")
          : pickText(getActiveLanguage(), "Choisir une bannière de profil", "Choose a profile banner", "Elegir un banner de perfil", "Profilbanner wählen", "Wybierz baner profilu"),
      filters: [
        { name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "gif"] },
      ],
    });
    if (typeof selected === "string" && selected) {
      setDraft((prev) => ({ ...prev, [target]: selected }));
    }
  };

  const handleSaveProfile = async () => {
    setSavingProfile(true);
    try {
      await onUpdateProfileCustom(draft);
      setView("main");
    } finally {
      setSavingProfile(false);
    }
  };

  const handleResetProfile = async () => {
    setSavingProfile(true);
    try {
      setDraft(DEFAULT_PROFILE_CUSTOM);
      await onUpdateProfileCustom(DEFAULT_PROFILE_CUSTOM);
      setView("main");
    } finally {
      setSavingProfile(false);
    }
  };


  const online = friends.filter((f) => f.persona_state > 0).length;
  const activeAccount = accounts.find((a) => a.active) ?? null;

  const switchTo = async (a: SteamAccount) => {
    setIsOpen(false);
    const ok = await askConfirm({
      title: pick(`Passer sur ${a.persona_name} ?`, `Switch to ${a.persona_name}?`, `¿Cambiar a ${a.persona_name}?`, `Zu ${a.persona_name} wechseln?`, `Przełączyć na ${a.persona_name}?`),
      text: pick(
        "Steam va se fermer puis redémarrer sur ce compte. Les téléchargements en cours sont mis en pause.",
        "Steam will close, then restart on this account. Running downloads are paused.",
        "Steam se cerrará y se reiniciará en esta cuenta. Las descargas en curso se pausan.",
        "Steam wird geschlossen und mit diesem Konto neu gestartet. Laufende Downloads werden pausiert.",
        "Steam zamknie się i uruchomi na tym koncie. Trwające pobieranie zostanie wstrzymane."
      ),
      action: pick("Redémarrer Steam", "Restart Steam", "Reiniciar Steam", "Steam neu starten", "Uruchom Steam ponownie"),
    });
    if (!ok) return;
    setSwitching(a.account_name);
    setError(null);
    try {
      await api.switchSteamAccount(a.account_name);
      onSteamAccountSwitched(a.persona_name);
      loadAccounts();
    } catch (err) {
      setError(String(err));
      setView("accounts");
      setIsOpen(true);
    } finally {
      setSwitching(null);
    }
  };

  const picture = (url: string | null | undefined, size: string) =>
    url ? (
      <img src={resolveImageSrc(url)} alt="" className={`${size} rounded-full object-cover shrink-0`} />
    ) : (
      <span className={`${size} rounded-full bg-zinc-800 flex items-center justify-center text-white/60 shrink-0`}>
        <User className="w-1/2 h-1/2" />
      </span>
    );

  const row = (RowIcon: Icon, label: string, onClick: () => void, value?: ReactNode, deeper = false) => (
    <button
      type="button"
      onClick={onClick}
      className="w-full h-11 px-3 rounded-xl flex items-center gap-3 text-sm font-medium text-white/85 hover:text-white hover:bg-white/[0.08] transition"
    >
      <RowIcon className="w-[18px] h-[18px] text-white/55 shrink-0" />
      <span className="flex-1 text-left truncate">{label}</span>
      {value && <span className="text-xs text-white/50 truncate max-w-[110px]">{value}</span>}
      {deeper && <ChevronRight className="w-3.5 h-3.5 text-white/40 shrink-0" />}
    </button>
  );

  const openPage = (page: ProfilePage) => {
    setIsOpen(false);
    onOpenPage(page);
  };

  const heading = (title: string) => (
    <button
      type="button"
      onClick={() => setView("main")}
      className="w-full h-11 px-2 flex items-center gap-2 text-sm font-semibold text-white rounded-xl hover:bg-white/[0.06] transition"
    >
      <ChevronLeft className="w-4 h-4 text-white/55" />
      {title}
    </button>
  );

  return (
    <div ref={ref} className="pointer-events-auto relative">
      <button
        type="button"
        onClick={toggle}
        aria-expanded={isOpen}
        aria-label={pick("Profil et paramètres", "Profile and settings", "Perfil y ajustes", "Profil und Einstellungen", "Profil i ustawienia")}
        title={showAvatar ? `${effectiveName} · ${effectiveStatus.text}` : pick("Profil et paramètres", "Profile and settings", "Perfil y ajustes", "Profil und Einstellungen", "Profil i ustawienia")}
        className="w-11 h-11 flex items-center justify-center rounded-2xl bg-zinc-900 text-white/70 hover:text-white hover:bg-zinc-800 shadow-[0_10px_30px_rgba(0,0,0,0.5)] transition-colors"
      >
        {switching ? (
          <Loader2 className="w-[18px] h-[18px] animate-spin" />
        ) : showAvatar ? (
          <span className="relative w-7 h-7">
            <span className={`block w-7 h-7 rounded-full overflow-hidden bg-zinc-800 ${effectiveRingClass}`}>
              {effectiveAvatar ? (
                <img src={effectiveAvatar} alt="" className="w-full h-full object-cover" />
              ) : (
                <User className="w-3.5 h-3.5 m-[7px]" />
              )}
            </span>
            {(profile || activeCustom.status_mode !== "auto") && (
              <span className={`absolute -bottom-0.5 -right-0.5 w-2.5 h-2.5 rounded-full border-2 border-zinc-900 ${effectiveStatus.dotClass}`} />
            )}
          </span>
        ) : (
          <Settings className="w-[18px] h-[18px]" />
        )}
      </button>

      <AnimatePresence>
        {isOpen && (
          <motion.div
            data-pad-scope
            initial={{ opacity: 0, y: -6, scale: 0.98 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -6, scale: 0.98 }}
            transition={{ duration: 0.16, ease: [0.22, 1, 0.36, 1] }}
            className="absolute right-0 top-[52px] z-50 w-[320px] max-h-[calc(100vh-90px)] overflow-y-auto rounded-3xl bg-zinc-900 shadow-[0_24px_64px_rgba(0,0,0,0.85)]"
          >
            {view === "main" && (
              <div className="p-2">
                <button
                  type="button"
                  onClick={() => setView("edit")}
                  title={pick("Modifier le profil", "Edit profile", "Editar perfil", "Profil bearbeiten", "Edytuj profil")}
                  className="w-full p-3 rounded-2xl flex items-center gap-3 text-left hover:bg-white/[0.06] transition"
                >
                  <span className={`rounded-full ${effectiveRingClass}`}>{picture(activeCustom.avatar_path || profile?.avatar_url, "w-11 h-11")}</span>
                  <span className="min-w-0 flex-1">
                    <span className="block text-[15px] font-bold text-white truncate">{effectiveName}</span>
                    <span className="flex items-center gap-1.5 text-xs text-white/55">
                      <span className={`w-2 h-2 rounded-full shrink-0 ${effectiveStatus.dotClass}`} />
                      <span className="truncate">{effectiveStatus.text}</span>
                    </span>
                  </span>
                  <Pencil className="w-4 h-4 text-white/45 shrink-0" />
                </button>
                <div className="my-1.5 mx-3 h-px bg-white/[0.07]" />
                {accounts.length > 1 &&
                  row(
                    RefreshCw,
                    pick("Compte Steam", "Steam account", "Cuenta de Steam", "Steam-Konto", "Konto Steam"),
                    () => setView("accounts"),
                    activeAccount?.persona_name,
                    true
                  )}
                {showFriends &&
                  friends.length > 0 &&
                  row(
                    Users,
                    pick("Amis", "Friends", "Amigos", "Freunde", "Znajomi"),
                    () => setView("friends"),
                    pick(`${online} en ligne`, `${online} online`, `${online} en línea`, `${online} online`, `${online} online`),
                    true
                  )}
                {row(Activity, pick("Activité", "Activity", "Actividad", "Aktivität", "Aktywność"), () => openPage("activity"))}
                {row(Trophy, pick("Succès", "Achievements", "Logros", "Erfolge", "Osiągnięcia"), () => openPage("achievements"))}
                <div className="my-1.5 mx-3 h-px bg-white/[0.07]" />
                {row(Settings, pick("Paramètres", "Settings", "Ajustes", "Einstellungen", "Ustawienia"), () => openPage("general"))}
              </div>
            )}

            {view === "accounts" && (
              <div className="p-2">
                {heading(pick("Comptes Steam sur ce PC", "Steam accounts on this PC", "Cuentas de Steam en este PC", "Steam-Konten auf diesem PC", "Konta Steam na tym PC"))}
                {accounts.map((a) => (
                  <button
                    key={a.steam_id}
                    type="button"
                    disabled={a.active || switching !== null || !a.remembered}
                    onClick={() => void switchTo(a)}
                    className="w-full flex items-center gap-3 px-3 py-2 rounded-xl text-left hover:bg-white/[0.08] disabled:hover:bg-transparent transition"
                  >
                    {picture(a.avatar_path, "w-9 h-9")}
                    <span className="min-w-0 flex-1">
                      <span className="block text-sm font-medium text-white truncate">{a.persona_name}</span>
                      <span className="block text-xs text-white/50">
                        {a.active
                          ? pick("Connecté", "Signed in", "Conectado", "Angemeldet", "Zalogowano")
                          : a.remembered
                            ? pick("Cliquer pour basculer", "Click to switch", "Clic para cambiar", "Klicken zum Wechseln", "Kliknij, aby przełączyć")
                            : pick("Connectez-vous d'abord une fois dans Steam", "Sign in once in Steam first", "Inicia sesión una vez en Steam", "Erst einmal in Steam anmelden", "Najpierw zaloguj się w Steam")}
                      </span>
                    </span>
                    {a.active && <Check className="w-4 h-4 text-white" />}
                  </button>
                ))}
                <p className="px-3 py-2 text-xs text-white/45 leading-relaxed">
                  {pick(
                    "Steam redémarre sur le compte choisi. Kuro ne stocke aucun mot de passe.",
                    "Steam restarts on the chosen account. Kuro stores no password.",
                    "Steam se reinicia en la cuenta elegida. Kuro no guarda contraseñas.",
                    "Steam startet mit dem gewählten Konto neu. Kuro speichert kein Passwort.",
                    "Steam uruchomi się na wybranym koncie. Kuro nie zapisuje haseł."
                  )}
                </p>
                {error && <p className="px-3 pb-2 text-xs text-amber-300">{error}</p>}
              </div>
            )}

            {view === "friends" && (
              <div className="p-2">
                {heading(pick("Amis", "Friends", "Amigos", "Freunde", "Znajomi"))}
                {[...friends]
                  .sort((a, b) => Number(b.persona_state > 0) - Number(a.persona_state > 0))
                  .map((f) => (
                    <div key={f.steam_id} className="flex items-center gap-3 px-3 py-2">
                      <span className="relative shrink-0">
                        {picture(f.avatar_url, "w-8 h-8")}
                        <span
                          className={`absolute -bottom-0.5 -right-0.5 w-2.5 h-2.5 rounded-full border-2 border-zinc-900 ${
                            f.game_extra_info ? "bg-emerald-400" : f.persona_state > 0 ? "bg-sky-400" : "bg-zinc-600"
                          }`}
                        />
                      </span>
                      <span className="min-w-0">
                        <span className={`block text-sm font-medium truncate ${f.persona_state > 0 ? "text-white" : "text-white/50"}`}>{f.persona_name}</span>
                        <span className="block text-xs text-white/50 truncate">{personaStateLabel(f.persona_state, f.game_extra_info)}</span>
                      </span>
                    </div>
                  ))}
              </div>
            )}

            {view === "edit" && (
              <>
      {/* Live Banner Preview Header */}
      <div className="relative h-16 bg-zinc-900 overflow-hidden">
        {draftBanner ? (
          <img
            src={draftBanner}
            alt={pickText(getActiveLanguage(), "Bannière de profil", "Profile banner", "Banner de perfil", "Profilbanner", "Baner profilu")}
            className="w-full h-full object-cover"
          />
        ) : (
          <div className="w-full h-full bg-gradient-to-br from-zinc-900 via-zinc-950 to-black" />
        )}
        <div className="absolute inset-0 bg-gradient-to-t from-black/75 via-black/20 to-transparent" />

        <div className="absolute top-2 right-2 flex items-center gap-1">
          <button
            type="button"
            onClick={() => void handleBrowseImage("banner_path")}
            title={pick("Changer la bannière", "Change banner", "Cambiar banner", "Banner ändern")}
            className="w-7 h-7 rounded-full bg-black/70 hover:bg-black text-white/80 hover:text-white flex items-center justify-center transition"
          >
            <ImageIcon className="w-3.5 h-3.5" />
          </button>
          {draft.banner_path && (
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({ ...prev, banner_path: "" }))
              }
              title={pick("Retirer la bannière", "Remove banner", "Quitar banner", "Banner entfernen")}
              className="w-7 h-7 rounded-full bg-black/70 hover:bg-black text-white/80 hover:text-white flex items-center justify-center transition"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          )}
        </div>
      </div>

      {/* Avatar & Identity Preview */}
      <div className="px-4 pb-4 -mt-7 relative flex flex-col gap-3.5">
        <div className="flex items-end gap-3">
          <button
            type="button"
            onClick={() => void handleBrowseImage("avatar_path")}
            title={pick("Choisir un avatar local", "Choose a local avatar", "Elegir avatar local", "Lokalen Avatar wählen")}
            className="relative group/av w-14 h-14 rounded-full shrink-0 focus:outline-none"
          >
            <div
              className={`w-14 h-14 rounded-full overflow-hidden bg-zinc-900 border-2 border-black ${draftRingClass}`}
            >
              {draftAvatar ? (
                <img
                  src={draftAvatar}
                  alt={draftName}
                  className="w-full h-full object-cover"
                />
              ) : (
                <div className="w-full h-full flex items-center justify-center text-white/60">
                  <User className="w-6 h-6" />
                </div>
              )}
            </div>
            <span className="absolute inset-0 rounded-full bg-black/60 opacity-0 group-hover/av:opacity-100 transition-opacity flex items-center justify-center text-white">
              <Camera className="w-4 h-4" />
            </span>
            <span
              className={`absolute bottom-0 right-0 w-3.5 h-3.5 rounded-full border-2 border-black ${draftStatus.dotClass}`}
            />
          </button>

          <div className="min-w-0 flex-1 pb-0.5">
            <div className="text-sm font-semibold text-white truncate">
              {draftName}
            </div>
            <div className="text-[11px] text-white/55 truncate">
              {draftStatus.text}
            </div>
          </div>

          {draft.avatar_path && (
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({ ...prev, avatar_path: "" }))
              }
              title={pick("Revenir à l'avatar Steam", "Back to Steam avatar", "Volver al avatar de Steam", "Zurück zum Steam-Avatar")}
              className="mb-1 text-[10px] text-white/50 hover:text-white transition"
            >
              {pick("Avatar défaut", "Default avatar", "Avatar por defecto", "Standard-Avatar")}
            </button>
          )}
        </div>

        {/* Display Name Input */}
        <div className="flex flex-col gap-1">
          <label className="text-[10px] font-medium uppercase tracking-wider text-white/45">
            {pick("Pseudo affiché", "Display name", "Nombre visible", "Anzeigename")}
          </label>
          <input
            type="text"
            value={draft.display_name}
            onChange={(e) =>
              setDraft((prev) => ({
                ...prev,
                display_name: e.target.value,
              }))
            }
            placeholder={profile?.persona_name ?? pick("Pseudo Steam", "Steam name", "Nombre de Steam", "Steam-Name")}
            maxLength={32}
            className="w-full h-8 px-3 rounded-lg bg-white/[0.06] border border-white/10 text-xs text-white placeholder:text-white/30 focus:outline-none focus:border-white/30 transition"
          />
        </div>

        {/* Custom Status Text */}
        <div className="flex flex-col gap-1">
          <label className="text-[10px] font-medium uppercase tracking-wider text-white/45">
            {pick("Statut personnalisé", "Custom status", "Estado personalizado", "Eigener Status")}
          </label>
          <input
            type="text"
            value={draft.status_text}
            onChange={(e) =>
              setDraft((prev) => ({
                ...prev,
                status_text: e.target.value,
              }))
            }
            placeholder={pick("Automatique (Steam / Jeu actif)", "Automatic (Steam / Active game)", "Automático (Steam / Juego activo)", "Automatisch (Steam / Aktives Spiel)")}
            maxLength={48}
            className="w-full h-8 px-3 rounded-lg bg-white/[0.06] border border-white/10 text-xs text-white placeholder:text-white/30 focus:outline-none focus:border-white/30 transition"
          />
        </div>

        {/* Presence Mode Selector */}
        <div className="flex flex-col gap-1.5">
          <span className="text-[10px] font-medium uppercase tracking-wider text-white/45">
            {pick("Présence", "Presence", "Presencia", "Präsenz")}
          </span>
          <div className="flex flex-wrap gap-1">
            {STATUS_MODES.map((m) => {
              const active = draft.status_mode === m.id;
              return (
                <button
                  key={m.id}
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({
                      ...prev,
                      status_mode: m.id,
                    }))
                  }
                  className={`inline-flex items-center gap-1.5 px-2.5 h-6 rounded-full text-[11px] font-medium transition ${
                    active
                      ? "bg-accent text-zinc-950 font-semibold"
                      : "bg-white/[0.06] text-white/65 hover:text-white hover:bg-white/[0.12]"
                  }`}
                >
                  {m.id !== "auto" && (
                    <span
                      className={`w-1.5 h-1.5 rounded-full ${m.dot}`}
                    />
                  )}
                  <span>{modeLabel(m.id, pick)}</span>
                </button>
              );
            })}
          </div>
        </div>

        {/* Accent Ring Selector */}
        <div className="flex items-center justify-between gap-2 pt-0.5">
          <span className="text-[10px] font-medium uppercase tracking-wider text-white/45">
            {pick("Contour d'avatar", "Avatar ring", "Borde de avatar", "Avatar-Rahmen")}
          </span>
          <div className="flex items-center gap-1.5">
            {RING_SWATCHES.map((sw) => {
              const active = draft.accent_ring === sw.id;
              return (
                <button
                  key={sw.id}
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({
                      ...prev,
                      accent_ring: sw.id,
                    }))
                  }
                  title={ringLabel(sw.id, pick)}
                  aria-label={ringLabel(sw.id, pick)}
                  className={`w-5 h-5 rounded-full ${sw.bg} transition-transform ${
                    active
                      ? "ring-2 ring-white ring-offset-2 ring-offset-black scale-110"
                      : "opacity-75 hover:opacity-100"
                  }`}
                />
              );
            })}
          </div>
        </div>

        {/* Footer Actions */}
        <div className="flex items-center justify-between gap-2 pt-2 border-t border-white/10">
          <button
            type="button"
            disabled={savingProfile}
            onClick={() => void handleResetProfile()}
            className="inline-flex items-center gap-1.5 px-3 h-8 rounded-full bg-white/[0.06] hover:bg-white/[0.12] text-[11px] font-medium text-white/75 hover:text-white transition disabled:opacity-50"
          >
            <RotateCcw className="w-3 h-3" />
            <span>{pick("Réinitialiser", "Reset", "Restablecer", "Zurücksetzen")}</span>
          </button>

          <button
            type="button"
            disabled={savingProfile}
            onClick={() => void handleSaveProfile()}
            className="inline-flex items-center gap-1.5 px-4 h-8 rounded-full bg-white hover:bg-zinc-100 text-[11px] font-semibold text-zinc-950 transition disabled:opacity-50"
          >
            <Check className="w-3.5 h-3.5" />
            <span>
              {savingProfile
                ? pick("Enregistrement...", "Saving...", "Guardando...", "Speichern...")
                : pick("Enregistrer", "Save", "Guardar", "Speichern")}
            </span>
          </button>
        </div>
      </div>
              </>
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
