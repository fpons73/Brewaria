import { createHashRouter } from "react-router";

import { AppLayout } from "@/components/layout/app-layout";
import { BeerDetailPage } from "@/features/beers/beer-detail-page";
import { BeersPage } from "@/features/beers/beers-page";
import { GalleryPage } from "@/features/gallery/gallery-page";
import { ImportPage } from "@/features/import/import-page";
import { ItemDetailPage } from "@/features/items/item-detail-page";
import { ItemsPage } from "@/features/items/items-page";
import { TrashPage } from "@/features/trash/trash-page";
import { SettingsPage } from "@/features/settings/settings-page";
import { StatsPage } from "@/features/stats/stats-page";
import { PlaceholderPage } from "@/routes/placeholder-page";
import { RouteError } from "@/routes/route-error";

/** Routes of 05-UI-UX §1. Hash routing: the WebView serves a single `index.html`. */
export const router = createHashRouter([
  {
    element: <AppLayout />,
    errorElement: <RouteError />,
    children: [
      { index: true, element: <StatsPage /> },
      { path: "beers", element: <BeersPage /> },
      { path: "beers/:id", element: <BeerDetailPage /> },
      { path: "items", element: <ItemsPage /> },
      { path: "items/:id", element: <ItemDetailPage /> },
      { path: "gallery", element: <GalleryPage /> },
      { path: "import", element: <ImportPage /> },
      { path: "trash", element: <TrashPage /> },
      { path: "settings", element: <SettingsPage /> },
      { path: "*", element: <PlaceholderPage title="Página no encontrada" phase="—" /> },
    ],
  },
]);
