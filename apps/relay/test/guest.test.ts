import { describe, expect, it } from "vitest";
import { concat, utf8 } from "../src/bytes";
import { GUEST_MAX, GUEST_TTL_MAX, parseGuestSet } from "../src/guest";
import { ticketHash } from "../src/pair";
import { bytesOf, closeFrame, controlFrame, controlOf, machineUrl, makeKeys, newIp, newMachine, openSocket, randomKey, register, type Socket } from "./helpers";

interface Rig {
  machine: string;
  keys: Awaited<ReturnType<typeof makeKeys>>;
  desktop: Socket;
}

let counter = 0;

function newTicket(): string {
  counter += 1;
  return `gt${String(counter).padStart(4, "0")}${"B".repeat(16)}`;
}

async function rig(): Promise<Rig> {
  const machine = newMachine();
  const keys = await makeKeys();
  await register(machine, keys, randomKey());
  const desktop = (await openSocket(await machineUrl(machine, keys))).socket!;
  return { machine, keys, desktop };
}

function setFrame(list: Array<Record<string, unknown>>): Uint8Array {
  return concat(new Uint8Array([0, 0]), utf8(JSON.stringify({ t: "guest.set", list })));
}

async function arm(r: Rig, rows: Array<{ ticket: string; ttl: number; used?: boolean }>): Promise<void> {
  const list = await Promise.all(rows.map(async (x) => ({ h: await ticketHash(x.ticket), ttl: x.ttl, ...(x.used ? { used: true } : {}) })));
  r.desktop.sendBinary(setFrame(list));
  await r.desktop.idle(50);
}

function guest(r: Rig, ticket: string, ip = newIp()) {
  return openSocket(`/p/${r.machine}?gt=${ticket}`, { ip });
}

describe("guest share links over the relay", () => {
  it("parses guest.set strictly", () => {
    const h = "A".repeat(43);
    expect(parseGuestSet({ list: [{ h, ttl: 60 }] }, 100)).toEqual([{ h, exp: 160, used: false }]);
    expect(parseGuestSet({ list: [{ h, ttl: 60, used: true }] }, 100)).toEqual([{ h, exp: 160, used: true }]);
    expect(parseGuestSet({ list: [] }, 100)).toEqual([]);
    expect(parseGuestSet({ list: [{ h, ttl: 0 }] }, 100)).toBeNull();
    expect(parseGuestSet({ list: [{ h, ttl: GUEST_TTL_MAX + 1 }] }, 100)).toBeNull();
    expect(parseGuestSet({ list: [{ h: "x", ttl: 60 }] }, 100)).toBeNull();
    expect(parseGuestSet({ list: [{ h, ttl: 60 }, { h, ttl: 60 }] }, 100)).toBeNull();
    expect(parseGuestSet({ list: [{ h, ttl: 60, used: "yes" }] }, 100)).toBeNull();
    expect(parseGuestSet({ list: "nope" }, 100)).toBeNull();
    const many = Array.from({ length: GUEST_MAX + 1 }, (_, i) => ({ h: String(i).padStart(43, "A"), ttl: 60 }));
    expect(parseGuestSet({ list: many }, 100)).toBeNull();
  });

  it("a ticket opens one guest conn marked guest, and reuse is closed 4401", async () => {
    const r = await rig();
    const ticket = newTicket();
    await arm(r, [{ ticket, ttl: 600 }]);
    const ip = newIp();
    const g = (await guest(r, ticket, ip)).socket!;
    expect(controlOf(await r.desktop.next())).toEqual({ t: "open", conn: 1, ip, guest: true });
    g.sendBinary(new Uint8Array([4, 5]));
    expect(Array.from(bytesOf(await r.desktop.next()))).toEqual([0, 1, 4, 5]);
    const again = (await guest(r, ticket)).socket!;
    expect(await again.closed()).toEqual({ code: 4401, reason: "used" });
    expect((await (await guest(r, newTicket())).socket!.closed()).reason).toBe("bad ticket");
    expect((await (await guest(r, "short")).socket!.closed()).code).toBe(4401);
  });

  it("revoke from the desktop closes the open guest with 4401 and kills the ticket", async () => {
    const r = await rig();
    const a = newTicket();
    const b = newTicket();
    await arm(r, [{ ticket: a, ttl: 600 }, { ticket: b, ttl: 600 }]);
    const g = (await guest(r, a)).socket!;
    await r.desktop.next();
    await arm(r, [{ ticket: b, ttl: 600 }]);
    expect(await g.closed()).toEqual({ code: 4401, reason: "revoked" });
    expect(Array.from(bytesOf(await r.desktop.next()))).toEqual(Array.from(controlFrame("close", 1)));
    expect((await (await guest(r, a)).socket!.closed()).reason).toBe("bad ticket");
    expect((await guest(r, b)).status).toBe(101);
  });

  it("a desktop close 4401 reaches the guest, and a used flag from the desktop is kept", async () => {
    const r = await rig();
    const ticket = newTicket();
    await arm(r, [{ ticket, ttl: 600 }]);
    const g = (await guest(r, ticket)).socket!;
    await r.desktop.next();
    r.desktop.sendBinary(closeFrame(1, 4401));
    expect((await g.closed()).code).toBe(4401);
    await arm(r, [{ ticket, ttl: 600 }]);
    expect((await (await guest(r, ticket)).socket!.closed()).reason).toBe("used");
    const marked = newTicket();
    await arm(r, [{ ticket: marked, ttl: 600, used: true }]);
    expect((await (await guest(r, marked)).socket!.closed()).reason).toBe("used");
  });

  it("an expired link refuses new guests and cuts an open one on its next frame", async () => {
    const r = await rig();
    const ticket = newTicket();
    const late = newTicket();
    await arm(r, [{ ticket, ttl: 1 }, { ticket: late, ttl: 1 }]);
    const g = (await guest(r, ticket)).socket!;
    await r.desktop.next();
    await new Promise((done) => setTimeout(done, 2100));
    g.sendBinary(new Uint8Array([1]));
    expect(await g.closed()).toEqual({ code: 4401, reason: "expired" });
    expect((await (await guest(r, late)).socket!.closed()).reason).toBe("expired");
  });

  it("a new desktop connection drops every guest ticket", async () => {
    const r = await rig();
    const ticket = newTicket();
    await arm(r, [{ ticket, ttl: 600 }]);
    await openSocket(await machineUrl(r.machine, r.keys));
    expect((await (await guest(r, ticket)).socket!.closed()).reason).toBe("bad ticket");
  });

  it("racing sockets with one ticket: exactly one wins", async () => {
    const r = await rig();
    const ticket = newTicket();
    await arm(r, [{ ticket, ttl: 600 }]);
    const tries = await Promise.all([guest(r, ticket), guest(r, ticket), guest(r, ticket)]);
    const verdicts = await Promise.all(tries.map((t) => t.socket!.closed().then((c) => c.code, () => "open")));
    expect(verdicts.filter((v) => v === "open")).toHaveLength(1);
    expect(verdicts.filter((v) => v === 4401)).toHaveLength(2);
  }, 20_000);
});
