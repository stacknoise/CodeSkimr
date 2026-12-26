import type { MessageKey } from "../i18n/i18n";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { ApiError, type ErrorDetailMap } from "./client";
import type { ErrorCode } from "./error-codes.generated";

/** Why a read failed: a registered code, or `null` without one. The details are the variables of
 * the text of the code, if the answer had any (ADR 0296). The `status` is the HTTP status of an
 * answer that had no registered code. */
export type Failure = {
  code: ErrorCode | null;
  details?: ErrorDetailMap;
  status?: number;
  /** The call itself failed (a `TypeError` of `fetch`): the app cannot be reached. */
  unreachable?: boolean;
  /** Seconds the server asks to wait before the next try, if it said. */
  retryAfter?: number | null;
};

/** The failure behind a caught error. */
export function failed(error: unknown): Failure {
  return error instanceof ApiError
    ? {
        code: error.code,
        details: error.details,
        status: error.status,
        retryAfter: error.retryAfter,
      }
    : { code: null, unreachable: error instanceof TypeError };
}

/** The text of a failure that has no registered code: the general text `fallback` of the screen,
 * followed by the status the server answered with or by the note that the app cannot be reached. */
export function codelessText(failure: Failure, fallback: MessageKey): string {
  const what = t(fallback);
  if (failure.status !== undefined) {
    return `${what} ${t(I18N_KEYS.APP_LOAD_FAILED_STATUS, { status: failure.status })}`;
  }
  return failure.unreachable ? `${what} ${t(I18N_KEYS.APP_LOAD_FAILED_OFFLINE)}` : what;
}
