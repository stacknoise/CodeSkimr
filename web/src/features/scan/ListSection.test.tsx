import { render, screen, waitFor } from "@solidjs/testing-library";
import { createResource, createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ListSection, type ListTexts } from "./ListSection";

const TEXTS: ListTexts = {
  title: I18N_KEYS.SCAN_SNAPSHOTS_TITLE,
  count: I18N_KEYS.SCAN_SNAPSHOTS_COUNT,
  failed: I18N_KEYS.SCAN_SNAPSHOTS_FAILED,
  empty: I18N_KEYS.SCAN_SNAPSHOTS_EMPTY,
};

describe("ListSection", () => {
  it("updates the table that stands when a new answer comes and does not build it again", async () => {
    const [round, setRound] = createSignal(1);
    const [answer] = createResource(round, (n) => Promise.resolve({ items: [`entry ${n}`] }));
    let built = 0;
    render(() => (
      <ListSection answer={answer} texts={TEXTS} entries={(list) => list.items.length}>
        {(list) => {
          built += 1;
          return <table data-testid="table">{list().items[0]}</table>;
        }}
      </ListSection>
    ));
    await waitFor(() => expect(screen.getByTestId("table").textContent).toBe("entry 1"));
    const table = screen.getByTestId("table");
    setRound(2);
    await waitFor(() => expect(screen.getByTestId("table").textContent).toBe("entry 2"));
    expect(screen.getByTestId("table")).toBe(table);
    expect(built).toBe(1);
  });
});
