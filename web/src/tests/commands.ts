import { selectProject } from "../features/projects/page";
import { PROJECT_TAB } from "../features/projects/consts";
import { afterEach, beforeEach, vi } from "vitest";
import { setLanguage } from "../shared/i18n/i18n";
import { storeToken } from "../shared/session/token";

/** The fetch of a test: every call of the UI to the server goes through it. */
export const fetchMock = vi.fn();

/** A JSON answer of the server. */
export function answer(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status });
}

/** The JSON body of the last call of the command `command`. */
export function bodyOf(command: string): Record<string, unknown> {
  const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith(command));
  return JSON.parse(call?.[1].body);
}

/** The JSON bodies of all calls of the command `command`, in order. */
export function callsOf(command: string): Record<string, unknown>[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(command))
    .map(([, init]) => JSON.parse(((init as RequestInit).body as string | undefined) ?? "{}"));
}

/** Answers the command calls of a screen by command id; an unknown command is a 404. */
export function serve(handlers: Record<string, () => Response>) {
  fetchMock.mockImplementation((path: string) => {
    const id = path.replace("/api/v1/commands/", "");
    return Promise.resolve(handlers[id]?.() ?? answer({ code: "API-201" }, 404));
  });
}

/** Gives every test of the file a signed-in session in English and a fresh fetch. */
export function useServerSession(): void {
  beforeEach(() => {
    vi.stubGlobal("fetch", fetchMock);
    sessionStorage.clear();
    storeToken("csk_t");
    setLanguage("en");
    selectProject(null, PROJECT_TAB.overview);
  });
  afterEach(() => {
    fetchMock.mockReset();
    vi.unstubAllGlobals();
  });
}
