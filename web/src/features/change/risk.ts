import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { RISK_LEVEL, RISK_REASON_JOIN, RISK_REASON_TEXT } from "./consts";
import type { ChangeAnswer, RiskOut, RiskReasonOut } from "./types";

/** The key under which a row finds its level: the list it is in and the id of its symbol. */
export function riskKey(cause: string, id: number): string {
  return `${cause}:${id}`;
}

/** The levels of the answer by the key of the row; empty for a server that sends none. */
export function riskIndex(answer: ChangeAnswer): ReadonlyMap<string, RiskOut> {
  return new Map((answer.risk ?? []).map((risk) => [riskKey(risk.cause, risk.id), risk]));
}

/** The text of one reason, with the number behind it if it has one. */
export function reasonText(reason: RiskReasonOut): string {
  const key = RISK_REASON_TEXT[reason.reason];
  return key === undefined ? reason.reason : t(key, { count: reason.count ?? 0 });
}

/** Why a symbol has its level, as one line: the hard reasons first, as the server sends them. */
export function reasonsText(risk: { reasons: readonly RiskReasonOut[] }): string {
  return risk.reasons.length === 0
    ? t(I18N_KEYS.CHANGE_VIEW_RISK_NONE)
    : risk.reasons.map(reasonText).join(RISK_REASON_JOIN);
}

/** How many listed symbols have each level. */
export interface RiskCounts {
  high: number;
  medium: number;
  routine: number;
}

/** Counts the listed symbols by level. */
export function riskCounts(answer: ChangeAnswer): RiskCounts {
  const levels = (answer.risk ?? []).map((risk) => risk.level);
  const count = (level: string) => levels.filter((each) => each === level).length;
  return {
    high: count(RISK_LEVEL.high),
    medium: count(RISK_LEVEL.medium),
    routine: count(RISK_LEVEL.routine),
  };
}

/** How many symbols have a changed interface whose usages were not read: their level may be too low. */
export function unreadCount(answer: ChangeAnswer): number {
  return (answer.risk ?? []).filter((risk) => !risk.usages_read).length;
}
