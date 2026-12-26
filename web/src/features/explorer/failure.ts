import { ApiError, type ErrorDetailMap } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";

/** Why a read failed: a registered code, or `null` without one. The details are the variables of
 * the text of the code, if the answer had any (ADR 0296). The `status` is the HTTP status of an
 * answer that had no registered code. */
export type Failure = {
  code: ErrorCode | null;
  details?: ErrorDetailMap;
  status?: number;
  /** The call itself failed (a `TypeError` of `fetch`): the app cannot be reached. */
  unreachable?: boolean;
};

/** The failure behind a caught error. */
export function failed(error: unknown): Failure {
  return error instanceof ApiError
    ? { code: error.code, details: error.details, status: error.status }
    : { code: null, unreachable: error instanceof TypeError };
}
