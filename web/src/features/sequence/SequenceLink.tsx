import type { JSX } from "solid-js";
import type { TypeFocus } from "../../shared/navigation/navigation";
import { ExplorerLink } from "../explorer/ExplorerLink";
import { explorerPlace } from "../explorer/explorer";
import type { Place } from "../usages/types";
import { rememberLeft } from "./sequence";

/** A jump from the sequence to another symbol in the explorer. It remembers where the user came
 * from, so that the button "Back" can lead there again, over several levels. */
export function SequenceLink(props: { place: Place; children: JSX.Element }) {
  let from: TypeFocus | null = null;
  return (
    <ExplorerLink
      place={props.place}
      onStart={() => {
        from = explorerPlace();
      }}
      onJump={() => rememberLeft(from)}
    >
      {props.children}
    </ExplorerLink>
  );
}
