import { createRoot } from "solid-js";
import { describe, expect, it } from "vitest";
import { setLanguage } from "../i18n/i18n";
import { EMPTY_TEXT_PROPERTY } from "./consts";
import { emptyTextValue, useEmptyText } from "./emptyText";

describe("empty table text", () => {
  it("quotes the text for CSS", () => {
    expect(emptyTextValue('a"b')).toBe('"a\\"b"');
  });

  it("follows the language of the UI", () => {
    const root = document.createElement("div");
    setLanguage("en");
    const dispose = createRoot((off) => {
      useEmptyText(root);
      return off;
    });
    expect(root.style.getPropertyValue(EMPTY_TEXT_PROPERTY)).toBe('"No data available"');
    setLanguage("de");
    expect(root.style.getPropertyValue(EMPTY_TEXT_PROPERTY)).toBe('"Keine Daten verfügbar"');
    setLanguage("en");
    dispose();
  });
});
