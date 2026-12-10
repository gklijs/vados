// Tests the Cloudflare Worker that `vados init` writes for a contact form,
// with its bindings and Turnstile's Siteverify stubbed: no account or network
// needed. Run with `node --test tests/worker/contact.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import worker, { handleContact } from "../../assets/cloudflare/contact-worker.js";

const site = "https://example.com";

function env(overrides = {}) {
  const sent = [];
  return {
    sent,
    CONTACT_FROM: "contact@example.com",
    CONTACT_TO: "owner@example.org",
    EMAIL: {
      async send(message) {
        sent.push(message);
        return { messageId: "m1" };
      },
    },
    ...overrides,
  };
}

function post(fields, { path = "/api/contact", ip = "192.0.2.1" } = {}) {
  const body = new FormData();
  for (const [key, value] of Object.entries(fields)) {
    body.append(key, value);
  }
  return new Request(site + path, { method: "POST", body, headers: { "CF-Connecting-IP": ip } });
}

const valid = { firstName: "Ada", lastName: "Lovelace", email: "ada@example.net", phone: "0612345678", message: "Hallo!\nTweede regel." };

const landsOn = (response, path) => {
  assert.equal(response.status, 303);
  assert.equal(response.headers.get("Location"), site + path);
};

test("a valid submission is emailed with the sender as Reply-To", async () => {
  const e = env();
  landsOn(await handleContact(post({ ...valid, "bot-field": "" }), e), "/contact/thanks");
  assert.equal(e.sent.length, 1);
  const [mail] = e.sent;
  assert.equal(mail.from, "contact@example.com");
  assert.equal(mail.to, "owner@example.org");
  assert.deepEqual(mail.replyTo, { email: "ada@example.net", name: "Ada Lovelace" });
  assert.equal(mail.subject, "Contact form");
  assert.equal(
    mail.text,
    "First name: Ada\nLast name: Lovelace\nEmail: ada@example.net\nPhone: 0612345678\n\nHallo!\nTweede regel.\n",
  );
});

test("a subject joins the configured one, on one line", async () => {
  const e = env({ CONTACT_SUBJECT: "Website" });
  await handleContact(post({ email: "a@b.nl", subject: "Vraag\r\nBcc: x@y.z", message: "m" }), e);
  assert.equal(e.sent[0].subject, "Website: Vraag Bcc: x@y.z");
  assert.equal(e.sent[0].replyTo, "a@b.nl");
});

test("a filled-in honeypot pretends to succeed but sends nothing", async () => {
  const e = env();
  landsOn(await handleContact(post({ ...valid, "bot-field": "spam" }), e), "/contact/thanks");
  assert.equal(e.sent.length, 0);
});

test("refused submissions go to the error page and send nothing", async (t) => {
  const cases = {
    "missing email": { message: "m" },
    "missing message": { email: "a@b.nl" },
    "not an address": { email: "nope", message: "m" },
    "unknown field": { ...valid, website: "x" },
    "too long": { ...valid, message: "x".repeat(10001) },
    "field too long": { ...valid, firstName: "x".repeat(301) },
  };
  for (const [name, fields] of Object.entries(cases)) {
    await t.test(name, async () => {
      const e = env();
      landsOn(await handleContact(post(fields), e), "/contact/error");
      assert.equal(e.sent.length, 0);
    });
  }
});

test("the rate limit is keyed by IP address and stops sending", async () => {
  const keys = [];
  const e = env({
    CONTACT_RATE_LIMITER: {
      async limit({ key }) {
        keys.push(key);
        return { success: keys.length < 2 };
      },
    },
  });
  landsOn(await handleContact(post(valid), e), "/contact/thanks");
  landsOn(await handleContact(post(valid), e), "/contact/error");
  assert.deepEqual(keys, ["192.0.2.1", "192.0.2.1"]);
  assert.equal(e.sent.length, 1);
});

test("with a Turnstile secret, the token is verified with Siteverify", async () => {
  const calls = [];
  const siteverify = (success) => async (url, init) => {
    calls.push({ url, body: Object.fromEntries(init.body.entries()) });
    return Response.json({ success });
  };
  const e = env({ TURNSTILE_SECRET_KEY: "secret" });
  landsOn(await handleContact(post({ ...valid, "cf-turnstile-response": "tok" }), e, siteverify(true)), "/contact/thanks");
  assert.equal(calls[0].url, "https://challenges.cloudflare.com/turnstile/v0/siteverify");
  assert.deepEqual(calls[0].body, { secret: "secret", response: "tok", remoteip: "192.0.2.1" });
  landsOn(await handleContact(post({ ...valid, "cf-turnstile-response": "bad" }), e, siteverify(false)), "/contact/error");
  landsOn(await handleContact(post(valid), e, siteverify(true)), "/contact/error");
  assert.equal(calls.length, 2, "no token means no Siteverify call");
  const failing = async () => { throw new Error("offline"); };
  landsOn(await handleContact(post({ ...valid, "cf-turnstile-response": "tok" }), e, failing), "/contact/error");
  assert.equal(e.sent.length, 1);
});

test("an email that fails to send goes to the error page", async () => {
  const e = env({ EMAIL: { async send() { throw Object.assign(new Error("no"), { code: "E_RECIPIENT_NOT_ALLOWED" }); } } });
  landsOn(await handleContact(post(valid), e), "/contact/error");
});

test("pages and endpoint can be configured", async () => {
  const e = env({ CONTACT_SUCCESS: "/over/contact/thanks", CONTACT_ERROR: "/over/contact/error", CONTACT_ENDPOINT: "/api/vraag" });
  landsOn(await worker.fetch(post(valid, { path: "/api/vraag" }), e), "/over/contact/thanks");
  landsOn(await worker.fetch(post({}, { path: "/api/vraag" }), e), "/over/contact/error");
});

test("only POST is accepted, and other paths are the site's files", async () => {
  const response = await worker.fetch(new Request(site + "/api/contact"), env());
  assert.equal(response.status, 405);
  assert.equal(response.headers.get("Allow"), "POST");
  const served = [];
  const assets = { async fetch(request) { served.push(new URL(request.url).pathname); return new Response("page"); } };
  assert.equal(await (await worker.fetch(new Request(site + "/contact"), env({ ASSETS: assets }))).text(), "page");
  assert.deepEqual(served, ["/contact"]);
});

test("a body that isn't a form goes to the error page", async () => {
  const request = new Request(site + "/api/contact", { method: "POST", body: "{}", headers: { "Content-Type": "application/json" } });
  landsOn(await handleContact(request, env()), "/contact/error");
});
