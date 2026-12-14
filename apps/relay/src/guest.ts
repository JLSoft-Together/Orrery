import { sameText, ticketHash, validTicket } from "./pair";

export const GUEST_TTL_MAX = 86_400;
export const GUEST_MAX = 8;

const HASH = /^[A-Za-z0-9_-]{43}$/;

export interface GuestRow {
  h: string;
  exp: number;
  used: boolean;
}

export type GuestVerdict = { ok: true; h: string; exp: number } | { ok: false; reason: "bad ticket" | "used" | "expired" };

export function parseGuestSet(value: Record<string, unknown>, nowSec: number): GuestRow[] | null {
  const list = value.list;
  if (!Array.isArray(list) || list.length > GUEST_MAX) return null;
  const out: GuestRow[] = [];
  for (const item of list) {
    if (typeof item !== "object" || item === null || Array.isArray(item)) return null;
    const { h, ttl, used } = item as Record<string, unknown>;
    if (typeof h !== "string" || !HASH.test(h) || out.some((r) => r.h === h)) return null;
    if (typeof ttl !== "number" || !Number.isSafeInteger(ttl) || ttl < 1 || ttl > GUEST_TTL_MAX) return null;
    if (used !== undefined && typeof used !== "boolean") return null;
    out.push({ h, exp: nowSec + ttl, used: used === true });
  }
  return out;
}

export function guestTag(h: string): string {
  return `g:${h}`;
}

export class GuestTickets {
  constructor(private readonly sql: SqlStorage) {
    sql.exec("CREATE TABLE IF NOT EXISTS guest (h TEXT PRIMARY KEY, exp INTEGER NOT NULL, used INTEGER NOT NULL DEFAULT 0)");
  }

  set(rows: GuestRow[]): string[] {
    const keep = new Set(rows.map((r) => r.h));
    const removed = this.sql
      .exec<{ h: string }>("SELECT h FROM guest")
      .toArray()
      .map((r) => r.h)
      .filter((h) => !keep.has(h));
    for (const h of removed) this.sql.exec("DELETE FROM guest WHERE h = ?", h);
    for (const r of rows) {
      this.sql.exec(
        "INSERT INTO guest (h, exp, used) VALUES (?, ?, ?) ON CONFLICT(h) DO UPDATE SET exp = excluded.exp, used = MAX(guest.used, excluded.used)",
        r.h,
        r.exp,
        r.used ? 1 : 0,
      );
    }
    return removed;
  }

  clear(): void {
    this.sql.exec("DELETE FROM guest");
  }

  async check(ticket: string, nowSec: number): Promise<GuestVerdict> {
    if (!validTicket(ticket)) return { ok: false, reason: "bad ticket" };
    const hashed = await ticketHash(ticket);
    const rows = this.sql.exec<{ h: string; exp: number; used: number }>("SELECT h, exp, used FROM guest").toArray();
    const row = rows.find((r) => sameText(r.h, hashed));
    if (!row) return { ok: false, reason: "bad ticket" };
    if (nowSec >= row.exp) return { ok: false, reason: "expired" };
    if (row.used !== 0) return { ok: false, reason: "used" };
    return { ok: true, h: row.h, exp: row.exp };
  }

  spend(h: string, nowSec: number): boolean {
    return this.sql.exec("UPDATE guest SET used = 1 WHERE h = ? AND used = 0 AND exp > ?", h, nowSec).rowsWritten > 0;
  }
}
