import { createSignal } from "solid-js";
import { TAB, type Tab } from "./consts";

const [tab, setTab] = createSignal<Tab>(TAB.check);

/** The tab of the screen "Conventions" that is shown; it is kept while the user is on other screens. */
export const shownTab = tab;
/** Shows another tab. */
export const showTab = setTab;
