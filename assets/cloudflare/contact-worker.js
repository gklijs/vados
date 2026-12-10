// The Cloudflare Worker behind a vados contact form, written by `vados init`
// or `vados contact enable`. vados never changes it afterwards, so it is
// yours to adapt. It runs only for the form's address (`run_worker_first` in
// wrangler.jsonc); every other request is served from the generated site.
//
// For each submission it checks the honeypot, applies the rate limit, checks
// the Turnstile token, accepts only the fields vados forms have, and emails
// the message to CONTACT_TO with the sender as Reply-To. Visitors then land
// on CONTACT_SUCCESS, or on CONTACT_ERROR when it could not be sent.
//
// Plain JavaScript with JSDoc types, so it needs no build step and Node can
// run it for tests.

/**
 * @typedef {object} Env
 * @property {{ fetch(request: Request): Promise<Response> }} [ASSETS]
 * @property {{ send(message: object): Promise<{ messageId: string }> }} EMAIL
 *   The `send_email` binding.
 * @property {{ limit(options: { key: string }): Promise<{ success: boolean }> }} [CONTACT_RATE_LIMITER]
 *   Optional: a `ratelimits` binding, keyed by the visitor's IP address.
 * @property {string} [TURNSTILE_SECRET_KEY]
 *   Optional: set with `wrangler secret put TURNSTILE_SECRET_KEY`.
 * @property {string} CONTACT_FROM An address on your own domain, to send from.
 * @property {string} CONTACT_TO Where messages go: a verified destination
 *   address in Email Routing.
 * @property {string} [CONTACT_SUBJECT]
 * @property {string} [CONTACT_ENDPOINT]
 * @property {string} [CONTACT_SUCCESS]
 * @property {string} [CONTACT_ERROR]
 */

/** @typedef {(input: string, init?: RequestInit) => Promise<Response>} Fetcher */

/** The fields a vados contact form can have, with how the email names them. */
/** @type {Record<string, string>} */
const FIELDS = {
  name: "Name",
  firstName: "First name",
  lastName: "Last name",
  email: "Email",
  phone: "Phone",
  subject: "Subject",
  message: "Message",
};
const REQUIRED = ["email", "message"];
const MAX_MESSAGE_LENGTH = 10000;
const MAX_FIELD_LENGTH = 300;
/** The honeypot field vados puts in the form, hidden from people. */
const HONEYPOT = "bot-field";
const TURNSTILE_FIELD = "cf-turnstile-response";
const SITEVERIFY_URL = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

const DEFAULT_ENDPOINT = "/api/contact";
const DEFAULT_SUCCESS = "/contact/thanks";
const DEFAULT_ERROR = "/contact/error";

/** @param {Request} request @param {string} path */
function redirect(request, path) {
  return Response.redirect(new URL(path, request.url).toString(), 303);
}

/** Text that goes into a header: one line, without control characters. */
/** @param {string} text */
function oneLine(text) {
  return text.replace(/[\u0000-\u001f\u007f]+/g, " ").trim();
}

/**
 * @param {string} secret @param {string} token @param {string | null} ip
 * @param {Fetcher} fetcher
 */
async function turnstilePassed(secret, token, ip, fetcher) {
  if (!token) {
    return false;
  }
  const body = new FormData();
  body.append("secret", secret);
  body.append("response", token);
  if (ip) {
    body.append("remoteip", ip);
  }
  try {
    const response = await fetcher(SITEVERIFY_URL, { method: "POST", body });
    const outcome = await response.json();
    return outcome.success === true;
  } catch (error) {
    console.error("Turnstile verification failed", error);
    return false;
  }
}

/**
 * The submitted fields, or the reason the submission is refused.
 * @param {FormData} form
 * @returns {Map<string, string> | string}
 */
function readFields(form) {
  const fields = new Map();
  for (const [key, value] of form.entries()) {
    if (key === HONEYPOT || key === TURNSTILE_FIELD) {
      continue;
    }
    if (!(key in FIELDS)) {
      return `unknown field ${key}`;
    }
    if (typeof value !== "string" || fields.has(key)) {
      return `unexpected value for ${key}`;
    }
    // Browsers send line breaks as CRLF; mail them as plain line breaks.
    const text = value.replace(/\r\n?/g, "\n").trim();
    const max = key === "message" ? MAX_MESSAGE_LENGTH : MAX_FIELD_LENGTH;
    if (text.length > max) {
      return `${key} is too long`;
    }
    if (text) {
      fields.set(key, text);
    }
  }
  for (const key of REQUIRED) {
    if (!fields.has(key)) {
      return `${key} is missing`;
    }
  }
  if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(fields.get("email") ?? "")) {
    return "email is not an address";
  }
  return fields;
}

/** @param {Map<string, string>} fields */
function senderName(fields) {
  const name =
    fields.get("name") ??
    [fields.get("firstName"), fields.get("lastName")].filter(Boolean).join(" ");
  return oneLine(name);
}

/** @param {Map<string, string>} fields */
function emailText(fields) {
  const lines = Object.entries(FIELDS)
    .filter(([key]) => key !== "message" && fields.has(key))
    .map(([key, label]) => `${label}: ${fields.get(key)}`);
  return `${lines.join("\n")}\n\n${fields.get("message")}\n`;
}

/**
 * Handles one submission of the form.
 * @param {Request} request @param {Env} env @param {Fetcher} [fetcher]
 * @returns {Promise<Response>}
 */
export async function handleContact(request, env, fetcher = fetch) {
  if (request.method !== "POST") {
    return new Response("Method Not Allowed", { status: 405, headers: { Allow: "POST" } });
  }
  const success = env.CONTACT_SUCCESS ?? DEFAULT_SUCCESS;
  const failure = env.CONTACT_ERROR ?? DEFAULT_ERROR;
  let form;
  try {
    form = await request.formData();
  } catch {
    return redirect(request, failure);
  }
  // A bot filled in what people can't see: pretend it worked.
  const trap = form.get(HONEYPOT);
  if (typeof trap === "string" && trap !== "") {
    return redirect(request, success);
  }
  const ip = request.headers.get("CF-Connecting-IP");
  if (env.CONTACT_RATE_LIMITER) {
    const { success: allowed } = await env.CONTACT_RATE_LIMITER.limit({ key: ip ?? "unknown" });
    if (!allowed) {
      return redirect(request, failure);
    }
  }
  if (env.TURNSTILE_SECRET_KEY) {
    const token = form.get(TURNSTILE_FIELD);
    const passed = await turnstilePassed(
      env.TURNSTILE_SECRET_KEY,
      typeof token === "string" ? token : "",
      ip,
      fetcher,
    );
    if (!passed) {
      return redirect(request, failure);
    }
  }
  const fields = readFields(form);
  if (typeof fields === "string") {
    console.warn("Contact form submission refused:", fields);
    return redirect(request, failure);
  }
  const email = oneLine(fields.get("email") ?? "");
  const name = senderName(fields);
  const subject = [env.CONTACT_SUBJECT ?? "Contact form", fields.get("subject")]
    .filter(Boolean)
    .map((part) => oneLine(part))
    .join(": ");
  try {
    await env.EMAIL.send({
      from: env.CONTACT_FROM,
      to: env.CONTACT_TO,
      subject,
      text: emailText(fields),
      replyTo: name ? { email, name } : email,
    });
  } catch (error) {
    console.error("Contact form email could not be sent", error);
    return redirect(request, failure);
  }
  return redirect(request, success);
}

export default {
  /** @param {Request} request @param {Env} env */
  async fetch(request, env) {
    const { pathname } = new URL(request.url);
    if (pathname === (env.CONTACT_ENDPOINT ?? DEFAULT_ENDPOINT)) {
      return handleContact(request, env);
    }
    if (env.ASSETS) {
      return env.ASSETS.fetch(request);
    }
    return new Response("Not Found", { status: 404 });
  },
};
