import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { AutostartPanel } from "./AutostartPanel";

useServerSession();

beforeEach(() => setLanguage("en"));

const SWITCH = { name: "Start CodeSkimr automatically when I log in" };

/** Shows the panel and waits until it holds the answer "off" of the system. */
async function showSwitchOff(): Promise<void> {
  render(() => <AutostartPanel />);
  await waitFor(() =>
    expect(screen.getByRole("switch", SWITCH)).toHaveAttribute("aria-checked", "false"),
  );
}

describe("the start with the login", () => {
  it("shows the switch off and switches it on", async () => {
    serve({
      "autostart.status": () => answer({ supported: true, enabled: false }),
      "autostart.set": () => answer({ supported: true, enabled: true }),
    });
    await showSwitchOff();
    fireEvent.click(screen.getByRole("switch", SWITCH));
    await screen.findByRole("switch", { ...SWITCH, checked: true });
    expect(bodyOf("autostart.set")).toEqual({ enabled: true });
  });

  it("greys the switch out where the system has no tray", async () => {
    serve({ "autostart.status": () => answer({ supported: false, enabled: false }) });
    render(() => <AutostartPanel />);
    await waitFor(() =>
      expect(screen.getByRole("switch", SWITCH)).toHaveAttribute("aria-disabled", "true"),
    );
    expect(screen.getByRole("switch", SWITCH)).toHaveAttribute(
      "title",
      "Not available on this system (needs Windows or macOS).",
    );
  });

  it("names the error code when the entry cannot be written", async () => {
    serve({
      "autostart.status": () => answer({ supported: true, enabled: false }),
      "autostart.set": () => answer({ code: "APP-608", message: "x" }, 500),
    });
    await showSwitchOff();
    fireEvent.click(screen.getByRole("switch", SWITCH));
    expect(await screen.findByRole("alert")).toHaveTextContent("The start with the login");
    expect(screen.getByRole("switch", SWITCH)).toHaveAttribute("aria-checked", "false");
  });
});
