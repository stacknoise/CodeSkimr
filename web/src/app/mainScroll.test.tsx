import { render } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { writeView } from "../shared/navigation/screenState";
import { MAIN_SCROLL_NAME } from "./consts";
import { keepMainScroll } from "./mainScroll";
import { navigate } from "./router";

/** A box that is 1000 pixels tall inside 100, as jsdom has no layout. */
function Host() {
  let box: HTMLDivElement | undefined;
  keepMainScroll(() => box);
  return (
    <div
      ref={(element) => {
        box = element;
        Object.defineProperty(element, "scrollHeight", { value: 1000 });
        Object.defineProperty(element, "clientHeight", { value: 100 });
      }}
      data-scroll-key={MAIN_SCROLL_NAME}
      data-testid="main"
    />
  );
}

describe("the scroll position of the main area (ADR 0157)", () => {
  it("is written to the entry before the app moves on", () => {
    window.history.replaceState(null, "", "/stats");
    const view = render(() => <Host />);
    view.getByTestId("main").scrollTop = 300;
    const spy = vi.spyOn(window.history, "replaceState");
    navigate("/codes");
    const written = spy.mock.calls.map(
      ([state]) => state as { views?: Record<string, { data: unknown }> },
    );
    spy.mockRestore();
    expect(written.at(-1)?.views?.[MAIN_SCROLL_NAME]?.data).toEqual({ [MAIN_SCROLL_NAME]: 300 });
  });

  it("is put back when the screen opens for the same project and scan count", async () => {
    window.history.replaceState(null, "", "/stats");
    writeView(MAIN_SCROLL_NAME, { project: 0, generation: 0, data: { [MAIN_SCROLL_NAME]: 300 } });
    const view = render(() => <Host />);
    await vi.waitFor(() => expect(view.getByTestId("main").scrollTop).toBe(300));
  });

  it("is not put back after another number of scans", async () => {
    window.history.replaceState(null, "", "/stats");
    writeView(MAIN_SCROLL_NAME, { project: 0, generation: 5, data: { [MAIN_SCROLL_NAME]: 300 } });
    const view = render(() => <Host />);
    await new Promise((resolve) => setTimeout(resolve, 100));
    expect(view.getByTestId("main").scrollTop).toBe(0);
  });
});
