import { beforeEach, describe, expect, it } from "vitest";
import { pendingFocus, requestFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { canGoBack, goBack, rememberLeft } from "./sequence";

const place = (type: number) => ({ type, member: type + 100, kind: "method" });

describe("the way back of the sequence", () => {
  beforeEach(() => {
    openProject(1);
    while (canGoBack()) {
      goBack();
    }
    requestFocus(null);
  });

  it("goes back over several levels, last jump first", () => {
    rememberLeft(place(1));
    rememberLeft(place(2));
    rememberLeft(place(3));
    goBack();
    expect(pendingFocus()).toEqual(place(3));
    goBack();
    expect(pendingFocus()).toEqual(place(2));
    goBack();
    expect(pendingFocus()).toEqual(place(1));
    expect(canGoBack()).toBe(false);
  });

  it("ignores an empty place and has nothing to go back to", () => {
    rememberLeft(null);
    expect(canGoBack()).toBe(false);
  });

  it("forgets the way when another project is open", () => {
    rememberLeft(place(1));
    openProject(2);
    expect(canGoBack()).toBe(false);
  });
});
