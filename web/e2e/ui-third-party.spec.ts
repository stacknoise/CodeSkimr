// The tab "Third-party" of the settings (ADR 0264, mock 130 B): one card per licence text with the
// libraries it covers, the search narrows the cards, and "Show text" opens the licence text. The
// licence file the build writes is answered here with a small scripted list.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/third-party/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { expect, shot, test } from "./fixtures";
import { openSettingsTab } from "./settings-page";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/third-party");
const THEMES = ["hell", "petrol", "dunkel"];
const LICENSE_URL = "**/third-party/licenses.json";

const MIT_TEXT = [
  "MIT License",
  "",
  "Copyright (c) the contributors of the libraries below",
  "",
  "Permission is hereby granted, free of charge, to any person obtaining a copy of this software and",
  "associated documentation files, to deal in the software without restriction.",
].join("\n");
const APACHE_TEXT = [
  "Apache License",
  "Version 2.0, January 2004",
  "",
  "Copyright the contributors of the libraries below",
  "",
  "Licensed under the Apache License, Version 2.0; you may not use these files except in compliance with it.",
].join("\n");

const LICENSES = {
  schema: 1,
  groups: [
    {
      id: "mit-1",
      license: "MIT",
      composed: false,
      text: MIT_TEXT,
      packages: [
        { name: "axum", version: "0.8.4", kind: "crate" },
        { name: "tokio", version: "1.47.1", kind: "crate" },
        { name: "solid-js", version: "1.9.9", kind: "npm" },
      ],
    },
    {
      id: "apache-1",
      license: "Apache-2.0",
      composed: true,
      text: APACHE_TEXT,
      packages: [
        { name: "serde", version: "1.0.226", kind: "crate" },
        { name: "rusqlite", version: "0.44.0", kind: "crate" },
      ],
    },
  ],
};

/** Opens the tab "Third-party" in `theme` with the scripted licence file. */
async function openThirdParty(page: Page, harness: unknown, theme: string): Promise<void> {
  await page.route(LICENSE_URL, (route) => route.fulfill({ json: LICENSES }));
  await openSettingsTab(page, harness, { theme, prefix: "thirdparty", tab: "Third-party" });
}

for (const theme of THEMES) {
  test(`lists the licence texts, searches and shows a text (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openThirdParty(page, harness, theme);
    await expect(page.getByRole("heading", { name: "Third-party software" })).toBeVisible();
    await expect(page.getByText("axum 0.8.4")).toBeVisible();
    await shot(page, SHOTS, `ui-list-${theme}`, info);
    await page.getByRole("button", { name: "Show text" }).first().click();
    await expect(page.getByText("Permission is hereby granted")).toBeVisible();
    await shot(page, SHOTS, `ui-text-${theme}`, info);
    await page.getByLabel("Search libraries or licences").fill("serde");
    await expect(page.getByText("axum 0.8.4")).toBeHidden();
    await expect(page.getByText("serde 1.0.226")).toBeVisible();
  });
}
