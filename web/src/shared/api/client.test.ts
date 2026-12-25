import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, api } from "./client";
import { getToken, storeToken } from "../session/token";

const fetchMock = vi.fn();

beforeEach(() => {
  vi.stubGlobal("fetch", fetchMock);
  sessionStorage.clear();
});

afterEach(() => {
  fetchMock.mockReset();
  vi.unstubAllGlobals();
});

describe("api", () => {
  it("sends the token as a bearer and nowhere else", async () => {
    fetchMock.mockResolvedValue(new Response("{}"));
    storeToken("csk_t");
    await api("/api/v1/commands");
    const [path, init] = fetchMock.mock.calls[0] ?? [];
    expect(path).toBe("/api/v1/commands");
    expect(new Headers(init.headers).get("Authorization")).toBe("Bearer csk_t");
    expect(path).not.toContain("csk_t");
  });

  it("sends no token when asked not to", async () => {
    fetchMock.mockResolvedValue(new Response("{}"));
    storeToken("csk_t");
    await api("/api/v1/ui-config", { token: null });
    const [, init] = fetchMock.mock.calls[0] ?? [];
    expect(new Headers(init.headers).has("Authorization")).toBe(false);
  });

  it("reports the registered code of a failed call", async () => {
    fetchMock.mockResolvedValue(new Response(JSON.stringify({ code: "API-402" }), { status: 403 }));
    await expect(api("/x")).rejects.toMatchObject({ status: 403, code: "API-402" });
  });

  it("does not trust a code that is not registered", async () => {
    fetchMock.mockResolvedValue(new Response(JSON.stringify({ code: "X-1" }), { status: 500 }));
    await expect(api("/x")).rejects.toMatchObject({ status: 500, code: null });
    fetchMock.mockResolvedValue(new Response("not json", { status: 502 }));
    await expect(api("/x")).rejects.toBeInstanceOf(ApiError);
  });

  it("keeps the details of the error body and drops entries that are not texts", async () => {
    const details = [{ name: "namespace", value: "shop::cart" }, { name: 1 }, { value: "x" }];
    fetchMock.mockResolvedValue(
      new Response(JSON.stringify({ code: "CFG-101", details }), { status: 400 }),
    );
    await expect(api("/x")).rejects.toMatchObject({
      code: "CFG-101",
      details: { namespace: "shop::cart" },
    });
    fetchMock.mockResolvedValue(new Response(JSON.stringify({ code: "CFG-101" }), { status: 400 }));
    await expect(api("/x")).rejects.toMatchObject({ details: {} });
    fetchMock.mockResolvedValue(
      new Response('{"code":"CFG-101","details":[{"name":"__proto__","value":"x"}]}', {
        status: 400,
      }),
    );
    const error = (await api("/x").catch((caught: unknown) => caught)) as ApiError;
    expect(Object.getPrototypeOf(error.details)).toBeNull();
    expect(error.details["__proto__"]).toBe("x");
  });

  it("keeps the wait of Retry-After in seconds and nothing else", async () => {
    const answer = (value: string | null) =>
      new Response(JSON.stringify({ code: "API-504" }), {
        status: 429,
        headers: value === null ? {} : { "Retry-After": value },
      });
    fetchMock.mockResolvedValue(answer("90"));
    await expect(api("/x")).rejects.toMatchObject({ code: "API-504", retryAfter: 90 });
    fetchMock.mockResolvedValue(answer("Wed, 21 Oct 2026 07:28:00 GMT"));
    await expect(api("/x")).rejects.toMatchObject({ retryAfter: null });
    fetchMock.mockResolvedValue(answer(null));
    await expect(api("/x")).rejects.toMatchObject({ retryAfter: null });
    fetchMock.mockResolvedValue(answer("3600"));
    await expect(api("/x")).rejects.toMatchObject({ retryAfter: 3600 });
    for (const unlikely of ["0", "3601", "999999"]) {
      fetchMock.mockResolvedValue(answer(unlikely));
      await expect(api("/x")).rejects.toMatchObject({ retryAfter: null });
    }
  });

  it("drops a token that the server refuses", async () => {
    fetchMock.mockResolvedValue(new Response(JSON.stringify({ code: "API-401" }), { status: 401 }));
    storeToken("csk_old");
    await expect(api("/x", { method: "POST" })).rejects.toBeInstanceOf(ApiError);
    expect(getToken()).toBeNull();
  });

  it("keeps the token when a 401 carries another code than API-401", async () => {
    fetchMock.mockResolvedValue(new Response(JSON.stringify({ code: "SRC-401" }), { status: 401 }));
    storeToken("csk_good");
    await expect(api("/x", { method: "POST" })).rejects.toMatchObject({ code: "SRC-401" });
    expect(getToken()).toBe("csk_good");
  });
});
