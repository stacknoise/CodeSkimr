import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { ChoiceSelect } from "./ChoiceSelect";

const OPTIONS = [
  { id: "b", text: "Beta" },
  { id: "a", text: "Alpha" },
  { id: "c", text: "Gamma", off: "Needs the module level" },
];

function texts(): string[] {
  return screen.getAllByRole("option").map((option) => option.textContent ?? "");
}

describe("ChoiceSelect", () => {
  it("sorts the choices alphabetically", () => {
    render(() => <ChoiceSelect label="Pick" options={OPTIONS} value="a" onChange={() => {}} />);
    expect(texts()).toEqual(["Alpha", "Beta", "Gamma"]);
  });

  it("keeps the given order when it is named", () => {
    render(() => (
      <ChoiceSelect ordered label="Pick" options={OPTIONS} value="a" onChange={() => {}} />
    ));
    expect(texts()).toEqual(["Beta", "Alpha", "Gamma"]);
  });

  it("greys out a choice and says why on the dropdown", () => {
    render(() => <ChoiceSelect label="Pick" options={OPTIONS} value="a" onChange={() => {}} />);
    expect(screen.getByRole("option", { name: "Gamma" })).toBeDisabled();
    expect(screen.getByRole("combobox")).toHaveAttribute(
      "title",
      "Gamma: Needs the module level",
    );
  });

  it("gives the id of the chosen entry", () => {
    const onChange = vi.fn();
    render(() => <ChoiceSelect label="Pick" options={OPTIONS} value="a" onChange={onChange} />);
    fireEvent.change(screen.getByLabelText("Pick"), { target: { value: "b" } });
    expect(onChange).toHaveBeenCalledWith("b");
  });
});
