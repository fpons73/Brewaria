import { Controller, useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";

import { Field } from "@/components/common/field";
import { RatingStars } from "@/components/common/rating-stars";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { COLNECT_PATTERN, itemFormSchema, type ItemFormValues } from "@/features/items/item-schema";
import { CONDITION_LABELS, ITEM_KIND_LABELS } from "@/lib/labels";
import type { Condition, ItemKind } from "@/lib/types";

type ItemFormProps = {
  defaultValues: ItemFormValues;
  submitting?: boolean;
  submitLabel: string;
  onSubmit: (values: ItemFormValues) => void;
  onCancel?: () => void;
};

type TextName = "name" | "colnectCode" | "year" | "quantity" | "estimatedValue" | "paidPrice" | "acquiredOn" | "sizeMm" | "shape" | "material";

/** Item attributes (05-UI-UX §2.4). */
export function ItemForm({ defaultValues, submitting = false, submitLabel, onSubmit, onCancel }: ItemFormProps) {
  const {
    register,
    control,
    handleSubmit,
    formState: { errors, isDirty },
  } = useForm<ItemFormValues>({ resolver: zodResolver(itemFormSchema), defaultValues });
  const colnect = useWatch({ control, name: "colnectCode" });
  const colnectWarning =
    colnect.trim() !== "" && !COLNECT_PATTERN.test(colnect.trim().toUpperCase())
      ? "No sigue el formato habitual (p. ej. ES-CAP-123); se guardará igualmente."
      : undefined;

  const text = (
    name: TextName,
    label: string,
    options: { type?: string; inputMode?: "decimal" | "numeric"; className?: string } = {},
  ) => (
    <Field label={label} error={errors[name]?.message} className={options.className}>
      {(aria) => (
        <Input {...aria} {...register(name)} type={options.type ?? "text"} inputMode={options.inputMode} autoComplete="off" />
      )}
    </Field>
  );

  return (
    <form noValidate onSubmit={handleSubmit(onSubmit)} aria-label="Pieza" className="flex flex-col gap-4">
      <fieldset disabled={submitting} className="grid grid-cols-2 gap-4">
        <Field label="Tipo" required error={errors.kind?.message}>
          {(aria) => (
            <Controller
              control={control}
              name="kind"
              render={({ field }) => (
                <Select value={field.value} onValueChange={(v) => field.onChange(v as ItemKind)}>
                  <SelectTrigger {...aria} className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {(Object.keys(ITEM_KIND_LABELS) as ItemKind[]).map((kind) => (
                      <SelectItem key={kind} value={kind}>
                        {ITEM_KIND_LABELS[kind]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
          )}
        </Field>
        {text("name", "Nombre o descripción")}
        <Field label="Código Colnect" error={errors.colnectCode?.message}>
          {(aria) => (
            <>
              <Input {...aria} {...register("colnectCode")} autoComplete="off" className="uppercase" />
              {colnectWarning && <p className="text-xs text-amber-600 dark:text-amber-400">{colnectWarning}</p>}
            </>
          )}
        </Field>
        {text("year", "Año", { inputMode: "numeric" })}
        {text("quantity", "Cantidad", { inputMode: "numeric" })}
        <Field label="Estado" error={errors.condition?.message}>
          {(aria) => (
            <Controller
              control={control}
              name="condition"
              render={({ field }) => (
                <Select
                  value={field.value || "__none__"}
                  onValueChange={(v) => field.onChange(v === "__none__" ? "" : (v as Condition))}
                >
                  <SelectTrigger {...aria} className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="__none__">Sin indicar</SelectItem>
                    {(Object.keys(CONDITION_LABELS) as Condition[]).map((c) => (
                      <SelectItem key={c} value={c}>
                        {CONDITION_LABELS[c]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
          )}
        </Field>
        {text("estimatedValue", "Valor estimado (€)", { inputMode: "decimal" })}
        {text("paidPrice", "Precio pagado (€)", { inputMode: "decimal" })}
        {text("acquiredOn", "Fecha de adquisición", { type: "date" })}
        {text("sizeMm", "Tamaño (mm)", { inputMode: "decimal" })}
        {text("shape", "Forma")}
        {text("material", "Material")}
        <div className="flex flex-col gap-1.5">
          <span className="text-sm leading-none font-medium">Valoración</span>
          <Controller
            control={control}
            name="rating"
            render={({ field }) => <RatingStars value={field.value} onChange={field.onChange} />}
          />
        </div>
        <Field label="Notas" className="col-span-2">
          {(aria) => <Textarea {...aria} {...register("notes")} rows={3} />}
        </Field>
      </fieldset>
      <div className="flex justify-end gap-2">
        {onCancel && (
          <Button type="button" variant="outline" onClick={onCancel}>
            Cancelar
          </Button>
        )}
        <Button type="submit" disabled={submitting || (!isDirty && !onCancel)}>
          {submitting ? "Guardando…" : submitLabel}
        </Button>
      </div>
    </form>
  );
}
