import { Star } from "lucide-react";

import { cn } from "@/lib/utils";

type RatingStarsProps = {
  value: number | null | undefined;
  /** When set, the stars are buttons; clicking the current value clears it. */
  onChange?: (value: number | null) => void;
  label?: string;
};

/** 1–5 rating. Read-only by default; editable when `onChange` is given. */
export function RatingStars({ value, onChange, label = "Valoración" }: RatingStarsProps) {
  const current = value ?? 0;
  return (
    <div className="inline-flex items-center gap-0.5" role={onChange ? "radiogroup" : "img"} aria-label={onChange ? label : `${label}: ${value ?? "sin valorar"} de 5`}>
      {[1, 2, 3, 4, 5].map((star) => {
        const filled = star <= Math.round(current);
        const icon = (
          <Star
            aria-hidden
            className={cn(
              "size-4",
              filled ? "fill-amber-400 text-amber-400" : "text-muted-foreground/40",
            )}
          />
        );
        if (!onChange) return <span key={star}>{icon}</span>;
        return (
          <button
            key={star}
            type="button"
            role="radio"
            aria-checked={star === current}
            aria-label={`${star} de 5`}
            className="rounded-sm p-0.5 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
            onClick={() => onChange(star === current ? null : star)}
          >
            {icon}
          </button>
        );
      })}
    </div>
  );
}
