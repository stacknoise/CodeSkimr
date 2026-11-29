import { createContext, useContext, type JSX } from "solid-js";
import { activeProject } from "../../shared/project/active";
import { whileScanning } from "../projects/busy";

const ProjectOfCard = createContext<number | null>(null);

/** Says which project the notes, tasks and marks below belong to, so that the buttons that write
 * to it are greyed out while a scan of exactly that project runs. */
export function InProject(props: { project: number; children: JSX.Element }) {
  return <ProjectOfCard.Provider value={props.project}>{props.children}</ProjectOfCard.Provider>;
}

/** The attributes of a button that writes to the project of the card: spread them onto it. */
export function useScanLock() {
  const project = useContext(ProjectOfCard);
  // Outside of `InProject` the open project counts.
  return whileScanning(() => project ?? activeProject());
}
