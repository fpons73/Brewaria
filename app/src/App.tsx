import { Button } from "@/components/ui/button";
import { ThemeToggle } from "@/components/layout/theme-toggle";

function App() {
  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-6 bg-background text-foreground">
      <div className="absolute top-4 right-4">
        <ThemeToggle />
      </div>
      <h1 className="text-4xl font-semibold tracking-tight">Brewaria</h1>
      <p className="text-muted-foreground">Catálogo de etiquetas, chapas y posavasos de cerveza</p>
      <Button>Empezar</Button>
    </main>
  );
}

export default App;
