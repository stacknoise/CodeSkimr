// Fixture for the rule of no literals (ADR 0058). The expected values are in
// crates/adapters/parsing/tests/typescript_metrics.rs.

export function clean(items: number[]): number {
  let total = 0;
  for (const item of items) {
    total += 1;
  }
  return total + items[0] + item.length;
}

export function numbers(): number {
  return 42 + 0 + 1 + 2.5;
}

export function strings(name: string): string {
  const label = "x" + 'y';
  return `${name}!` + label + `plain`;
}

export function types(kind: "a" | "b", count: 3 = 3): "a" | "b" {
  return kind;
}

export function flags(value?: object): boolean {
  const table = { "key": true, other: null };
  return value === undefined || table.other === null || false;
}

function register(items: string[]): void {
  items.push("added");
  "use strict";
}

export class Holder {
  static LIMIT = 99;

  @Dec("x")
  method(): number[] {
    return [1, 2, 3];
  }
}

export function localConst(): number {
  const MAX = 99;
  const SUM = 2 * 50;
  const names = [`first`];
  return MAX + SUM + names.length;
}

export function raising(value?: string): string {
  if (value === undefined) {
    throw new Error("value is missing");
  }
  return value;
}

export function raisingComputed(value: string): never {
  throw new Error("bad " + value);
}

export function describing(value: string): string {
  console.warn("value is", value);
  return value || "";
}

export function returning(): string {
  return "kept";
}

export class Failure extends Error {
  constructor(name: string) {
    super("failed");
    this.name = name;
  }
}

export class Service {
  constructor(private readonly store: Store, private readonly clock: Clock) {}
}

export class Wired {
  private store: Store;
  constructor(store: Store, clock: Clock) {
    // keep them
    this.store = store;
    this.clock = clock.now;
  }
}

export class Working {
  constructor(store: Store) {
    this.store = store;
    this.count = store.size();
  }
}

export class Defaulted {
  constructor(events?: Events) {
    this.events = events ?? new NoEvents();
  }
}

export function raisingInterpolated(value: string): never {
  throw new Error(`bad ${value}`);
}

export function joined(a: string, b: string): string {
  return `${a}${b}`;
}

export function joinedWithSeparators(a: string, b: number): string {
  return `${a} ${b}%` + `${a}-${b}`;
}

export function joinedWithText(a: string): string {
  return `${a}-x`;
}

export class Seeded {
  constructor(store: Store) {
    this.store = store;
    this.label = '';
    this.options = [];
    this.cache = {};
    this.limit = 3;
  }
}

export class SeededFilled {
  constructor(store: Store) {
    this.store = store;
    this.options = [store];
  }
}

export function describingKeys(value: number) {
  return { "first": value, "second": value + 2 };
}

export function typeTests(value: unknown): boolean {
  return typeof value === "string" || "number" !== typeof value;
}

export function translated(i18n: Translator) {
  return i18n.t("save-button") + other("raw-text") + ensureName("field", "kept");
}

export function markupOnly(items: string[]) {
  return html`<ul class="list" role="list">${items}<li data-kind="a">•</li><br/></ul>`;
}

export function markupWithSentence(name: string) {
  return html`<p class="note">Saved ${name} now</p>`;
}

export function markupWithTitle() {
  return html`<button title="Save the file">+</button>`;
}

export function markupWithSize() {
  return svg`<path class="glyph" d="M0 0h24v24"/>`;
}

export function markupWithSmallNumbers() {
  return svg`<path d="M0 1"/>`;
}

export function otherTag(name: string) {
  return css`<b>${name}</b>`;
}

export function markupWithForeignText() {
  return html`<p class="note">Größe</p>`;
}

export function markupWithJapaneseText() {
  return html`<p>保存</p>`;
}

export function markupWithLiteralInSubstitution(items: string[]) {
  return html`<ul class="list">${items.join(", ")}</ul>`;
}

export function cast(value: unknown): number {
  return (5 as number) + (value as number) + 0;
}
