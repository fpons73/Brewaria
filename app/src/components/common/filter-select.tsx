import type { ReactNode } from "react";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

const ALL = "__all__";

export type FilterOption = { value: string; label: ReactNode; text?: string };

/** Select whose first option clears the filter (`value` becomes `undefined`). */
export function FilterSelect({
  label,
  allLabel,
  value,
  options,
  onChange,
  className = "w-44",
}: {
  label: string;
  allLabel: string;
  value: string | undefined;
  options: FilterOption[];
  onChange: (value: string | undefined) => void;
  className?: string;
}) {
  return (
    <Select value={value ?? ALL} onValueChange={(next) => onChange(next === ALL ? undefined : next)}>
      <SelectTrigger aria-label={label} className={className}>
        <SelectValue placeholder={allLabel} />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={ALL}>{allLabel}</SelectItem>
        {options.map((option) => (
          <SelectItem key={option.value} value={option.value} textValue={option.text}>
            {option.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
