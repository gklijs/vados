Canonical: https://vados.gklijs.tech/guides/search-and-contact

# Site search and contact form

## Site search

`"search": true` in `main.json` publishes a working search at `/search`, in the site's language, with an entry in the
main menu. It makes no outside requests, and needs only `connect-src 'self'` under a strict Content-Security-Policy.

```json
"search": { "from": ["/blog", "/agenda"], "depth": 2, "includeUnlisted": true, "menu": false }
```

- `from` limits it to pages below these, `depth` to so many levels down, and `includeUnlisted` also takes pages with
  `"listed": false`. Without them it covers every listed page. Pages with `"noindex": true` are always left out.
- `menu: false` leaves it out of the main menu. A menu entry of your own for `/search` keeps its place.
- A `root/search/page.json` of your own gives the page its title and text; the search goes below them. The page vados
  makes when you have none has `noindex`.
- The index, `/search-index.json`, holds each page's title, address, date, section and `summary`, or else the start of
  its text. It's only downloaded once someone searches. A failed download can be tried again.
- Every word must match, ignoring accents and case, so "cafe" finds "Café". Title matches come first, then the newest.
- The page says so when there's no JavaScript, and results are announced to screen readers.

## Contact form

`contact` in `main.json` publishes a contact form at `/contact`: a real HTML form that posts its fields, with no script
of vados's own.

```json
"contact": { "backend": "netlify", "fields": ["firstName", "lastName", "email", "phone", "message"] }
```

`vados contact enable --source root --backend netlify --field firstName --field lastName --field email --field phone
--field message` writes the same. Run it again to change a setting; the ones you don't give stay as they are.
`vados contact disable --source root` removes the form.

- `fields` come from a fixed list, `name`, `firstName`, `lastName`, `email`, `phone`, `subject` and `message`, shown in
  the order given, with labels and a send button in the site's language. `email` and `message` are required; the others
  are marked optional. Each field has the `autocomplete` value browsers fill it in with.
- A `root/contact/page.json` of your own gives the page its title and text, with the form below them. Without one vados
  makes the page, unlisted but not hidden from search engines. The main menu gets an entry for it, unless `menu` is
  `false` or `menu.json` already names the page. `page` puts the form somewhere else.
- After sending, visitors land on `successPage`, `/contact/thanks` by default. vados makes it, unlisted and with
  `noindex`, unless the site has its own page there.
- A hidden field that people leave empty and spam bots fill in, a honeypot, catches the simplest spam.
- The Markdown version of the page says the form is on the HTML page.
- `check` reports a `custom` form without a usable `endpoint` as an error (`generate` leaves the form off the page), and
  warns about settings for another backend, a field listed twice, `name` together with `firstName` or `lastName`, a
  noindexed form page, and a Cloudflare form without Turnstile or without its Worker set up. `--check-links` doesn't
  follow a form's `action`, since a form that posts sends data rather than linking.

**Netlify** (`"backend": "netlify"`) needs nothing else from vados: Netlify finds the form in the generated HTML by its
`data-netlify` attribute and collects what visitors send. Turn on form detection in Netlify's dashboard, under the
project's Forms settings, and deploy again; Netlify only looks for forms once it's on. Email notifications are set up
there too. `name` is the form's name in that dashboard, `contact` by default.

**Cloudflare** (`"backend": "cloudflare"`) sends each message by email from a small Worker, `worker/contact.js`, next to
the site's static files. The site must be served by a [Worker with static assets](https://developers.cloudflare.com/workers/static-assets/),
the way `vados init` sets it up for Cloudflare: Pages Functions can't use the email and rate-limiting bindings the
Worker needs, so move a Pages project over with Cloudflare's [migration guide](https://developers.cloudflare.com/workers/static-assets/migration-guides/migrate-from-pages/).
`vados init` writes the Worker and its `wrangler.jsonc`. `vados contact enable --backend cloudflare` writes the Worker
when it's missing, and prints the `wrangler.jsonc` settings to add when they aren't there yet. vados never changes the
Worker after writing it, so it's yours to adapt.

- The Worker runs only for the form's address, `/api/contact` (`endpoint` changes it), through `run_worker_first`.
  Every other request is served from the generated site as before.
- For each message it checks the honeypot, applies the rate limit (by default 5 messages a minute from one IP address,
  per Cloudflare location, so a brake rather than a guarantee), checks the Turnstile token, accepts only the form's
  fields, and emails the message to `CONTACT_TO` from `CONTACT_FROM`, with the sender as Reply-To. Visitors then land
  on the thank-you page, or on `/contact/error` when it couldn't be sent; vados makes that page too.
- Turn on [Email Routing](https://developers.cloudflare.com/email-service/) for your domain and verify the address
  messages go to. `CONTACT_FROM` must be an address on that domain.
- Make a [Turnstile](https://developers.cloudflare.com/turnstile/) widget for your domain. Its site key goes in
  `main.json` as `turnstileSiteKey`; its secret key goes in the Worker with
  `npx wrangler secret put TURNSTILE_SECRET_KEY`. Turnstile's script then loads on the form's page only, and the page
  says when JavaScript is needed. Without a key the form relies on the honeypot and rate limit.
- The rate limit's `namespace_id` in `wrangler.jsonc` must be unique within your Cloudflare account. Without the
  `ratelimits` binding the Worker skips rate limiting.
- **Costs:** the Workers free plan is enough. Sending to a verified destination address in your own account is free on
  every plan and doesn't count toward any quota. The Workers Paid plan, from $5 a month, is only needed to send to other
  addresses, with 3,000 emails a month included. Checked in Cloudflare's documentation on 2026-12-10; prices change.

**Custom** (`"backend": "custom"`) posts to a form service or an endpoint of your own, with `endpoint` as the form's
`action`. The service decides where visitors land after sending, so vados doesn't make a thank-you page unless you set
`successPage`, for a redirect to point at. Redirects take a full address, which also works for a site under a subpath,
such as a GitHub Pages project site. Some services only allow redirects on paid plans and show their own confirmation
page otherwise.

```jsonc
// Formspree, in main.json
"contact": { "backend": "custom", "endpoint": "https://formspree.io/f/abcdwxyz", "honeypotField": "_gotcha" }
// FormSubmit, with a redirect to a thank-you page vados makes, in main.json
"contact": { "backend": "custom", "endpoint": "https://formsubmit.co/your-form-id", "honeypotField": "_honey",
             "successPage": "/contact/thanks", "hiddenFields": { "_next": "https://example.com/contact/thanks" } }
// Web3Forms, in main.json
"contact": { "backend": "custom", "endpoint": "https://api.web3forms.com/submit", "honeypotField": "botcheck",
             "hiddenFields": { "access_key": "your-public-access-key" } }
```

`hiddenFields` end up in the page's HTML, so they can hold a public access key but nothing secret. Send one test
message through the service after deploying, and check both where you land and that it arrived.

Under a strict Content-Security-Policy, the form needs `form-action 'self'`, or the service's origin for `custom`. A
Cloudflare form with Turnstile also needs `https://challenges.cloudflare.com` in `script-src` and `frame-src`.


## [Look and feel](</guides/look-and-feel>)

## [Publishing](</guides/publishing>)

## [Accessibility](</guides/accessibility>)
