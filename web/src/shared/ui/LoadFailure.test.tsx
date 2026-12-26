import { render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { I18N_KEYS } from "../i18n/keys";
import { noteReachable } from "../session/session";
import { LoadFailure } from "./LoadFailure";

afterEach(() => noteReachable(true));

describe("LoadFailure", () => {
  it("shows the fallback of the screen for a failure without a code and offers a new try", () => {
    render(() => <LoadFailure failure={{ code: null }} fallback={I18N_KEYS.RULES_LOAD_FAILED} />);
    expect(screen.getByRole("alert").textContent).toContain("could not be");
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
  });

  it("says that the app cannot be reached once the status bar knows it", () => {
    noteReachable(false);
    render(() => <LoadFailure failure={{ code: null }} fallback={I18N_KEYS.RULES_LOAD_FAILED} />);
    expect(screen.getByRole("alert").textContent).toContain("No connection to CodeSkimr");
  });

  it("shows nothing without a failure", () => {
    render(() => <LoadFailure failure={null} fallback={I18N_KEYS.RULES_LOAD_FAILED} />);
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
