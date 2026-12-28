/** A symbol of the snapshot that a frame points to (`SymbolReport`). */
export interface TraceSymbol {
  id: number;
  name: string;
  kind: string;
  path: string;
  /** Counted from 1. */
  first_line: number;
  last_line: number;
}

/** One frame of the answer of `symbols.trace` (`FrameReport`). */
export interface TraceFrame {
  index: number;
  /** The qualified name the frame prints in the trace, also where nothing was found. */
  name: string;
  status: string;
  basis: string | null;
  line: number | null;
  line_in_symbol: boolean;
  symbol: TraceSymbol | null;
  candidates: TraceSymbol[];
}

/** The answer of `symbols.trace` (`TraceReport`): the frames in the order of the text. */
export interface TraceReport {
  snapshot: number;
  language: string;
  cut: boolean;
  frames: TraceFrame[];
}
