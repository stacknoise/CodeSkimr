import { describe, expect, it } from "vitest";
import { splitName } from "./matrixNames";

describe("the names of the matrix", () => {
  it("cuts a module at its last dot", () => {
    expect(splitName("app.core")).toEqual({ path: "app", short: "core" });
  });

  it("cuts a file only at the slash, so the extension stays in its name", () => {
    expect(splitName("src/App/AppInfo.cs", true)).toEqual({
      path: "src/App",
      short: "AppInfo.cs",
    });
  });

  it("keeps the name of a file in the root whole", () => {
    expect(splitName("AppInfo.cs", true)).toEqual({ path: "", short: "AppInfo.cs" });
  });
});
