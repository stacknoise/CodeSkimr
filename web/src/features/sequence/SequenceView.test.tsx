import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import { pickCall } from "./sequence";
import { SequenceView } from "./SequenceView";

const place = (id: number, name: string) => ({
  id,
  qualified_name: name,
  kind: "method",
  layer: null,
});

const ANSWER = {
  snapshot: 1,
  start: place(5, "Shop.OrderService.Place"),
  depth: 3,
  participants: [
    { key: "Shop.OrderService", name: "OrderService", module: "Shop" },
    { key: "Shop.Notifier", name: "Notifier", module: "Shop" },
  ],
  calls: [
    {
      number: 1,
      depth: 1,
      from: 0,
      to: 1,
      caller: place(5, "Shop.OrderService.Place"),
      callee: place(6, "Shop.MailNotifier.Send"),
      path: "OrderService.cs",
      line: 12,
      confidence: "probable",
      verified: false,
      candidates: [place(6, "Shop.MailNotifier.Send"), place(7, "Shop.SmsNotifier.Send")],
    },
  ],
  cut: 2,
};

useServerSession();

beforeEach(() => {
  openProject(1);
  pickCall(null);
  serve({ "symbols.sequence": () => answer(ANSWER) });
});

describe("SequenceView", () => {
  it("draws the columns and the numbered arrow and says what the limit cut", async () => {
    render(() => <SequenceView symbol={5} />);
    expect(await screen.findByText("OrderService")).toBeInTheDocument();
    expect(screen.getByText("Notifier")).toBeInTheDocument();
    expect(screen.getByLabelText("Call 1: Shop.MailNotifier.Send")).toBeInTheDocument();
    expect(screen.getByText(/2 more calls are not drawn/)).toBeInTheDocument();
  });

  it("shows the possible targets of a presumed call when its number is pressed", async () => {
    render(() => <SequenceView symbol={5} />);
    fireEvent.click(await screen.findByLabelText("Call 1: Shop.MailNotifier.Send"));
    const panel = await screen.findByLabelText("The selected call");
    expect(within(panel).getByText("Presumed")).toBeInTheDocument();
    expect(within(panel).getByText("Possible targets (2)")).toBeInTheDocument();
    expect(within(panel).getAllByText("Send").length).toBe(3);
    expect(within(panel).getByText("Shop.MailNotifier.Send")).toBeInTheDocument();
  });

  it("hides the presumed call when only checked ones are shown", async () => {
    render(() => <SequenceView symbol={5} />);
    await screen.findByLabelText("Call 1: Shop.MailNotifier.Send");
    fireEvent.change(screen.getByLabelText("Show"), { target: { value: "checked" } });
    await waitFor(() =>
      expect(screen.queryByLabelText("Call 1: Shop.MailNotifier.Send")).toBeNull(),
    );
    expect(screen.getByText(/makes no calls/)).toBeInTheDocument();
  });

  it("keeps the runtime order button off, with the reason", async () => {
    render(() => <SequenceView symbol={5} />);
    const button = await screen.findByRole("button", { name: "Runtime order" });
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", "The order is the order of the code, not of a run.");
  });
});
