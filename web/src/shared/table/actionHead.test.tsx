import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { I18N_KEYS } from "../i18n/keys";
import { createTableColumns } from "./columns";
import { SortHeads } from "./SortHeads";

const HEADS = [{ id: "name", label: I18N_KEYS.TABLE_COLUMN_ACTIONS }];

function Sample(props: { action: boolean }) {
  const columns = createTableColumns("action-head-test", ["name"], props.action);
  return (
    <table>
      <thead>
        <SortHeads columns={columns} heads={HEADS} sort={null} onSort={() => undefined} />
      </thead>
    </table>
  );
}

describe("the head of a column of buttons", () => {
  it("is named Actions in a table that has such a column", () => {
    render(() => <Sample action />);
    expect(screen.getAllByRole("columnheader")).toHaveLength(2);
    expect(screen.getAllByText("Actions").length).toBeGreaterThan(1);
  });

  it("is not added to a table without one", () => {
    render(() => <Sample action={false} />);
    expect(screen.getAllByRole("columnheader")).toHaveLength(1);
  });
});
