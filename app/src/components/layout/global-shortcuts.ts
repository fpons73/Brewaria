import { useEffect, useRef } from "react";
import { useLocation, useNavigate } from "react-router";
import { toast } from "sonner";

import { useRunBackup } from "@/features/settings/queries";
import { matchShortcut, type ShortcutAction } from "@/lib/shortcuts";

/** Global shortcuts of 05-UI-UX §5. New items need a beer, so Ctrl+Shift+N works on a beer page. */
export function useGlobalShortcuts({ openSearch, readOnly }: { openSearch: () => void; readOnly: boolean }) {
  const navigate = useNavigate();
  const location = useLocation();
  const backup = useRunBackup(true);

  const handle = useRef<(action: ShortcutAction) => void>(() => undefined);
  handle.current = (action) => {
    switch (action) {
      case "search":
        openSearch();
        break;
      case "newBeer":
        void navigate("/beers?new=1");
        break;
      case "newItem":
        if (/^\/beers\/\d+$/.test(location.pathname)) {
          void navigate(`${location.pathname}?newItem=1`);
        } else {
          toast.info("Abre una cerveza para añadirle una pieza");
          void navigate("/beers");
        }
        break;
      case "import":
        void navigate("/import");
        break;
      case "backup":
        if (readOnly) toast.error("Modo solo lectura: no se pueden hacer backups");
        else if (!backup.isPending) backup.mutate();
        break;
    }
  };

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const action = matchShortcut(event);
      if (!action) return;
      event.preventDefault();
      handle.current(action);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
}
