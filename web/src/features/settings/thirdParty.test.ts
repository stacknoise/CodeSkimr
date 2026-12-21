import { afterEach, describe, expect, it, vi } from "vitest";
import {
  filterGroups,
  headline,
  loadThirdParty,
  noticesText,
  packageCount,
  type ThirdPartyGroup,
} from "./thirdParty";

const GROUPS: ThirdPartyGroup[] = [
  {
    id: "a",
    license: "MIT",
    composed: false,
    text: "MIT License\n\nCopyright (c) 2019 Axum Contributors\n\nPermission is hereby granted",
    packages: [
      { name: "axum", version: "0.8.9", kind: "rust" },
      { name: "axum-core", version: "0.5.0", kind: "rust" },
    ],
  },
  {
    id: "b",
    license: "Apache-2.0",
    composed: false,
    text: "Apache License\nVersion 2.0",
    packages: [{ name: "@fluent/bundle", version: "0.19.1", kind: "web" }],
  },
];

afterEach(() => vi.unstubAllGlobals());

describe("headline", () => {
  it("takes the line with the copyright holder", () => {
    expect(headline(GROUPS[0]?.text ?? "")).toBe("Copyright (c) 2019 Axum Contributors");
  });

  it("takes the first line with text when no line names a holder", () => {
    expect(headline("\n\nApache License\nVersion 2.0")).toBe("Apache License");
  });
});

describe("filterGroups", () => {
  it("keeps everything for an empty query", () => {
    expect(filterGroups(GROUPS, "  ")).toHaveLength(2);
  });

  it("finds a group by the name of a library, a licence id or the holder, ignoring case", () => {
    expect(filterGroups(GROUPS, "AXUM-CORE").map((g) => g.id)).toEqual(["a"]);
    expect(filterGroups(GROUPS, "apache").map((g) => g.id)).toEqual(["b"]);
    expect(filterGroups(GROUPS, "contributors").map((g) => g.id)).toEqual(["a"]);
    expect(filterGroups(GROUPS, "nothing")).toEqual([]);
  });
});

describe("notices", () => {
  it("counts the libraries of all groups", () => {
    expect(packageCount(GROUPS)).toBe(3);
  });

  it("writes every text once, below the libraries it covers", () => {
    const text = noticesText(GROUPS);
    expect(text).toContain("axum 0.8.9, axum-core 0.5.0\n\nMIT License");
    expect(text.match(/Permission is hereby granted/g)).toHaveLength(1);
    expect(text).toContain("@fluent/bundle 0.19.1");
  });
});

describe("loadThirdParty", () => {
  it("reads a file of the known version", async () => {
    const file = { schema: 1, groups: GROUPS };
    vi.stubGlobal("fetch", async () => ({ ok: true, json: async () => file }));
    expect(await loadThirdParty()).toEqual(file);
  });

  it("answers null for a missing file, another version or a lost connection", async () => {
    vi.stubGlobal("fetch", async () => ({ ok: false }));
    expect(await loadThirdParty()).toBeNull();
    vi.stubGlobal("fetch", async () => ({
      ok: true,
      json: async () => ({ schema: 9, groups: [] }),
    }));
    expect(await loadThirdParty()).toBeNull();
    vi.stubGlobal("fetch", async () => {
      throw new Error("offline");
    });
    expect(await loadThirdParty()).toBeNull();
  });
});
