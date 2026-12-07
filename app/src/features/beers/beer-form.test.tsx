import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import { BeerForm } from "@/features/beers/beer-form";
import { EMPTY_BEER_FORM } from "@/features/beers/beer-schema";

function renderForm(onSubmit = vi.fn()) {
  render(
    <BeerForm
      defaultValues={EMPTY_BEER_FORM}
      countries={["España"]}
      breweries={["Mahou"]}
      families={[]}
      submitLabel="Crear cerveza"
      onSubmit={onSubmit}
      onCancel={vi.fn()}
    />,
  );
  return onSubmit;
}

describe("BeerForm (T3.4)", () => {
  it("does not save without name, brewery, country and format", async () => {
    const onSubmit = renderForm();

    await userEvent.click(screen.getByRole("button", { name: "Crear cerveza" }));

    expect(await screen.findByText("El nombre es obligatorio")).toBeInTheDocument();
    expect(screen.getByText("La cervecería es obligatoria")).toBeInTheDocument();
    expect(screen.getByText("El país es obligatorio")).toBeInTheDocument();
    expect(screen.getByText("El formato es obligatorio")).toBeInTheDocument();
    expect(onSubmit).not.toHaveBeenCalled();
  });

  it("marks the invalid name field for assistive technology", async () => {
    renderForm();
    await userEvent.click(screen.getByRole("button", { name: "Crear cerveza" }));
    const name = screen.getByRole("textbox", { name: /Nombre/ });
    expect(name).toHaveAttribute("aria-invalid", "true");
    expect(name).toHaveAccessibleDescription("El nombre es obligatorio");
  });
});
