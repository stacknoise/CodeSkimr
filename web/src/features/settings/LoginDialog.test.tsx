import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { refreshCredentials } from "../projects/credentials";
import { LOGIN_STATE } from "./consts";
import { countdown, refreshLogins, safeLink, type LoginRow } from "./login";
import { LoginDialog } from "./LoginDialog";

useServerSession();

const WAITING: LoginRow = {
  id: "work",
  state: LOGIN_STATE.waiting,
  user_code: "WDJB-MJHT",
  verification_uri: "https://github.com/login/device",
  remaining_secs: 872,
  error: null,
};

const ENDED: LoginRow = {
  ...WAITING,
  state: LOGIN_STATE.done,
  user_code: null,
  verification_uri: null,
};

/** Types the three fields and presses "Sign in". */
function fill(name: string, client: string, host = ""): void {
  fireEvent.input(screen.getByLabelText("Name of the credential"), { target: { value: name } });
  fireEvent.input(screen.getByLabelText("Client ID of the OAuth app"), {
    target: { value: client },
  });
  fireEvent.input(screen.getByLabelText("Address (own servers only)"), { target: { value: host } });
  fireEvent.click(screen.getByRole("button", { name: "Sign in" }));
}

describe("the helpers of the sign-in", () => {
  it("counts the seconds as minutes and seconds", () => {
    expect(countdown(872)).toBe("14:32");
    expect(countdown(65)).toBe("1:05");
    expect(countdown(0)).toBe("0:00");
  });

  it("offers the page of a code as a link only for an HTTPS address", () => {
    expect(safeLink("https://github.com/login/device")).toBe("https://github.com/login/device");
    expect(safeLink("javascript:alert(1)")).toBeNull();
    expect(safeLink("http://example.com")).toBeNull();
    expect(safeLink(null)).toBeNull();
  });
});

describe("the dialog of the sign-in", () => {
  beforeEach(() => serve({ "credentials.login_list": () => answer([]) }));

  it("starts the sign-in with what was typed and shows the code and the page", async () => {
    serve({
      "credentials.login_start": () => answer(WAITING),
      "credentials.login_list": () => answer([WAITING]),
    });
    render(() => <LoginDialog trackId={null} onClose={() => {}} />);
    fill(" work ", "Iv1.abc");
    expect(await screen.findByText("WDJB-MJHT")).toBeInTheDocument();
    expect(bodyOf("credentials.login_start")).toEqual({
      id: "work",
      provider: "github",
      client_id: "Iv1.abc",
      host: null,
    });
    const open = screen.getByRole("link", { name: "Open page" });
    expect(open).toHaveAttribute("href", "https://github.com/login/device");
    expect(open).toHaveAttribute("rel", "noopener noreferrer");
    expect(screen.getByText("Expires in 14:32")).toBeInTheDocument();
  });

  it("tells that a credential of the same name is replaced", async () => {
    serve({ "credentials.list": () => answer([{ id: "work", stored: true }]) });
    await refreshCredentials();
    render(() => <LoginDialog trackId={null} onClose={() => {}} />);
    const name = screen.getByLabelText("Name of the credential");
    fireEvent.input(name, { target: { value: "other" } });
    expect(screen.queryByText(/replaces it/)).toBeNull();
    fireEvent.input(name, { target: { value: "work" } });
    expect(screen.getByText(/replaces it/)).toBeInTheDocument();
  });

  it("sends the chosen platform and an own server", async () => {
    serve({
      "credentials.login_start": () => answer(WAITING),
      "credentials.login_list": () => answer([WAITING]),
    });
    render(() => <LoginDialog trackId={null} onClose={() => {}} />);
    fireEvent.click(screen.getByRole("button", { name: "GitLab" }));
    fill("work", "app", "https://git.example.com");
    await screen.findByText("WDJB-MJHT");
    expect(bodyOf("credentials.login_start")).toMatchObject({
      provider: "gitlab",
      host: "https://git.example.com",
    });
  });

  it("makes no link of a page that is not an HTTPS address", async () => {
    const odd = { ...WAITING, verification_uri: "javascript:alert(1)" };
    serve({ "credentials.login_list": () => answer([odd]) });
    await refreshLogins();
    render(() => <LoginDialog trackId="work" onClose={() => {}} />);
    expect(await screen.findByText("WDJB-MJHT")).toBeInTheDocument();
    expect(screen.queryByRole("link", { name: "Open page" })).toBeNull();
  });

  it("asks for a name and a client id before it sends anything", () => {
    render(() => <LoginDialog trackId={null} onClose={() => {}} />);
    fireEvent.click(screen.getByRole("button", { name: "Sign in" }));
    expect(screen.getByText("A name and a client ID are needed.")).toBeInTheDocument();
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it("shows the registered message when the start fails", async () => {
    serve({ "credentials.login_start": () => answer({ code: "NET-601" }, 502) });
    render(() => <LoginDialog trackId={null} onClose={() => {}} />);
    fill("work", "app");
    expect(await screen.findByText("The OAuth sign-in did not complete.")).toBeInTheDocument();
  });

  it("cancels a waiting sign-in on request", async () => {
    serve({
      "credentials.login_list": () => answer([WAITING]),
      "credentials.login_cancel": () => answer({ id: "work" }),
    });
    await refreshLogins();
    render(() => <LoginDialog trackId="work" onClose={() => {}} />);
    fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(bodyOf("credentials.login_cancel")).toEqual({ id: "work" }));
  });

  it("closes an ended sign-in by forgetting it", async () => {
    const onClose = vi.fn();
    serve({
      "credentials.login_list": () => answer([ENDED]),
      "credentials.login_cancel": () => answer({ id: "work" }),
    });
    await refreshLogins();
    render(() => <LoginDialog trackId="work" onClose={onClose} />);
    expect(await screen.findByText("Signed in")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalled();
    await waitFor(() => expect(bodyOf("credentials.login_cancel")).toEqual({ id: "work" }));
  });
});
