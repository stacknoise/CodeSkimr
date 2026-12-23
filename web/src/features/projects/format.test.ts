import { describe, expect, it } from "vitest";
import {
  ago,
  count,
  languageName,
  languageShares,
  parseShare,
  sharePercent,
  parseTime,
  seconds,
  duration,
  stamp,
} from "./format";

const NOW = 1_800_000_000_000;

describe("sharePercent", () => {
  it("writes two decimals in the notation of the language", () => {
    expect(sharePercent(63.41, "de")).toBe("63,41");
    expect(sharePercent(3, "en")).toBe("3.00");
  });
});

describe("languageShares", () => {
  it("adds up to 100 and gives the rounding error to the largest language", () => {
    const shares = languageShares([
      { language: "csharp", files: 3, loc: 1, symbols: 10, parse_micros: null, tier: "full" },
      { language: "typescript", files: 3, loc: 1, symbols: 10, parse_micros: null, tier: "full" },
      { language: "python", files: 3, loc: 1, symbols: 10, parse_micros: null, tier: "full" },
    ]);
    expect(shares.map((item) => item.percent)).toEqual([33.34, 33.33, 33.33]);
    expect(shares.map((item) => item.name)).toEqual(["C#", "TypeScript", "Python"]);
  });

  it("leaves out a language with less than 0.005 percent and has no shares without code", () => {
    const shares = languageShares([
      { language: "csharp", files: 9, loc: 999_999, symbols: 10, parse_micros: null, tier: "full" },
      { language: "xaml", files: 1, loc: 1, symbols: 10, parse_micros: null, tier: "full" },
    ]);
    expect(shares).toHaveLength(1);
    expect(languageShares([])).toEqual([]);
  });

  it("gives Python, TypeScript and JavaScript three different colours", () => {
    const entry = (language: string) => ({
      language,
      files: 1,
      loc: 10,
      symbols: 1,
      parse_micros: null,
      tier: "full" as const,
    });
    const tones = languageShares(["python", "typescript", "javascript"].map(entry)).map(
      (item) => item.tone,
    );
    expect(new Set(tones).size).toBe(3);
  });

  it("gives a language without a colour the last one", () => {
    expect(
      languageShares([
        { language: "fortran", files: 1, loc: 5, symbols: 10, parse_micros: null, tier: "full" },
      ])[0]?.tone,
    ).toBe("tone6");
    expect(languageName("fortran")).toBe("fortran");
  });
});

describe("ago", () => {
  it("counts in the largest fitting unit, in the language", () => {
    const seconds = NOW / 1000;
    expect(ago(seconds - 180, NOW, "en")).toBe("3 minutes ago");
    expect(ago(seconds - 180, NOW, "de")).toBe("vor 3 Minuten");
    expect(ago(seconds - 86_400, NOW, "en")).toBe("yesterday");
    expect(ago(seconds - 2 * 86_400, NOW, "de")).toBe("vorgestern");
    expect(ago(seconds + 5, NOW, "en")).toBe("now");
  });
});

describe("numbers", () => {
  it("use the notation of the language", () => {
    expect(count(41_208, "de")).toBe("41.208");
    expect(count(41_208, "en")).toBe("41,208");
    expect(seconds(1.43, "de")).toBe("1,4");
    expect(duration(37, "de")).toBe("37 ms");
    expect(duration(0.4, "en")).toBe("0 ms");
    expect(duration(999, "en")).toBe("999 ms");
    expect(duration(999.6, "en")).toBe("1.0 s");
    expect(duration(1_430, "de")).toBe("1,4 s");
    expect(parseTime(620_000, "de")).toBe("0,62 s");
    expect(parseTime(1_234_000, "en")).toBe("1.23 s");
    expect(parseShare(932, 1000, "en")).toBe("93.2%");
    expect(parseShare(1, 0, "en")).toBe("");
    expect(parseShare(1, 3, "en")).toBe("33.3%");
    expect(parseShare(3, 3, "en")).toBe("100%");
  });
});

describe("stamp", () => {
  it("shows the day before the time, in the order of the language", () => {
    const moment = Date.UTC(2026, 11, 4, 12, 30, 15);
    expect(stamp(moment, "de-DE")).toMatch(/^0[3-5]\.12\.2026, \d{2}:\d{2}:\d{2}$/);
    expect(stamp(moment, "en-US")).toMatch(/^12\/0[3-5]\/2026, \d{2}:\d{2}:\d{2}/);
  });
});
