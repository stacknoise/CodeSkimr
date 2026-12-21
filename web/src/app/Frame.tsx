import { Show, type JSX } from "solid-js";
import { Bell } from "../features/alerts/Bell";
import { HelpLink } from "../features/help/HelpLink";
import { JobsButton } from "../features/jobs/JobsButton";
import { SearchField } from "../features/search/SearchField";
import { t } from "../shared/i18n/i18n";
import { I18N_KEYS } from "../shared/i18n/keys";
import { groupOf } from "../features/projects/groups";
import { activeProject } from "../shared/project/active";
import { cx } from "../shared/ui/cx";
import { onExportPage } from "../shared/ui/exportPage";
import { Icon } from "../shared/ui/Icon";
import { BREADCRUMB_SLASH, CURRENT_PAGE, LOGO_LETTER, RAIL_OWNER, type Route } from "./consts";
import styles from "./App.module.css";
import { scanLockReason } from "./railLock";
import { currentPath, hrefOf, navigate } from "./router";

/** A button of the rail that cannot be used, with the reason as its tooltip: no project is open,
 * or a scan of the open project runs (`reason`). */
function ShutLink(props: { route: Route; reason: string; on: boolean }) {
  return (
    <span
      class={cx(styles.railButton, styles.shut, props.on && styles.on)}
      role="link"
      aria-disabled={true}
      aria-label={t(props.route.label)}
      title={props.reason}
    >
      <Icon name={props.route.icon} />
    </span>
  );
}

/** Why the button of `route` is shut because of the open project, or `undefined`: no project is
 * open, or a main project is, which holds no data of its own for most screens. */
function projectLockReason(route: Route): string | undefined {
  if (route.needsProject !== true) {
    return undefined;
  }
  const project = activeProject();
  if (project === null) {
    return t(I18N_KEYS.NAV_NEEDS_PROJECT, { name: t(route.label) });
  }
  return route.worksForMain !== true && groupOf(project) !== null
    ? t(I18N_KEYS.NAV_NEEDS_SUB_PROJECT, { name: t(route.label) })
    : undefined;
}

/** One button of the rail: it shows its screen without loading the page again. */
export function RailLink(props: { route: Route }) {
  const active = () => (RAIL_OWNER[currentPath()] ?? currentPath()) === props.route.path;
  const reason = () => projectLockReason(props.route) ?? scanLockReason(props.route);
  return (
    <Show
      when={reason() === undefined}
      fallback={<ShutLink route={props.route} reason={reason() ?? ""} on={active()} />}
    >
      <a
        href={hrefOf(props.route.path)}
        class={cx(styles.railButton, active() && styles.on)}
        aria-label={t(props.route.label)}
        title={t(props.route.label)}
        aria-current={active() ? CURRENT_PAGE : undefined}
        onClick={(event) => {
          event.preventDefault();
          navigate(props.route.path);
        }}
      >
        <Icon name={props.route.icon} />
      </a>
    </Show>
  );
}

/** The top bar of every screen: name, what the screen belongs to (`children`, see `Crumb`) and
 * the quick search (blueprint 15.2). */
export function TopBar(props: { children?: JSX.Element }) {
  return (
    <header class={styles.top}>
      <div class={styles.brand}>
        <span class={styles.logo}>{LOGO_LETTER}</span>
        <span class={styles.name}>{t(I18N_KEYS.APP_NAME)}</span>
      </div>
      {props.children}
      <SearchField />
      <Show when={!onExportPage()}>
        <HelpLink />
        <JobsButton />
        <Bell />
      </Show>
    </header>
  );
}

/** The project in the top bar: a slash and the name, a link to the projects when `href` is
 * given. With `muted` the name has the colour of an inactive element (the main project in front of
 * its sub project). */
export function Crumb(props: { name: string; href?: string; muted?: boolean }) {
  return (
    <>
      <span class={styles.slash} aria-hidden={true}>
        {BREADCRUMB_SLASH}
      </span>
      <Show
        when={props.href}
        fallback={<b class={props.muted ? styles.crumbMuted : styles.crumb}>{props.name}</b>}
      >
        {(href) => (
          <a
            class={props.muted ? styles.crumbMuted : styles.crumb}
            href={hrefOf(href())}
            onClick={(event) => {
              event.preventDefault();
              navigate(href());
            }}
          >
            {props.name}
          </a>
        )}
      </Show>
    </>
  );
}
