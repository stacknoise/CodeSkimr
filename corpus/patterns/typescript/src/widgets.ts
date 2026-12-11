const DRUM = "d";
const WHEEL = "w";

export class StageElement {
  render(): string { return this.header() + this.body(); }
  header(): string { return ""; }
  body(): string { return ""; }
  attach(parent: StageElement): void { void parent; }
}
export class Drum extends StageElement {
  body(): string { return DRUM; }
}
export class Wheel extends StageElement {
  body(): string { return WHEEL; }
}
