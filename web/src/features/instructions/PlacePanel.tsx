import { For, Show } from "solid-js";
import { TEXT_SPACE } from "../../shared/ui/consts";
import { CHIP_SEPARATOR, INSTRUCTIONS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { Button, LinkButton } from "../../shared/ui/Button";
import { InheritedCards } from "./InheritedCards";
import { inheritedTexts } from "./inheritedStore";
import { ORIGIN, REQUEST, SCOPE_KIND, VISIBILITY } from "./consts";
import { whenLong } from "./format";
import { ApprovedBy, Author } from "./Marks";
import { MarkdownView } from "./MarkdownView";
import { scopeWord } from "./Scope";
import { askToOpen, type OpenRequest } from "./state";
import type { PlaceRead } from "./usePlace";
import type { Instruction, PlaceOut } from "./types";
import styles from "./PlacePanel.module.css";

/** Leads to the screen of the instructions and asks it to do `request` there. */
function goTo(request: OpenRequest): void {
  askToOpen(request);
  navigate(INSTRUCTIONS_ROUTE.path);
}

/** What a card says under its title: what it applies to, who wrote it and when (mock 56 c). */
function Meta(props: { row: Instruction }) {
  const scope = () => props.row.scope;
  return (
    <p class={styles.meta}>
      {scopeWord(scope().kind)}
      <Show when={scope().kind !== SCOPE_KIND.project}> {scope().name}</Show>
      {CHIP_SEPARATOR}
      <Author row={props.row} />
      {CHIP_SEPARATOR}
      {whenLong(props.row.updated, currentLanguage())}
      <Show when={props.row.visibility === VISIBILITY.own}>
        {CHIP_SEPARATOR}
        {t(I18N_KEYS.INSTR_PLACE_OWN)}
      </Show>
      <Show when={props.row.origin !== ORIGIN.person}>
        {CHIP_SEPARATOR}
        <ApprovedBy row={props.row} />
      </Show>
    </p>
  );
}

/** One instruction that applies here, with its text and the two ways to the page. */
function Card(props: { row: Instruction }) {
  return (
    <li class={styles.card}>
      <h3 class={styles.title}>{props.row.title}</h3>
      <Meta row={props.row} />
      <div class={styles.text}>
        <MarkdownView text={props.row.text ?? ""} />
      </div>
      <div class={styles.actions}>
        <Button onClick={() => goTo({ kind: REQUEST.open, id: props.row.id })}>
          {t(I18N_KEYS.INSTR_PLACE_OPEN)}
        </Button>
        <Button onClick={() => goTo({ kind: REQUEST.edit, id: props.row.id })}>
          {t(I18N_KEYS.INSTR_PLACE_EDIT)}
        </Button>
      </div>
    </li>
  );
}

/** The hint that proposals wait: they are not shown as cards, the decision is on the page. */
function ProposalHint(props: { count: number }) {
  return (
    <p class={styles.hint} role="status">
      {t(I18N_KEYS.INSTR_PLACE_PROPOSALS, { count: props.count })}
      {TEXT_SPACE}
      <LinkButton onClick={() => goTo({ kind: REQUEST.review })}>
        {t(I18N_KEYS.INSTR_PLACE_REVIEW)}
      </LinkButton>
    </p>
  );
}

/** The line over the cards: the title, how many apply here, and the button for a new section. */
function Head(props: { name: string; count: number | undefined }) {
  const shown = () =>
    props.count === undefined ? undefined : props.count + inheritedTexts().length;
  return (
    <div class={styles.head}>
      <b>{t(I18N_KEYS.INSTR_PLACE_TITLE)}</b>
      <Show when={shown() !== undefined}>
        <Pill tone={TONE.accent}>{t(I18N_KEYS.INSTR_PLACE_COUNT, { count: shown() ?? 0 })}</Pill>
      </Show>
      <Button
        title={t(I18N_KEYS.INSTR_PLACE_NEW_HINT)}
        onClick={() =>
          goTo({ kind: REQUEST.create, scope: { kind: SCOPE_KIND.symbol, name: props.name } })
        }
      >
        {t(I18N_KEYS.INSTR_PLACE_NEW)}
      </Button>
    </div>
  );
}

/** The cards of what was read, or the note that there is none, and the hint on proposals. */
function Cards(props: { out: PlaceOut }) {
  return (
    <>
      <Show
        when={props.out.instructions.length > 0}
        fallback={
          <Show when={inheritedTexts().length === 0}>
            <p class={styles.hint}>{t(I18N_KEYS.INSTR_PLACE_EMPTY)}</p>
          </Show>
        }
      >
        <ul class={styles.cards}>
          <For each={props.out.instructions}>{(row) => <Card row={row} />}</For>
        </ul>
      </Show>
      <InheritedCards />
      <Show when={props.out.proposals > 0}>
        <ProposalHint count={props.out.proposals} />
      </Show>
    </>
  );
}

/** The content of the tab Instructions (mock 56 c): the instructions that apply to the shown
 * symbol, from the inside out, and a button to write a new one for it. */
export function PlacePanel(props: { name: string; read: PlaceRead }) {
  return (
    <div class={styles.panel}>
      <Head name={props.name} count={props.read.answer()?.instructions.length} />
      <p class={styles.hint}>{t(I18N_KEYS.INSTR_PLACE_INTRO, { name: props.name })}</p>
      <Show
        when={!props.read.failed()}
        fallback={<p role="alert">{t(I18N_KEYS.INSTR_PLACE_FAILED)}</p>}
      >
        <Show
          when={props.read.answer()}
          fallback={<p class={styles.hint}>{t(I18N_KEYS.INSTR_PLACE_LOADING)}</p>}
        >
          {(out) => <Cards out={out()} />}
        </Show>
      </Show>
      <p class={styles.hint}>{t(I18N_KEYS.INSTR_PLACE_MARK_HINT)}</p>
    </div>
  );
}
