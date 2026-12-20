import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { resetLanguageColors, languageColor } from "../../shared/theme/languageColors";
import { LanguageColorsPanel } from "./LanguageColorsPanel";

beforeEach(() => resetLanguageColors());

describe("LanguageColorsPanel", () => {
  it("is a box that is folded by default", () => {
    render(() => <LanguageColorsPanel />);
    const box = screen.getByText(/language colou?rs/i).closest("details")!;
    expect(box.open).toBe(false);
  });

  it("sets the colour of a language and takes it back", () => {
    render(() => <LanguageColorsPanel />);
    const field = screen.getByLabelText(/Rust/);
    fireEvent.input(field, { target: { value: "#112233" } });
    expect(languageColor("rust")).toBe("#112233");
    const row = field.closest("li")!;
    fireEvent.click(within(row).getByRole("button"));
    expect(languageColor("rust")).toBeUndefined();
  });
});
