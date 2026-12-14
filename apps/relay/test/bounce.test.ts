import { describe, expect, it } from "vitest";
import worker from "../src/index";
import type { Env } from "../src/env";
import { newIp, send } from "./helpers";

const CERT = Array.from({ length: 32 }, (_, i) => i.toString(16).padStart(2, "0").toUpperCase()).join(":");

const ANDROID = "Mozilla/5.0 (Linux; Android 15)";
const IPHONE = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";
const IPAD = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
const DESKTOP = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

describe("bounce page", () => {
  it("renders English with the intent and orrery-remote links on Android", async () => {
    const res = await send("/o/machine-0001/pane-1", { headers: { "accept-language": "en-US,en;q=0.9", "user-agent": ANDROID } });
    expect(res.status).toBe(200);
    expect(res.headers.get("content-type")).toContain("text/html");
    expect(res.headers.get("content-security-policy")).toContain("default-src 'none'");
    const html = await res.text();
    expect(html).toContain('<html lang="en">');
    expect(html).toContain('href="orrery-remote://m/machine-0001/p/pane-1"');
    expect(html).toContain("intent://m/machine-0001/p/pane-1");
  });

  it("renders Vietnamese by Accept-Language", async () => {
    const html = await (await send("/o/m1/p1", { headers: { "accept-language": "vi-VN,vi;q=0.9", "user-agent": ANDROID } })).text();
    expect(html).toContain('<html lang="vi">');
    expect(html).toContain("Mở app");
  });

  it("sends iPhone, iPad, desktop and unknown browsers to the web app pane route", async () => {
    for (const ua of [IPHONE, IPAD, DESKTOP, undefined]) {
      const res = await send("/o/machine-0001/pane-1", { headers: ua ? { "user-agent": ua } : {}, redirect: "manual" });
      expect(res.status).toBe(302);
      expect(res.headers.get("location")).toBe("/app/m/machine-0001/p/pane-1");
      expect(res.headers.get("cache-control")).toBe("no-store");
      expect(res.headers.get("vary")).toContain("User-Agent");
      expect(await res.text()).toBe("");
    }
  });

  it("keeps the redirect to machine and pane only, with no query from the link", async () => {
    const res = await send("/o/m1/p1?token=secret&x=1", { headers: { "user-agent": IPHONE }, redirect: "manual" });
    expect(res.status).toBe(302);
    expect(res.headers.get("location")).toBe("/app/m/m1/p/p1");
  });

  it("adds the Android intent link for Android user agents", async () => {
    const html = await (await send("/o/m1/p1", { headers: { "user-agent": "Mozilla/5.0 (Linux; Android 15)" } })).text();
    expect(html).toContain("intent://m/m1/p/p1#Intent;scheme=orrery-remote;package=dev.ccm.orrery.remote;end");
    expect(html).toContain('href="orrery-remote://m/m1/p/p1"');
  });

  it("rejects ids that could break out of the link", async () => {
    expect((await send("/o/m1/%22%3Cscript%3E")).status).toBe(404);
    expect((await send("/o/m%201/p1")).status).toBe(404);
    expect((await send("/o/m1")).status).toBe(404);
  });
});

describe("well-known files", () => {
  const baseEnv = { ANDROID_CERT_SHA256: "" } as unknown as Env;

  it("assetlinks is 404 until a certificate is configured", async () => {
    const empty = await worker.fetch(new Request("https://relay.test/.well-known/assetlinks.json"), baseEnv);
    expect(empty.status).toBe(404);
    const withCert = await worker.fetch(
      new Request("https://relay.test/.well-known/assetlinks.json"),
      { ...baseEnv, ANDROID_CERT_SHA256: CERT } as Env,
    );
    expect(withCert.status).toBe(200);
    const body = (await withCert.json()) as Array<{ target: { package_name: string; sha256_cert_fingerprints: string[] } }>;
    expect(body[0].target.package_name).toBe("dev.ccm.orrery.remote");
    expect(body[0].target.sha256_cert_fingerprints).toEqual([CERT]);
    const junk = await worker.fetch(
      new Request("https://relay.test/.well-known/assetlinks.json"),
      { ...baseEnv, ANDROID_CERT_SHA256: "nope" } as Env,
    );
    expect(junk.status).toBe(404);
  });

  it("does not serve apple-app-site-association", async () => {
    const res = await send("/.well-known/apple-app-site-association");
    expect(res.status).toBe(404);
  });
});

describe("rate limit", () => {
  it("answers 429 once an IP exceeds 30 upgrade attempts a minute", async () => {
    const ip = newIp();
    const statuses: number[] = [];
    for (let i = 0; i < 34; i++) {
      const res = await send("/p/machine-never?t=x", { headers: { upgrade: "websocket" }, ip });
      statuses.push(res.status);
    }
    expect(statuses.slice(0, 30).every((s) => s === 404)).toBe(true);
    expect(statuses.slice(30).every((s) => s === 429)).toBe(true);
    const other = await send("/p/machine-never?t=x", { headers: { upgrade: "websocket" }, ip: newIp() });
    expect(other.status).toBe(404);
  });
});
