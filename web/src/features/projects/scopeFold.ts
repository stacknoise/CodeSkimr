import { createMemo, createSignal } from "solid-js";
import { searchTerms } from "../../shared/ui/textMatch";
import type { ScopeFolder } from "./scope";
import { foldable, visibleFolders } from "./scopeTree";

/** What the tree knows about folding: the folders that can be folded, the folded ones, whether a
 * search shows every hit unfolded, and the way to fold one folder. */
export interface FoldState {
  parents: Set<string>;
  folded: ReadonlySet<string>;
  searching: boolean;
  toggle: (path: string) => void;
}

/** The view of the folder tree: the search text, the folded folders and the rows they leave. */
export function useTreeView(folders: () => ScopeFolder[]) {
  const [search, setSearch] = createSignal("");
  const [folded, setFolded] = createSignal<ReadonlySet<string>>(new Set());
  const parents = createMemo(() => foldable(folders()));
  const terms = () => searchTerms(search());
  const fold: FoldState = {
    get parents() {
      return parents();
    },
    get folded() {
      return folded();
    },
    get searching() {
      return terms().length > 0;
    },
    toggle: (path) =>
      setFolded((now) => {
        const next = new Set(now);
        return next.delete(path) ? next : next.add(path);
      }),
  };
  return {
    search,
    setSearch,
    terms,
    fold,
    shown: () => visibleFolders(folders(), folded(), terms()),
    expandAll: () => setFolded(new Set<string>()),
    collapseAll: () => setFolded(new Set(parents())),
  };
}
