import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { BackButton } from "./BackButton";
import { withdrawBack } from "./sequence";

describe("BackButton", () => {
  it("is greyed while there is no jump, and gone where the page withdraws it", () => {
    render(() => <BackButton />);
    expect((screen.getByRole("button", { name: "Back" }) as HTMLButtonElement).disabled).toBe(true);
    withdrawBack();
    expect(screen.queryByRole("button", { name: "Back" })).toBeNull();
  });
});
