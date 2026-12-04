import { describe, expect, it } from "vitest";
import { reportRow } from "./reportText";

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
