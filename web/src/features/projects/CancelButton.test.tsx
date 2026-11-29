import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { projectRow } from "../../tests/projectRow";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { refreshJobs, resetJobs } from "../scan/jobs";
import { JOB } from "../scan/jobs.test";
import { CancelButton } from "./ProjectPage";

useServerSession();

beforeEach(() => resetJobs());

const ROW = { ...projectRow(), id: 1, running: true, running_in: "terminal" };

async function shown(jobs: unknown[], cancel: () => Response = () => answer({ job: 7 })) {
  serve({ "jobs.list": () => answer({ schema: 1, jobs }), "jobs.cancel": cancel });
  await refreshJobs();
  render(() => <CancelButton row={ROW} />);
  return screen.getByRole("button");
}

describe("the button that stops a scan of another program", () => {
  it("asks for the stop once and then says that it is being stopped", async () => {
    const button = await shown([JOB]);
    expect(button).toBeEnabled();
    fireEvent.click(button);
    await waitFor(() => expect(button).toBeDisabled());
    expect(button).toHaveTextContent("Cancelling");
    const calls = fetchMock.mock.calls.filter(([path]) => String(path).endsWith("jobs.cancel"));
    expect(calls).toHaveLength(1);
  });

  it("shows the refusal with its code and lets the person try again", async () => {
    const button = await shown([JOB], () => answer({ code: "JOB-101" }, 409));
    fireEvent.click(button);
    expect(await screen.findByText("JOB-101")).toBeInTheDocument();
    expect(screen.getByRole("alert")).toHaveTextContent("does not run any more");
    expect(button).toBeEnabled();
    expect(button).toHaveTextContent("Cancel");
  });

  it("is greyed out for the scan of an agent and says why", async () => {
    const button = await shown([{ ...JOB, origin: "mcp", cancelable: false }]);
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", expect.stringContaining("cannot be stopped"));
  });
});
