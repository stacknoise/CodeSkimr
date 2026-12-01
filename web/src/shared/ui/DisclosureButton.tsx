/** The arrow button that folds a part of a list row open and shut. The look (the arrow and its
 * turn) comes from the two classes of the screen that uses it. */
export function DisclosureButton(props: {
  open: boolean;
  title: string;
  classes: { button: string; open: string };
  onToggle: () => void;
}) {
  return (
    <button
      type="button"
      class={props.classes.button}
      classList={{ [props.classes.open]: props.open }}
      aria-expanded={props.open}
      aria-label={props.title}
      title={props.title}
      onClick={props.onToggle}
    />
  );
}
