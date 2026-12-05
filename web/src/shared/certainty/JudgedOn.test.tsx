import { render, screen } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { JUDGED_COMMAND } from "./consts";
import { certainPercent } from "./judged";
import { JudgedOn } from "./JudgedOn";

useServerSession();

function overview(certain: number, probable: number, snapshot: number | null = 3) {
  serve({ [JUDGED_COMMAND]: () => answer({ snapshot, references: { certain, probable } }) });
}

describe("certainPercent", () => {
  it("rounds the share and calls a scan without references fully certain", () => {
    expect(certainPercent({ certain: 3120, presumed: 1040 })).toBe(75);
    expect(certainPercent({ certain: 0, presumed: 0 })).toBe(100);
  });
});

describe("JudgedOn", () => {
  it("says how many references are certain and that the presumed ones are not judged", async () => {
    overview(3120, 1040);
    render(() => <JudgedOn project={1} />);
    const card = await screen.findByRole("region", { name: "How sure is this result?" });
    expect(card).toHaveTextContent("3,120 of 4,160 references (75 %) are certain");
    expect(card).toHaveTextContent("The presumed ones (1,040) are not judged");
    expect(screen.getByRole("img", { name: "Certain references: 75 %" })).toBeInTheDocument();
  });

  it("shows a bar per language, so that a language of presumed references does not hide", async () => {
    serve({
      [JUDGED_COMMAND]: () =>
        answer({
          snapshot: 3,
          references: { certain: 100, probable: 100 },
          languages: [
            { language: "csharp", certain: 100, probable: 0 },
            { language: "typescript", certain: 0, probable: 100 },
          ],
        }),
    });
    render(() => <JudgedOn project={1} />);
    expect(await screen.findByText("C#")).toBeInTheDocument();
    expect(screen.getByText("TypeScript")).toBeInTheDocument();
    expect(screen.getByText("100 % certain")).toBeInTheDocument();
    expect(screen.getByText("0 % certain")).toBeInTheDocument();
  });

  it("says that all references are judged when none is presumed", async () => {
    overview(50, 0);
    render(() => <JudgedOn project={1} />);
    expect(
      await screen.findByText("All 50 references are certain, so the rules judge all of them."),
    ).toBeInTheDocument();
  });

  it("shows nothing without a scan", async () => {
    overview(0, 0, null);
    render(() => <JudgedOn project={1} />);
    await Promise.resolve();
    expect(screen.queryByRole("region")).toBeNull();
  });

  it("shows the numbers of the project that is shown now, not those of a slow earlier one", async () => {
    const answers: Record<number, () => void> = {};
    fetchMock.mockImplementation(
      (_path: string, init: { body: string }) =>
        new Promise<Response>((resolve) => {
          const { project } = JSON.parse(init.body) as { project: number };
          const certain = project === 1 ? 10 : 90;
          answers[project] = () =>
            resolve(answer({ snapshot: 3, references: { certain, probable: 0 } }));
        }),
    );
    const [project, setProject] = createSignal(1);
    render(() => <JudgedOn project={project()} />);
    setProject(2);
    answers[2]?.();
    expect(await screen.findByText(/All 90 references are certain/)).toBeInTheDocument();
    answers[1]?.();
    await Promise.resolve();
    await Promise.resolve();
    expect(screen.queryByText(/All 10 references/)).toBeNull();
    expect(screen.getByText(/All 90 references are certain/)).toBeInTheDocument();
  });
});
