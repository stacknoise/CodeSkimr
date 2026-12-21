import { describe, expect, it } from "vitest";
import { checkedChip, reportRow } from "./reportText";

const failed = (language: string) => reportRow({ language, outcome: "failed", code: "RES-601" });

describe("what to do about a failed indexer", () => {
  it("names the toolchain of the language", () => {
    expect(failed("rust").todo).toMatch(/rustup/);
    expect(failed("csharp").todo).toMatch(/dotnet build/);
    expect(failed("csharp").todo).toMatch(/global\.json/);
    expect(failed("typescript").todo).toMatch(/npm install/);
    expect(failed("kotlin").todo).toMatch(/Gradle/);
  });

  it("does not send a C# project to the Rust toolchain", () => {
    expect(failed("csharp").todo).not.toMatch(/rustup|Rust/);
    expect(failed("go").todo).not.toMatch(/rustup|Rust/);
  });

  it("falls back to the advice of the code, and to trying again for another code", () => {
    expect(failed("go").todo).toMatch(/start of the indexer output/);
    expect(reportRow({ language: "go", outcome: "failed", code: "RES-999" }).todo).toMatch(
      /Check again/,
    );
  });
});

describe("a language with too little material", () => {
  const row = reportRow({ language: "python", outcome: "skipped", reason: "too_little_material" });

  it("is a hint that explains itself and sends to the scope, not a failure", () => {
    expect(row.code).toBeNull();
    expect(row.text).toMatch(/too few uses of project symbols/);
    expect(row.todo).toMatch(/Nothing to do/);
    expect(row.todo).toMatch(/Scope/);
  });
});

describe("the chip of a checked language", () => {
  const rust = { language: "rust", outcome: "checked", files: 5, stale: 0, at: 100 } as const;
  const older = { scanAt: 200, language: "en" };

  it("says that a result comes from a run before the newest scan", () => {
    expect(checkedChip(rust, older)).toMatch(/older than the last code change/);
  });

  it("says nothing for a result of the newest scan, or one without a time", () => {
    expect(checkedChip(rust, { ...older, scanAt: 100 })).not.toMatch(/older/);
    expect(checkedChip({ ...rust, at: null }, older)).not.toMatch(/older/);
    expect(checkedChip(rust)).not.toMatch(/older/);
  });

  it("says why a language with no checked file has none, instead of a bare zero", () => {
    const none = { language: "javascript", outcome: "checked", files: 0, stale: 0 } as const;
    expect(checkedChip(none)).toMatch(
      /probably not covered by a configuration file of the tool.*stays on level 1/,
    );
    expect(checkedChip({ ...none, files: 3 })).toBe("JavaScript · 3 files");
  });
});

describe("a Java or Kotlin project without Maven or Gradle", () => {
  it("is not applicable, not a failure", () => {
    for (const language of ["java", "kotlin"]) {
      const row = reportRow({ language, outcome: "skipped", reason: "no_project_file" });
      expect(row.code).toBeNull();
      expect(row.text).toMatch(/not applicable.*Maven or Gradle/);
    }
  });
});
