import { Construction } from "lucide-react";

import { EmptyState } from "@/components/common/empty-state";
import { PageHeader } from "@/components/layout/page-header";

/** Screens planned for later phases of the roadmap. */
export function PlaceholderPage({ title, phase }: { title: string; phase: string }) {
  return (
    <>
      <PageHeader title={title} />
      <EmptyState icon={<Construction />} title="Próximamente" description={`Esta pantalla llega en la ${phase}.`} />
    </>
  );
}
