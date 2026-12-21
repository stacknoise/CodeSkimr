import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { ThirdPartyPanel } from "./ThirdPartyPanel";

const FILE = {
  schema: 1,
  groups: [
    {
      id: "a",
      license: "MIT",
      composed: false,
      text: "MIT License\n\nCopyright (c) 2019 Axum Contributors\n\nPermission is hereby granted",
      packages: [{ name: "axum", version: "0.8.9", kind: "rust" }],
    },
    {
      id: "b",
      license: "Zlib",
      composed: true,
      text: "zlib License\nCopyright (c) the authors of adler2",
      packages: [{ name: "adler2", version: "2.0.0", kind: "rust" }],
    },
  ],
};

beforeEach(() => setLanguage("en"));
afterEach(() => vi.unstubAllGlobals());

describe("ThirdPartyPanel", () => {
  it("shows the groups, folds the text and opens it on request", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: true, json: async () => FILE }));
    render(() => <ThirdPartyPanel />);
    expect(await screen.findByText("2 libraries, 2 licence texts")).toBeInTheDocument();
    expect(screen.getByText("axum 0.8.9")).toBeInTheDocument();
    expect(screen.queryByText(/Permission is hereby granted/)).toBeNull();
    fireEvent.click(screen.getAllByRole("button", { name: "Show text" })[0] as HTMLElement);
    expect(screen.getByText(/Permission is hereby granted/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Hide text" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });

  it("starts folded and tells when the search finds nothing", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: true, json: async () => FILE }));
    render(() => <ThirdPartyPanel />);
    await screen.findByText("axum 0.8.9");
    expect(screen.getAllByRole("button", { name: "Show text" })[0]).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "nothing like it" } });
    expect(screen.getByText("No data available")).toBeInTheDocument();
  });

  it("saves the notices as a file", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: true, json: async () => FILE }));
    const create = vi.fn(() => "blob:notices");
    const revoke = vi.fn();
    vi.stubGlobal("URL", { createObjectURL: create, revokeObjectURL: revoke });
    const click = vi
      .spyOn(HTMLAnchorElement.prototype, "click")
      .mockImplementation(() => undefined);
    vi.useFakeTimers({ toFake: ["setTimeout"] });
    render(() => <ThirdPartyPanel />);
    await vi.waitFor(() =>
      expect(screen.getByRole("button", { name: "Save as file" })).toBeEnabled(),
    );
    fireEvent.click(screen.getByRole("button", { name: "Save as file" }));
    expect(create).toHaveBeenCalledOnce();
    expect(click).toHaveBeenCalledOnce();
    expect(revoke).not.toHaveBeenCalled();
    vi.runAllTimers();
    expect(revoke).toHaveBeenCalledWith("blob:notices");
    vi.useRealTimers();
    click.mockRestore();
  });

  it("says that a composed text is the standard text", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: true, json: async () => FILE }));
    render(() => <ThirdPartyPanel />);
    await screen.findByText("adler2 2.0.0");
    fireEvent.click(screen.getAllByRole("button", { name: "Show text" })[1] as HTMLElement);
    expect(screen.getByText(/has no licence file of its own/)).toBeInTheDocument();
  });

  it("narrows the groups by the search text", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: true, json: async () => FILE }));
    render(() => <ThirdPartyPanel />);
    await screen.findByText("axum 0.8.9");
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "adler" } });
    expect(screen.queryByText("axum 0.8.9")).toBeNull();
    expect(screen.getByText("adler2 2.0.0")).toBeInTheDocument();
  });

  it("tells when the file cannot be read and offers nothing to save", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: false }));
    render(() => <ThirdPartyPanel />);
    await waitFor(() =>
      expect(screen.getByText("The list of licences could not be read.")).toBeInTheDocument(),
    );
    expect(screen.getByRole("button", { name: "Save as file" })).toBeDisabled();
  });
});
