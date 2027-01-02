// The whole path of the work in progress (ADR 0315, 0317) in the test build: the real timer polls a
// Git folder that exists only for the tests, and the real scans read its branches. The agent's side
// (the plan over MCP) is a call of the test.
import { type APIRequestContext, type Page } from "@playwright/test";
import { expect, keepLaunchFile, submitFolder, workTest as test, type Harness } from "./fixtures";

const PROJECT = "shopremote";
const BRANCH = "claude/discount";
const FIRST_COUNTED = "claude/rounding";
const SECOND_COUNTED = "claude/tax";
const POLL_MS = 120_000;
const SYMBOL = "discount.discount";

/** Exchanges a new launch code for the token of the session, as the page does. */
async function tokenOf(harness: Harness, request: APIRequestContext): Promise<string> {
  const { text } = keepLaunchFile(await harness.launchFile());
  const code = /code=([0-9a-f]+)/.exec(text)?.[1] ?? "";
  const answer = await request.post(`${harness.url}/api/v1/session/exchange`, {
    headers: { Origin: harness.url },
    data: { code },
  });
  return ((await answer.json()) as { token: string }).token;
}

/** What the agent does: a call of the MCP tool `name` of the project. */
async function agentCalls(
  harness: Harness,
  request: APIRequestContext,
  tool: string,
  args: Record<string, string>,
): Promise<{ state?: string }> {
  const token = await tokenOf(harness, request);
  const headers = {
    Origin: harness.url,
    Authorization: `Bearer ${token}`,
    Accept: "application/json, text/event-stream",
  };
  await request.post(`${harness.url}/api/v1/commands/mcp_tools.project_set`, {
    headers: { ...headers, "Sec-Fetch-Site": "same-origin" },
    data: { project: 1, tools: ["submit_plan", "get_work_feedback"], on: true },
  });
  const answer = await request.post(`${harness.url}/mcp/1`, {
    headers,
    data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: tool, arguments: args } },
  });
  const body = (await answer.json()) as { result: { structuredContent: { state?: string } } };
  return body.result.structuredContent;
}

async function openWork(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Work in progress" }).click();
  await page.getByRole("button", { name: "Follow branches" }).click();
  const row = page.getByRole("button", { name: new RegExp(BRANCH) });
  await expect(row).toBeVisible({ timeout: POLL_MS });
  await row.click();
}

/** Adds the project of the test remote, lets the remote grow the `branches` and opens the project. */
async function addProjectWith(page: Page, harness: Harness, branches: string[]): Promise<void> {
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, harness.remoteUrl ?? "");
  await expect(page.getByText(PROJECT).first()).toBeVisible({ timeout: POLL_MS });
  for (const branch of branches) {
    await harness.remote(`remote_branch ${branch}`);
  }
  await page
    .getByText(PROJECT)
    .first()
    .click({ position: { x: 4, y: 4 } });
}

test.describe("work in progress", () => {
  test("from following a branch to dropping it", async ({ page, harness, request }) => {
    test.setTimeout(POLL_MS * 3);
    await addProjectWith(page, harness, [BRANCH]);
    await openWork(page);

    await page.getByRole("tab", { name: "Task" }).click();
    await expect(page.getByText("Add a discount to the total of an order.")).toBeVisible();
    await page.getByRole("tab", { name: "Changes" }).click();
    await expect(page.getByText(SYMBOL)).toBeVisible({ timeout: POLL_MS });

    // "Since I last looked": nothing new right after the mark, then the next commit shows up.
    await page.getByRole("button", { name: "Mark as seen" }).click();
    await expect(
      page.getByText("Marked: the next look shows only what comes after this state."),
    ).toBeVisible();
    await page.getByRole("button", { name: "Since I last looked" }).click();
    await expect(page.getByText("Nothing new since you looked.")).toBeVisible();
    await harness.remote(`remote_commit ${BRANCH}`);
    await expect(page.getByText("discount.rounded")).toBeVisible({ timeout: POLL_MS });

    await page.getByRole("tab", { name: "Review" }).click();
    // The working mode of the review of a change walks through the same items.
    await page.getByRole("button", { name: "Working mode" }).click();
    await expect(page.getByRole("list", { name: "Queue of the review" })).toBeVisible();
    await page.getByRole("button", { name: "Checked, next" }).click();
    await expect(page.getByText("Everything in this review is checked.")).not.toBeVisible();
    await page.getByRole("button", { name: "Overview" }).click();
    await expect(page.getByText("of 2 (50 %)")).toBeVisible();
    const reason = page.getByLabel("Reason");
    // The review is read again while the form opens, so the click is repeated until the form stays.
    await expect(async () => {
      await page.getByRole("button", { name: "Object", exact: true }).first().click();
      await expect(reason).toBeVisible({ timeout: 2000 });
    }).toPass();
    await reason.fill("No test covers the discount");
    await page.getByRole("button", { name: "Save objection" }).click();
    await page.getByRole("button", { name: "Text for an agent" }).click();
    await expect(page.getByText("Objections from the review of this work")).toBeVisible();

    await agentCalls(harness, request, "submit_plan", { plan: "1. Round it", branch: BRANCH });
    await page.getByRole("tab", { name: "Plan" }).click();
    await expect(page.getByText("Waiting for you")).toBeVisible();
    await page.getByLabel("Comment for the agent").fill("Please add a test");
    await page.getByRole("button", { name: "Ask for changes" }).click();
    await expect(page.getByText("Changes requested")).toBeVisible();

    await page.getByRole("button", { name: "Back to the works" }).click();
    await page.getByRole("button", { name: "Drop", exact: true }).click();
    await page.getByRole("dialog").getByRole("button", { name: "Drop", exact: true }).click();
    await expect(page.getByText("Dropped").first()).toBeVisible();
  });

  test("the timer counts what stands out for every work, one after the other", async ({
    page,
    harness,
  }) => {
    test.setTimeout(POLL_MS * 3);
    await addProjectWith(page, harness, [FIRST_COUNTED, SECOND_COUNTED]);
    await page.getByRole("link", { name: "Work in progress" }).click();
    await page.getByRole("button", { name: "Follow branches" }).click();
    for (const name of [FIRST_COUNTED, SECOND_COUNTED]) {
      const row = page.getByRole("row", { name: new RegExp(name) });
      await expect(row).toBeVisible({ timeout: POLL_MS });
      // The timer counts one work in each round, so the second row is counted a round later.
      await expect(row).not.toContainText("not counted yet", { timeout: POLL_MS });
    }
  });
});
