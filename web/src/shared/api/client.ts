import { getToken, invalidateToken } from "../session/token";
import {
  BEARER_PREFIX,
  HEADER_AUTHORIZATION,
  HEADER_CONTENT_TYPE,
  HEADER_RETRY_AFTER,
  MEDIA_JSON,
  METHOD_GET,
  RETRY_AFTER_MAX_SECONDS,
  SECONDS_ONLY,
  STATUS_UNAUTHORIZED,
  TOKEN_REFUSED_CODE,
} from "./consts";
import { ERROR_CODES, type ErrorCode } from "./error-codes.generated";

/** A failed call of the local server: the registered code it answered with, if any. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: ErrorCode | null,
    /** Seconds the server asks to wait (`Retry-After`), `null` if it did not say or not in seconds. */
    readonly retryAfter: number | null = null,
    /** The details of the error body (ADR 0296): variables of the text of the code. */
    readonly details: ErrorDetailMap = {},
  ) {
    super(code ?? String(status));
  }
}

/** The details of an error: fixed name to cleaned value. */
export type ErrorDetailMap = Record<string, string>;

/** Options of [`api`]. */
export interface ApiOptions {
  method?: string;
  /** JSON body. */
  body?: unknown;
  /** Send this token instead of the one of the session. */
  token?: string | null;
  /** Stops the call: `fetch` then rejects with the reason of the signal. */
  signal?: AbortSignal;
}

function knownCode(value: unknown): ErrorCode | null {
  return typeof value === "string" && value in ERROR_CODES ? (value as ErrorCode) : null;
}

/** The wait in seconds of a `Retry-After` header; a date or a text is not used. */
function retryAfterOf(response: Response): number | null {
  const value = response.headers.get(HEADER_RETRY_AFTER);
  if (value === null || !SECONDS_ONLY.test(value)) {
    return null;
  }
  const seconds = Number(value);
  return seconds > 0 && seconds <= RETRY_AFTER_MAX_SECONDS ? seconds : null;
}

/** The details of an error body: only entries with a text name and a text value; none if the body
 * has no list. */
function detailsOf(body: { details?: unknown }): ErrorDetailMap {
  // No prototype: a name such as `__proto__` is then an ordinary key.
  const found: ErrorDetailMap = Object.create(null) as ErrorDetailMap;
  if (!Array.isArray(body.details)) {
    return found;
  }
  for (const entry of body.details as { name?: unknown; value?: unknown }[]) {
    if (typeof entry?.name === "string" && typeof entry.value === "string") {
      found[entry.name] = entry.value;
    }
  }
  return found;
}

async function codeOf(
  response: Response,
): Promise<{ code: ErrorCode | null; details: ErrorDetailMap }> {
  try {
    const body = (await response.json()) as { code?: unknown; details?: unknown };
    return { code: knownCode(body.code), details: detailsOf(body) };
  } catch {
    return { code: null, details: {} };
  }
}

/** Whether a 401 with this code says that the token itself is wrong: `API-401`, or an answer
 * without a registered code. */
function refusesToken(code: ErrorCode | null): boolean {
  return code === null || code === TOKEN_REFUSED_CODE;
}

/** Calls the local server and returns the JSON answer. The token of the session goes into the
 * `Authorization` header and nowhere else. A refused token ends the session (the UI then asks to
 * open CodeSkimr again).
 *
 * @throws ApiError for every answer that is not a success. A network failure is a `TypeError`.
 */
export async function api<T>(path: string, options: ApiOptions = {}): Promise<T> {
  const headers = new Headers();
  const token = options.token === undefined ? getToken() : options.token;
  if (token) {
    headers.set(HEADER_AUTHORIZATION, `${BEARER_PREFIX}${token}`);
  }
  if (options.body !== undefined) {
    headers.set(HEADER_CONTENT_TYPE, MEDIA_JSON);
  }
  const response = await fetch(path, {
    method: options.method ?? METHOD_GET,
    headers,
    ...(options.signal === undefined ? {} : { signal: options.signal }),
    ...(options.body === undefined ? {} : { body: JSON.stringify(options.body) }),
  });
  if (!response.ok) {
    const { code, details } = await codeOf(response);
    // Other permission-class errors (e.g. `SRC-401` for a Git repository that wants credentials)
    // also answer 401, but the token of the session is fine then.
    if (response.status === STATUS_UNAUTHORIZED && token && refusesToken(code)) {
      invalidateToken();
    }
    throw new ApiError(response.status, code, retryAfterOf(response), details);
  }
  return (await response.json()) as T;
}

/** The registered code of a failed call, `null` for an error without one (a lost connection). */
export function errorCodeOf(error: unknown): ErrorCode | null {
  return error instanceof ApiError ? error.code : null;
}
