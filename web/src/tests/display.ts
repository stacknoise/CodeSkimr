import { fireEvent, screen } from "@solidjs/testing-library";

/** Opens the menu "Display" of a toolbar of the dependencies page (the switches are inside). */
export async function openDisplay(name: RegExp = /^Display/): Promise<void> {
  fireEvent.click(await screen.findByRole("button", { name }));
}
