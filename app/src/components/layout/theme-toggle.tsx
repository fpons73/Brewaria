import { Monitor, Moon, Sun } from "lucide-react";

import { Button } from "@/components/ui/button";
import { applyTheme, useTheme, type Theme } from "@/lib/theme";

const NEXT: Record<Theme, Theme> = { light: "dark", dark: "system", system: "light" };
const LABEL: Record<Theme, string> = { light: "Tema claro", dark: "Tema oscuro", system: "Tema del sistema" };

export function ThemeToggle() {
  const theme = useTheme();
  const Icon = theme === "light" ? Sun : theme === "dark" ? Moon : Monitor;

  return (
    <Button
      variant="outline"
      size="icon"
      aria-label={`${LABEL[theme]} (cambiar)`}
      title={LABEL[theme]}
      onClick={() => applyTheme(NEXT[theme])}
    >
      <Icon />
    </Button>
  );
}
