import { resetInherited } from "./inheritedStore";
import { resetInstructionsFilter } from "./InstructionsScreen";
import { resetReviewChoice } from "./ReviewTab";
import { resetReviewSort } from "./ReviewTable";
import { resetInstructionsView } from "./state";
import { resetInstructions } from "./store";
import { resetInstructionsSort } from "./Table";

/** Forgets everything the screen of the instructions keeps while the app runs (the tests). */
export function resetScreen(): void {
  resetInstructions();
  resetInherited();
  resetInstructionsView();
  resetInstructionsFilter();
  resetInstructionsSort();
  resetReviewSort();
  resetReviewChoice();
}
