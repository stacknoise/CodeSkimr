import { ApiError, type ErrorDetailMap } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";

/** Why a read failed: a registered code, or `null` if the server could not be reached. The details
 * are the variables of the text of the code, if the answer had any (ADR 0296). */
export type Failure = { code: ErrorCode | null; details?: ErrorDetailMap };

/** The failure behind a caught error. */
export function failed(error: unknown): Failure {
  return error instanceof ApiError ? { code: error.code, details: error.details } : { code: null };
}
