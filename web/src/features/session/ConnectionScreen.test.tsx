import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { KIND, REASON } from "../../shared/session/consts";
import { ConnectionScreen } from "./ConnectionScreen";
import { UNREACHABLE_CODE } from "./consts";

describe("the connection screen", () => {
  it("names the code of an unreachable server and offers to copy the details", () => {
    render(() => <ConnectionScreen state={{ kind: KIND.reopen, reason: REASON.unreachable }} />);
    expect(screen.getByText(UNREACHABLE_CODE)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Copy details" })).toBeInTheDocument();
  });

  it("has no code for a launch code that was used already", () => {
    render(() => <ConnectionScreen state={{ kind: KIND.reopen, reason: REASON.codeInvalid }} />);
    expect(screen.queryByRole("button", { name: "Copy details" })).toBeNull();
  });
});
