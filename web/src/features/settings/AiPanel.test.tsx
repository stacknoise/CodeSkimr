import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { AiStatus } from "../explain/aiSetup";
import { AiPanel, isUsable } from "./AiPanel";

const KEY = "sk-ant-CANARY7f3a91c2d85e4b06a1f9";

function status(part: Partial<AiStatus> = {}): AiStatus {
  return {
    enabled: false,
    provider: "anthropic",
    anthropic_model: "claude-sonnet-5-5",
    local_endpoint: "http://127.0.0.1:11434",
    local_model: "llama3.2",
    key_stored: false,
    ready: false,
    max_chars: 20000,
    cached_answers: 0,
    timeout_seconds: 60,
    max_output_tokens: 4096,
    ...part,
  };
}

useServerSession();

describe("the settings of the AI explanation", () => {
  it("accepts only an address that points to this computer", () => {
    expect(isUsable(status())).toBe(true);
    expect(isUsable(status({ local_endpoint: "http://localhost:11434" }))).toBe(true);
    expect(
      isUsable(status({ provider: "local", local_endpoint: "http://203.0.113.9:11434" })),
    ).toBe(false);
    expect(isUsable(status({ provider: "local", local_endpoint: "not an address" }))).toBe(false);
    expect(isUsable(status({ local_model: " ", provider: "local" }))).toBe(false);
    expect(isUsable(status({ local_endpoint: "nope" }))).toBe(true);
  });

  it("saves the choices the user made", async () => {
    serve({
      "explain_ai.status": () => answer(status()),
      "explain_ai.save": () => answer(status()),
    });
    render(() => <AiPanel />);
    fireEvent.click(await screen.findByRole("switch", { name: /Allow the AI explanation/ }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Saved.")).toBeInTheDocument();
    expect(bodyOf("explain_ai.save")).toMatchObject({ enabled: true, provider: "anthropic" });
    // The server refuses a field that is not a choice (it has `deny_unknown_fields`).
    expect(Object.keys(bodyOf("explain_ai.save")).sort()).toEqual([
      "anthropic_model",
      "enabled",
      "local_endpoint",
      "local_model",
      "max_output_tokens",
      "provider",
      "timeout_seconds",
    ]);
  });

  it.each([
    ["Wait", "2", "300", { timeout_seconds: 300 }],
    ["Longest answer", "100", "8000", { max_output_tokens: 8000 }],
  ])(
    "saves %s and refuses a value that the server would refuse",
    async (label, bad, good, sent) => {
      serve({
        "explain_ai.status": () => answer(status()),
        "explain_ai.save": () => answer(status()),
      });
      render(() => <AiPanel />);
      const field = await screen.findByLabelText(label);
      fireEvent.input(field, { target: { value: bad } });
      fireEvent.click(screen.getByRole("button", { name: "Save" }));
      expect(await screen.findByRole("alert")).toBeInTheDocument();
      const saved = fetchMock.mock.calls.some(([path]) => String(path).endsWith("explain_ai.save"));
      expect(saved).toBe(false);
      fireEvent.input(field, { target: { value: good } });
      fireEvent.click(screen.getByRole("button", { name: "Save" }));
      expect(await screen.findByText("Saved.")).toBeInTheDocument();
      expect(bodyOf("explain_ai.save")).toMatchObject(sent);
    },
  );

  it("refuses an address outside this computer without asking the server", async () => {
    serve({ "explain_ai.status": () => answer(status({ provider: "local" })) });
    render(() => <AiPanel />);
    await waitFor(() =>
      expect(screen.getByRole("combobox", { name: "Provider" })).toHaveValue("local"),
    );
    const address = screen.getByDisplayValue("http://127.0.0.1:11434");
    fireEvent.input(address, { target: { value: "http://203.0.113.9:11434" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("point to this computer");
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("explain_ai.save"))).toBe(
      false,
    );
  });

  it("sends the key once and never shows it again", async () => {
    serve({
      "explain_ai.status": () => answer(status()),
      "explain_ai.key_set": () => answer(status({ key_stored: true })),
    });
    const { container } = render(() => <AiPanel />);
    fireEvent.click(await screen.findByRole("button", { name: "Enter key" }));
    const field = screen.getByLabelText("New API key") as HTMLInputElement;
    expect(field.type).toBe("password");
    fireEvent.input(field, { target: { value: KEY } });
    fireEvent.click(screen.getByRole("button", { name: "Store key" }));
    await waitFor(() => expect(screen.getByText("stored in the key store")).toBeInTheDocument());
    expect(bodyOf("explain_ai.key_set")).toEqual({ key: KEY });
    expect(container.innerHTML).not.toContain(KEY);
  });

  it("forgets the kept explanations", async () => {
    serve({
      "explain_ai.status": () => answer(status({ cached_answers: 3 })),
      "explain_ai.cache_clear": () => answer(status({ cached_answers: 0 })),
    });
    render(() => <AiPanel />);
    expect(await screen.findByText("3 kept")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Forget them" }));
    expect(await screen.findByText("0 kept")).toBeInTheDocument();
  });

  it("removes the stored key", async () => {
    serve({
      "explain_ai.status": () => answer(status({ key_stored: true })),
      "explain_ai.key_delete": () => answer(status()),
    });
    render(() => <AiPanel />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove" }));
    expect(await screen.findByText("no key stored yet")).toBeInTheDocument();
  });

  it("shows only the fields of the chosen provider and changes them with the dropdown", async () => {
    serve({ "explain_ai.status": () => answer(status()) });
    render(() => <AiPanel />);
    expect(await screen.findByRole("button", { name: "Enter key" })).toBeInTheDocument();
    expect(screen.queryByLabelText("Address")).toBeNull();
    fireEvent.change(screen.getByRole("combobox", { name: "Provider" }), {
      target: { value: "local" },
    });
    expect(screen.getByDisplayValue("http://127.0.0.1:11434")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Enter key" })).toBeNull();
  });
});
