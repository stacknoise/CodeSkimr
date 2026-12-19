/** Attribute of `<html>` that names the theme (blueprint 15.3). */
export const THEME_ATTRIBUTE = "data-theme";
/** Media query of a system that is set to dark. */
export const DARK_QUERY = "(prefers-color-scheme: dark)";

/** The key in `localStorage` for the colours the user chose for languages. */
export const LANGUAGE_COLORS_STORAGE_KEY = "codeskimr.language-colors";
/** A colour as the colour field delivers it. */
export const HEX_COLOR_PATTERN = /^#[0-9a-f]{6}$/i;
/** The custom property that carries the colour of a language chip. */
export const LANGUAGE_COLOR_PROPERTY = "--language-color";
