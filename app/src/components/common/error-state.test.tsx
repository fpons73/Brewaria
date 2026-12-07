import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import { ErrorState } from "@/components/common/error-state";

describe("ErrorState", () => {
  it("shows the command error and retries", async () => {
    const retry = vi.fn();
    render(<ErrorState error={{ code: "DB", message: "database is locked" }} onRetry={retry} />);
    expect(screen.getByText("database is locked (DB)")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(retry).toHaveBeenCalledOnce();
  });
});
