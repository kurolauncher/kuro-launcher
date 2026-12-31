import { useMemo, useState } from "react";
import { Pencil, Plus, Search, X } from "./icons";
import type { Game, GameCollection } from "../types";
import { useI18n } from "../lib/i18n";
import { newCollectionId } from "./CollectionMenu";

const GAME_DRAG = "application/x-kuro-game";
const CATEGORY_DRAG = "application/x-kuro-category";

interface LibraryView {
  id: string;
  label: string;
  count: number;
}

/**
 * Left column of the library: search, then the one thing to show (everything,
 * favorites, a store or a collection). On a collection, drop a game card on it to file the game there, drag collections to
 * reorder them, double-click to rename.
 */
export function CollectionSidebar({
  games,
  search,
  onSearch,
  libraryViews,
  storeViews,
  collections,
  active,
  onSelect,
  onChange,
  onDelete,
}: {
  games: Game[];
  search: string;
  onSearch: (text: string) => void;
  libraryViews: LibraryView[];
  storeViews: LibraryView[];
  collections: GameCollection[];
  active: string | null;
  onSelect: (id: string) => void;
  onChange: (next: GameCollection[]) => void;
  onDelete: (id: string) => void;
}) {
  const { pick } = useI18n();
  const [draft, setDraft] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<{ id: string; name: string } | null>(null);
  const [dropOn, setDropOn] = useState<string | null>(null);

  // Counts only games that are in the library right now (ids of removed games linger).
  const counts = useMemo(() => {
    const present = new Set(games.map((g) => g.id));
    return new Map(collections.map((c) => [c.id, c.game_ids.reduce((n, id) => n + Number(present.has(id)), 0)]));
  }, [games, collections]);

  const create = () => {
    const name = draft?.trim();
    setDraft(null);
    if (!name) return;
    const id = newCollectionId();
    onChange([...collections, { id, name, game_ids: [] }]);
    onSelect(id);
  };

  const rename = () => {
    if (!renaming) return;
    const name = renaming.name.trim();
    setRenaming(null);
    if (name) onChange(collections.map((c) => (c.id === renaming.id ? { ...c, name } : c)));
  };

  const drop = (target: GameCollection, e: React.DragEvent) => {
    setDropOn(null);
    const game = e.dataTransfer.getData(GAME_DRAG);
    const moved = e.dataTransfer.getData(CATEGORY_DRAG);
    e.preventDefault();
    if (game) {
      const { id } = JSON.parse(game) as { id: string };
      if (target.game_ids.includes(id)) return;
      onChange(collections.map((c) => (c.id === target.id ? { ...c, game_ids: [...c.game_ids, id] } : c)));
    } else if (moved && moved !== target.id) {
      const from = collections.find((c) => c.id === moved);
      if (!from) return;
      const rest = collections.filter((c) => c.id !== moved);
      rest.splice(rest.findIndex((c) => c.id === target.id), 0, from);
      onChange(rest);
    }
  };

  const row = (isActive: boolean, isDrop = false) =>
    `group/cat relative w-full h-9 pl-3 pr-2.5 rounded-xl flex items-center gap-2.5 text-sm text-left transition-colors ${
      isDrop
        ? "bg-white/15 text-white outline-dashed outline-2 outline-white/40"
        : isActive
          ? "bg-white/[0.12] text-white font-semibold"
          : "text-white/65 hover:text-white hover:bg-white/[0.06]"
    }`;

  const heading = (text: string) => <div className="px-3 pt-5 pb-1.5 text-xs font-semibold text-white/45">{text}</div>;
  const viewRow = (v: LibraryView) => (
    <button key={v.id} type="button" onClick={() => onSelect(v.id)} aria-pressed={active === v.id} className={row(active === v.id)}>
      <span className="flex-1 truncate">{v.label}</span>
      <span className="text-xs tabular-nums text-white/45">{v.count}</span>
    </button>
  );

  return (
    <aside className="sticky top-0 w-52 shrink-0 self-start max-h-[calc(100vh-84px)] overflow-y-auto no-scrollbar pt-5 pb-6">
      <label className="mb-4 h-10 px-3 rounded-xl bg-zinc-900 focus-within:bg-zinc-800 flex items-center gap-2.5 transition-colors">
        <Search className="w-4 h-4 text-white/45 shrink-0" />
        <input
          type="text"
          value={search}
          onChange={(e) => onSearch(e.target.value)}
          placeholder={pick("Rechercher", "Search", "Buscar", "Suchen", "Szukaj")}
          className="flex-1 min-w-0 bg-transparent text-sm text-white placeholder:text-white/45 focus:outline-none"
        />
        {search && (
          <button type="button" onClick={() => onSearch("")} aria-label={pick("Effacer", "Clear", "Borrar", "Löschen", "Wyczyść")} className="text-white/50 hover:text-white">
            <X className="w-3.5 h-3.5" />
          </button>
        )}
      </label>

      {libraryViews.map(viewRow)}
      {storeViews.length > 0 && heading(pick("Boutiques", "Stores", "Tiendas", "Stores", "Sklepy"))}
      {storeViews.map(viewRow)}
      {heading(pick("Collections", "Collections", "Colecciones", "Sammlungen", "Kolekcje"))}

      {collections.map((c) =>
        renaming?.id === c.id ? (
          <input
            key={c.id}
            autoFocus
            value={renaming.name}
            onChange={(e) => setRenaming({ id: c.id, name: e.target.value })}
            onBlur={rename}
            onKeyDown={(e) => {
              if (e.key === "Enter") rename();
              if (e.key === "Escape") setRenaming(null);
              e.stopPropagation();
            }}
            className="w-full h-9 px-3 rounded-xl bg-white/[0.08] text-sm text-white focus:outline-none"
          />
        ) : (
          <div
            key={c.id}
            role="button"
            tabIndex={0}
            draggable
            title={pick(
              "Double-clic pour renommer",
              "Double-click to rename",
              "Doble clic para renombrar",
              "Doppelklick zum Umbenennen",
              "Kliknij dwukrotnie, aby zmienić nazwę"
            )}
            onClick={() => onSelect(c.id)}
            onDoubleClick={() => setRenaming({ id: c.id, name: c.name })}
            onKeyDown={(e) => {
              if (e.key === "Enter") onSelect(c.id);
              if (e.key === "F2") setRenaming({ id: c.id, name: c.name });
            }}
            onDragStart={(e) => {
              e.dataTransfer.setData(CATEGORY_DRAG, c.id);
              e.dataTransfer.effectAllowed = "move";
            }}
            onDragOver={(e) => {
              const t = e.dataTransfer.types;
              if (!t.includes(GAME_DRAG) && !t.includes(CATEGORY_DRAG)) return;
              e.preventDefault();
              if (dropOn !== c.id) setDropOn(c.id);
            }}
            onDragLeave={() => setDropOn((d) => (d === c.id ? null : d))}
            onDrop={(e) => drop(c, e)}
            className={`${row(active === c.id, dropOn === c.id)} cursor-pointer`}
          >
            <span className="flex-1 truncate">{c.name}</span>
            <span className="text-xs tabular-nums text-white/45 group-hover/cat:opacity-0">{counts.get(c.id)}</span>
            <button
              type="button"
              tabIndex={-1}
              title={pick("Renommer", "Rename", "Renombrar", "Umbenennen", "Zmień nazwę")}
              onClick={(e) => {
                e.stopPropagation();
                setRenaming({ id: c.id, name: c.name });
              }}
              className="absolute right-8 w-5 h-5 rounded-full hidden group-hover/cat:flex items-center justify-center text-white/45 hover:text-white hover:bg-white/10"
            >
              <Pencil className="w-3 h-3" />
            </button>
            <button
              type="button"
              tabIndex={-1}
              title={pick("Supprimer la collection", "Delete collection", "Eliminar colección", "Sammlung löschen", "Usuń kolekcję")}
              onClick={(e) => {
                e.stopPropagation();
                if (active === c.id) onSelect("all");
                onDelete(c.id);
              }}
              className="absolute right-2 w-5 h-5 rounded-full hidden group-hover/cat:flex items-center justify-center text-white/45 hover:text-white hover:bg-white/10"
            >
              <X className="w-3 h-3" />
            </button>
          </div>
        )
      )}

      {draft === null ? (
        <button
          type="button"
          onClick={() => setDraft("")}
          className="mt-1 w-full h-9 px-3 rounded-xl flex items-center gap-2.5 text-sm text-white/45 hover:text-white hover:bg-white/[0.06] transition"
        >
          <Plus className="w-4 h-4" />
          {pick("Nouvelle collection", "New collection", "Nueva colección", "Neue Sammlung", "Nowa kolekcja")}
        </button>
      ) : (
        <input
          autoFocus
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={create}
          onKeyDown={(e) => {
            if (e.key === "Enter") create();
            if (e.key === "Escape") setDraft(null);
            e.stopPropagation();
          }}
          placeholder={pick("Nom de la collection", "Collection name", "Nombre de la colección", "Name der Sammlung", "Nazwa kolekcji")}
          className="mt-1 w-full h-9 px-3 rounded-xl bg-white/[0.08] text-sm text-white placeholder:text-white/35 focus:outline-none"
        />
      )}
      {collections.length > 0 && collections.every((c) => c.game_ids.length === 0) && (
        <p className="px-3 pt-3 text-[11px] leading-snug text-white/45">
          {pick(
            "Glissez un jeu sur une collection pour l'y ranger",
            "Drag a game onto a collection to file it",
            "Arrastra un juego a una colección para guardarlo",
            "Zieh ein Spiel auf eine Sammlung, um es einzuordnen",
            "Przeciągnij grę na kolekcję, aby ją dodać"
          )}
        </p>
      )}
    </aside>
  );
}
