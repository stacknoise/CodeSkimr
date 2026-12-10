import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { LESSONS } from "./lessons.generated";
import { openLesson } from "./patterns";
import { PatternsScreen } from "./PatternsScreen";

const observer = LESSONS.find((l) => l.id === "observer")!;

describe("PatternsScreen", () => {
  it("lists the lessons and opens the first one at its first step", () => {
    setLanguage("en");
    openLesson(observer);
    render(() => <PatternsScreen />);
    expect(screen.getByRole("heading", { name: "Design patterns", level: 1 })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Strategy" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Singleton" })).toBeInTheDocument();
    expect(screen.getByText("Step 1 of 5")).toBeInTheDocument();
  });

  it("moves along the steps with the arrow keys and the buttons", () => {
    setLanguage("en");
    openLesson(observer);
    render(() => <PatternsScreen />);
    const first = screen.getByRole("tab", { name: /Starting point/ });
    fireEvent.keyDown(first, { key: "ArrowRight" });
    expect(screen.getByText("Step 2 of 5")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 3 of 5")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Back" })).toBeEnabled();
  });

  it("runs the example only after the button is pressed, and skips a part that is off", () => {
    setLanguage("en");
    openLesson(observer);
    render(() => <PatternsScreen />);
    expect(screen.getByText(/Run the example to see/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Run example" }));
    expect(screen.getByText(/MailObserver: Mail to customer@example.test/)).toBeInTheDocument();
    expect(screen.getByText("AuditObserver is off and gets nothing")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("switch", { name: "AuditObserver is off" }));
    expect(screen.getByText(/Run the example to see/)).toBeInTheDocument();
  });

  it("opens another lesson from the list in German", () => {
    setLanguage("de");
    openLesson(observer);
    render(() => <PatternsScreen />);
    fireEvent.click(screen.getByRole("button", { name: "Strategy" }));
    expect(screen.getByText("Ausgangslage", { selector: "h3" })).toBeInTheDocument();
  });
});
