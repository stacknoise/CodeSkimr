/** A symbol on the screen (`Place` in crates/app/src/ui_commands/usages.rs). */
export interface PlaceOut {
  id: number;
  qualified_name: string;
  kind: string;
  layer: string | null;
}

/** A column of the diagram. */
export interface Participant {
  key: string;
  name: string;
  module: string;
}

/** One call, an arrow (`Call` in crates/app/src/ui_commands/symbol_sequence.rs). */
export interface CallOut {
  number: number;
  depth: number;
  from: number;
  to: number;
  caller: PlaceOut;
  callee: PlaceOut;
  path: string;
  line: number;
  confidence: string;
  verified: boolean;
  candidates: PlaceOut[];
}

/** The answer of `symbols.sequence`. */
export interface SequenceAnswer {
  snapshot: number;
  start: PlaceOut;
  depth: number;
  participants: Participant[];
  calls: CallOut[];
  cut: number;
}
