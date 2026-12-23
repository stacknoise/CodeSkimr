import {
  TICKET_DOTS_ONLY,
  TICKET_HASH,
  TICKET_LINK_PLACEHOLDER,
  TICKET_LINK_SCHEMES,
} from "./consts";

/** The address of a ticket in the tracker, from the link template of the project; `null` if there
 * is no template or no safe address can be made. The number comes from a foreign repository, so it
 * is percent-encoded (`/`, `?`, `#` and the like cannot change the path or the query), a number of
 * dots only is refused, the leading `#` of `#412` is left out, and the result must still be an
 * address with a scheme of the short list. */
export function ticketLink(template: string, ticket: string): string | null {
  const bare = ticket.startsWith(TICKET_HASH) ? ticket.slice(TICKET_HASH.length) : ticket;
  if (template === "" || bare === "" || TICKET_DOTS_ONLY.test(bare)) {
    return null;
  }
  const address = template.split(TICKET_LINK_PLACEHOLDER).join(encodeURIComponent(bare));
  try {
    const parsed = new URL(address);
    return TICKET_LINK_SCHEMES.includes(parsed.protocol) ? parsed.href : null;
  } catch {
    return null;
  }
}
