import assert from "node:assert/strict";
import { test } from "node:test";
import { findForbidden } from "./wording.mjs";

test("finds test and release remarks", () => {
  assert.equal(findForbidden("so hat es der Handtest von rc.6 bestätigt").length, 2);
  assert.equal(findForbidden("confirmed by the hand test").length, 1);
  assert.equal(findForbidden("Not yet checked in the app itself").length, 1);
  assert.equal(findForbidden("Tell us if the app behaves differently").length, 1);
  assert.equal(findForbidden("TODO write this").length, 1);
  assert.equal(findForbidden("Der Filter (ADR 0171) zeigt Treffer").length, 1);
  assert.equal(findForbidden("The filter, ADR-171, shows hits").length, 1);
});

test("leaves product text alone", () => {
  assert.equal(findForbidden("Exit code 9 is a bug; run `codeskimr scan` again.").length, 0);
  assert.equal(findForbidden("Kind (call, read, write, test and so on)").length, 0);
  assert.equal(findForbidden("Abnahme der Werte").length, 0);
  assert.equal(findForbidden("please try again").length, 0);
  assert.equal(findForbidden("manual testing is not needed").length, 0);
  assert.equal(findForbidden("Ein Release Candidate ist eine Vorabversion.").length, 0);
  assert.equal(findForbidden("Rc is a unit name").length, 0);
  assert.equal(findForbidden("Die Adresse steht im Feld ADRESSE").length, 0);
});

test("skips exempt lines and fenced code", () => {
  assert.equal(findForbidden("TODO marker <!-- wording-ok -->").length, 0);
  assert.equal(findForbidden("```\nTODO\n```").length, 0);
  assert.equal(findForbidden("```\nx\n```\nTODO").length, 1);
});

test("finds internal notes", () => {
  assert.equal(findForbidden("<!-- Generated from the program -->").length >= 2, true);
  assert.equal(findForbidden("Erzeugt mit `node tools/manual/parameters.mjs --write`").length >= 1, true);
  assert.equal(findForbidden("Siehe `docs/cli.md`.").length, 1);
  assert.equal(findForbidden("Die Werte stehen in `config/default.toml`.").length, 1);
  assert.equal(findForbidden("Do not edit it by hand.").length, 1);
  assert.equal(findForbidden("Nicht von Hand ändern.").length, 1);
  assert.equal(findForbidden("Der RC wird gebaut.").length, 1);
});

test("leaves product paths alone", () => {
  assert.equal(findForbidden("`codeskimr export shop --html docs/shop.html`").length, 0);
  assert.equal(findForbidden("Pfad `web/src/api/*`").length, 0);
  assert.equal(findForbidden("Die Regel wird von Hand geschrieben.").length, 0);
});
