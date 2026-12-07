import { useEffect } from "react";
import { NavLink, Outlet } from "react-router";
import {
  Beer,
  Images,
  LayoutDashboard,
  Settings,
  Tags,
  Trash2,
  Upload,
  Lock,
} from "lucide-react";
import { toast } from "sonner";

import { StatusBar } from "@/components/layout/status-bar";
import { ThemeToggle } from "@/components/layout/theme-toggle";
import { useAppInfo } from "@/features/settings/queries";
import { cn } from "@/lib/utils";

const NAV = [
  { to: "/", label: "Panel", icon: LayoutDashboard, end: true },
  { to: "/beers", label: "Cervezas", icon: Beer },
  { to: "/items", label: "Piezas", icon: Tags },
  { to: "/gallery", label: "Galería", icon: Images },
  { to: "/import", label: "Importar", icon: Upload },
  { to: "/trash", label: "Papelera", icon: Trash2 },
  { to: "/settings", label: "Ajustes", icon: Settings },
];

/** Header + sidebar shell (05-UI-UX §1). */
/** Messages from the start (restore applied or undone) are shown once per session. */
let startupNoticesShown = false;

export function AppLayout() {
  const info = useAppInfo();
  const readOnly = info.data?.readOnly;

  useEffect(() => {
    if (!info.data || startupNoticesShown) return;
    startupNoticesShown = true;
    if (info.data.restoredFrom) {
      toast.success("Backup restaurado", {
        description: `Los datos anteriores están en ${info.data.restoredFrom}`,
        duration: 10_000,
      });
    }
    if (info.data.startupWarning) toast.error(info.data.startupWarning, { duration: Infinity });
  }, [info.data]);

  return (
    <div className="flex h-screen flex-col bg-background text-foreground">
      <header className="flex h-12 shrink-0 items-center gap-4 border-b px-4">
        <span className="font-semibold tracking-tight">Brewaria</span>
        <div className="ml-auto">
          <ThemeToggle />
        </div>
      </header>
      {readOnly && (
        <div
          role="alert"
          className="flex shrink-0 items-center gap-2 border-b bg-muted px-4 py-2 text-sm"
        >
          <Lock className="size-4" aria-hidden />
          Otra instancia tiene la base abierta: modo solo lectura
        </div>
      )}
      <div className="flex min-h-0 flex-1">
        <nav aria-label="Principal" className="w-48 shrink-0 border-r p-2">
          <ul className="flex flex-col gap-0.5">
            {NAV.map(({ to, label, icon: Icon, end }) => (
              <li key={to}>
                <NavLink
                  to={to}
                  end={end}
                  className={({ isActive }) =>
                    cn(
                      "flex items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
                      isActive && "bg-muted font-medium",
                    )
                  }
                >
                  <Icon aria-hidden className="size-4" />
                  {label}
                </NavLink>
              </li>
            ))}
          </ul>
        </nav>
        <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-auto p-6">
          <Outlet />
        </main>
      </div>
      <StatusBar readOnly={readOnly} />
    </div>
  );
}
