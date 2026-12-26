import { describe, expect, it } from "vitest";
import { I18N_KEYS } from "../i18n/keys";
import { ApiError } from "./client";
import { codelessText, failed } from "./failure";

describe("failed", () => {
  it("keeps code, status and the wait of an answer of the server", () => {
    const failure = failed(new ApiError(503, null, 7));
    expect(failure).toMatchObject({ code: null, status: 503, retryAfter: 7 });
  });

  it("calls a TypeError of fetch unreachable and any other error nothing in particular", () => {
    expect(failed(new TypeError("Failed to fetch"))).toEqual({ code: null, unreachable: true });
    expect(failed(new Error("broken"))).toEqual({ code: null, unreachable: false });
  });
});

describe("codelessText", () => {
  it("names the status, the lost connection or else the text of the screen", () => {
    const screen = I18N_KEYS.RULES_LOAD_FAILED;
    expect(codelessText({ code: null, status: 502 }, screen)).toMatch(
      /^The rules of the project could not be loaded\. .*status 502/,
    );
    expect(codelessText({ code: null, unreachable: true }, screen)).toContain("No connection");
    expect(codelessText({ code: null }, screen)).toContain("rules");
  });
});
