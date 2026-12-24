import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { closeReleaseDialog, openReleaseScan, releaseRequest } from "./releaseRequest";
import { ReleaseDialog } from "./ReleaseDialog";

/** The dialog "Create release scan" while a request for it is open: from the button or from the
 * action "Make release" of a snapshot. */
function ReleaseDialogHost(props: { project: number }) {
  return (
    <Show when={releaseRequest()}>
      {(request) => (
        <ReleaseDialog project={props.project} request={request()} onClose={closeReleaseDialog} />
      )}
    </Show>
  );
}

/** The button "Create release scan" next to "New scan" (mock 146 a), and the dialog that it and the
 * action "Make release" of a snapshot open. */
export function ReleaseButton(props: { project: number }) {
  return (
    <>
      <Button title={t(I18N_KEYS.RELEASE_CREATE_TITLE)} onClick={openReleaseScan}>
        {t(I18N_KEYS.RELEASE_CREATE)}
      </Button>
      <ReleaseDialogHost project={props.project} />
    </>
  );
}
