import "../src/app/fonts.css";
import "../src/shared/theme/tokens.css";
import "../src/app/global.css";
import { render } from "solid-js/web";
import { currentLanguage, setLanguage } from "../src/shared/i18n/i18n";
import { Guide } from "./Guide";

const root = document.getElementById("root");
if (root) {
  setLanguage(currentLanguage());
  render(() => <Guide />, root);
}
