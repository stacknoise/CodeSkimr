import assert from "node:assert/strict";
import { test } from "node:test";
import { findForbidden } from "./wording.mjs";

test("finds test and release remarks", () => {
  assert.equal(findForbidden("so hat es der Handtest von rc.6 bestätigt").length, 2);
  assert.equal(findForbidden("Not yet checked in the app itself").length, 1);
  assert.equal(findForbidden("Tell us if the app behaves differently").length, 1);
  assert.equal(findForbidden("TODO write this").length, 1);
});

test("leaves product text alone", () => {
  assert.equal(findForbidden("Exit code 9 is a bug; run `codeskimr scan` again.").length, 0);
  assert.equal(findForbidden("Kind (call, read, write, test and so on)").length, 0);
});
