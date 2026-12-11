export class StageElement {
  render(): string { return this.header() + this.body(); }
  header(): string { return "h"; }
  body(): string { return ""; }
  attach(parent: StageElement): void { void parent; }
}
export class Drum extends StageElement {
  body(): string { return "drum"; }
}
export class Wheel extends StageElement {
  body(): string { return "wheel"; }
}
