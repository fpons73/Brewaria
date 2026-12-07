import { useForm, Controller } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";

import { Field } from "@/components/common/field";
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
import { FORMAT_LABELS } from "@/lib/labels";
import type { BeerFormat } from "@/lib/types";
import { beerFormSchema, type BeerFormValues } from "@/features/beers/beer-schema";

type BeerFormProps = {
  defaultValues: BeerFormValues;
  countries: string[];
  breweries: string[];
  families: string[];
  submitting?: boolean;
  submitLabel: string;
  onSubmit: (values: BeerFormValues) => void;
  onCancel: () => void;
};

type TextFieldName = Exclude<keyof BeerFormValues, "format">;

/** Presentational beer form; the container decides whether it creates or updates. */
export function BeerForm({
  defaultValues,
  countries,
  breweries,
  families,
  submitting = false,
  submitLabel,
  onSubmit,
  onCancel,
}: BeerFormProps) {
  const {
    register,
    control,
    handleSubmit,
    formState: { errors },
  } = useForm<BeerFormValues>({ resolver: zodResolver(beerFormSchema), defaultValues });

  const text = (
    name: TextFieldName,
    label: string,
    options: { required?: boolean; list?: string; type?: string; className?: string; inputMode?: "decimal" | "numeric" } = {},
  ) => (
    <Field label={label} required={options.required} error={errors[name]?.message} className={options.className}>
      {(aria) => (
        <Input
          {...aria}
          {...register(name)}
          type={options.type ?? "text"}
          list={options.list}
          inputMode={options.inputMode}
          autoComplete="off"
        />
      )}
    </Field>
  );

  return (
    <form
      noValidate
      onSubmit={handleSubmit(onSubmit)}
      className="flex min-h-0 flex-1 flex-col"
      aria-label="Cerveza"
    >
      <datalist id="beer-form-countries">
        {countries.map((c) => (
          <option key={c} value={c} />
        ))}
      </datalist>
      <datalist id="beer-form-breweries">
        {breweries.map((b) => (
          <option key={b} value={b} />
        ))}
      </datalist>
      <datalist id="beer-form-families">
        {families.map((f) => (
          <option key={f} value={f} />
        ))}
      </datalist>

      <fieldset disabled={submitting} className="grid min-h-0 flex-1 grid-cols-2 content-start gap-4 overflow-y-auto px-4 pb-4">
        {text("name", "Nombre", { required: true, className: "col-span-2" })}
        {text("breweryName", "Cervecería", { required: true, list: "beer-form-breweries" })}
        {text("countryName", "País", { required: true, list: "beer-form-countries" })}
        <Field label="Formato" required error={errors.format?.message}>
          {(aria) => (
            <Controller
              control={control}
              name="format"
              render={({ field }) => (
                <Select
                  value={field.value || undefined}
                  onValueChange={(value) => field.onChange(value as BeerFormat)}
                >
                  <SelectTrigger {...aria} className="w-full" onBlur={field.onBlur}>
                    <SelectValue placeholder="Elige un formato" />
                  </SelectTrigger>
                  <SelectContent>
                    {(Object.keys(FORMAT_LABELS) as BeerFormat[]).map((format) => (
                      <SelectItem key={format} value={format}>
                        {FORMAT_LABELS[format]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
          )}
        </Field>
        {text("volumeMl", "Volumen (ml)", { inputMode: "numeric" })}
        {text("region", "Región")}
        {text("city", "Ciudad")}
        {text("collaboration", "Colaboración", { className: "col-span-2" })}

        <h3 className="col-span-2 mt-2 text-sm font-medium text-muted-foreground">Estilo</h3>
        {text("family", "Familia", { list: "beer-form-families" })}
        {text("bjcpStyle", "Estilo BJCP")}
        {text("fermentation", "Fermentación")}
        {text("styleOrigin", "Origen del estilo")}
        {text("labelStyle", "Estilo según etiqueta", { className: "col-span-2" })}
        {text("abv", "ABV (%)", { inputMode: "decimal" })}
        {text("ibu", "IBU", { inputMode: "decimal" })}
        {text("smr", "SRM", { inputMode: "decimal" })}
        {text("glassware", "Vajilla")}

        <h3 className="col-span-2 mt-2 text-sm font-medium text-muted-foreground">Cata</h3>
        {text("price", "Precio (€)", { inputMode: "decimal" })}
        {text("bestBefore", "Consumo preferente", { type: "date" })}
        {text("drankAt", "Fecha de cata", { type: "date" })}
        {text("ratingMine", "Mi nota (1–5)", { inputMode: "decimal" })}
        {text("ratingRt", "Nota RateBeer", { inputMode: "decimal" })}
        {text("ratingUt", "Nota Untappd", { inputMode: "decimal" })}
        {text("ratingBa", "Nota BeerAdvocate", { inputMode: "decimal" })}
        {text("ratingAvg", "Nota media", { inputMode: "decimal" })}
        {text("ratingStyle", "Nota del estilo", { inputMode: "decimal" })}
        <Field label="Notas de cata" error={errors.notes?.message} className="col-span-2">
          {(aria) => <Textarea {...aria} {...register("notes")} rows={4} />}
        </Field>
      </fieldset>

      <div className="flex justify-end gap-2 border-t p-4">
        <Button type="button" variant="outline" onClick={onCancel}>
          Cancelar
        </Button>
        <Button type="submit" disabled={submitting}>
          {submitting ? "Guardando…" : submitLabel}
        </Button>
      </div>
    </form>
  );
}
