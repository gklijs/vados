Canonical: https://vados.gklijs.tech/guides/publishing

# Publishing

## Search engines and browser tabs

Two optional `main.json` settings describe the site to search engines and browsers:

```json
"description": "A short description of the site, shown by search engines.",
"favicon": "favicon.svg"
```

- `description` becomes every page's `<meta name="description">` (and link-preview description), except on a page
  with a `summary` of its own in its `page.json`, which describes that page instead.
- Every page's `<title>` is its own title followed by the site title (`My post · My site`), so browser tabs and
  search results say whose site it is; the home page's is just the site title. `titleSeparator` changes the ` · `
  in between. Link previews get the bare page title, plus the site title as `og:site_name`.
- Link previews (LinkedIn, Mastodon, Slack, X, ...) get the page's type (`article` for a dated page), locale and,
  with a `siteUrl`, its canonical URL and an image: the page's hero `image`, or else `main.json`'s `defaultImage`
  (an image reference, like a page's). vados publishes a 1200×630 JPEG crop of every image used this way next to its
  AVIF and WebP variants (e.g. `/img/photos/batman-og.jpg`), since LinkedIn doesn't reliably show WebP or AVIF. `check` warns when
  pages have images but there's no `siteUrl` to point previews at them.
- The locale (`og:locale`) is the site `language` as `language_TERRITORY`: its region when it has one (`nl-BE` gives
  `nl_BE`), or else where the language is usually published from (`nl` gives `nl_NL`, `en` gives `en_US`, `pt` gives
  `pt_BR`). Give a region for another (`pt-PT`, `en-GB`). For a language vados knows no territory for, pages leave
  `og:locale` out and `check` warns.
- Every dated page carries [schema.org](https://schema.org/BlogPosting) structured data for search engines: a
  `BlogPosting` with its title, `summary`, date, preview image and author; the home page describes the site and its
  author. The author is `main.json`'s `"author": { "name": "...", "url": "..." }` (both optional, defaulting to the
  site title and home page), with the social links as their other profiles. A page's optional `updated` date (same
  form as `date`) becomes its modified date there and in feeds. `check` warns about a dated page without a `summary`.
- A site run by a club, network, association or company describes its author as an organization instead of a person:

  ```json
  "author": {
    "name": "Example Network",
    "type": "organization",
    "logo": "/logo",
    "parentOrganization": { "name": "Example Party", "url": "https://party.example" }
  }
  ```

  `logo` is an image reference, at least 112×112 pixels, which search engines may show with the site; with a
  `siteUrl` its `src` variant is named in full. `parentOrganization` names the larger organization it belongs to.
  `check` warns about a logo that matches no image, and about a `logo` or `parentOrganization` on a person.
- Social links carry `rel="me"`, so Mastodon can verify the site as yours (the green checkmark on your profile).
  A social link to a page of the site itself, such as `"url": "/contact"` for an envelope that opens the
  [contact form](/guides/search-and-contact#contact-form), opens in the same tab without `rel="me"`, isn't named as one of your profiles, and
  needs its own `icon`, `color` and `label`; `check` warns when it matches no page.
  Every page also names your fediverse handle as `fediverse:creator`, which Mastodon shows as the author under link
  previews: `main.json`'s `"fediverseCreator": "@you@instance"`, or else taken from a social link with the
  `mastodon` icon. `vados social add --source root --provider mastodon --handle you@hachyderm.io` adds such a link.
- `favicon` is a file in the source root -- SVG, PNG or ICO -- published at the site root and linked as every
  page's icon. `vados init` asks for one (leave it blank to skip). `check` warns when the file is missing; `generate` then publishes the site without an icon.

## Sitemap

With a `siteUrl`, vados publishes `/sitemap.xml`, listing every page (except unlisted ones) by its full address, to
submit in Google Search Console or Bing Webmaster Tools. A page's `<lastmod>` is its `updated` date, or else its
`date`; pages with neither get none, since search engines distrust a date that just records the build.

A `/robots.txt` allowing all crawlers is always published, so crawlers never get a 404 for it. With a `siteUrl` it
also names the sitemap. A `robots.txt` in the static directory replaces it.

## Hosting

`generate` writes plain files, so any static host can serve them. These are the two vados sites run on.

**Cloudflare Workers:** `vados init`, told the site goes on Cloudflare, writes a `wrangler.jsonc` that serves
`public/` as a [Worker with static assets](https://developers.cloudflare.com/workers/static-assets/). Build, then run
`npx wrangler deploy`; the first deploy creates the Worker, and the domain goes under its Settings, Domains & Routes.
A [contact form](/guides/search-and-contact#contact-form) on Cloudflare needs this rather than Pages. Workers custom domains need the domain's
DNS on Cloudflare.

**Cloudflare Pages:** build wherever you like and upload the result:

```
npx wrangler login
npx wrangler pages project create my-site --production-branch main
vados generate --source root --img-source imgroot --destination public --check-links
npx wrangler pages deploy public --project-name my-site
```

Pages rather than Workers static assets suits a domain whose DNS isn't on Cloudflare, since Workers custom domains need
Cloudflare-managed nameservers. Point a CNAME at the project's `pages.dev` address and add the domain under the project's
custom domains. If `pages project create` hands you over to Workers and fails, add `--force`.

**Netlify:** connect the repository. The `netlify.toml` from `vados init` downloads the vados release binary, checks it
against the release's checksum and builds the site. No Rust toolchain is installed. It uses the version set as
`VADOS_VERSION` in its `[build.environment]`, which is the version that scaffolded the site, so a new vados release
can't break a deploy. To upgrade, change that line. A site that installs vados with `cargo install` can switch to the
same download: copy the `command` and `VADOS_VERSION` from a freshly scaffolded `netlify.toml`.

Both serve `/agenda` from `agenda.html` and `/404.html` for a missing path, including nested ones, and read a `_headers`
and `_redirects` file from the site root. Put those in your static directory:

```
/*
  X-Content-Type-Options: nosniff

/agenda/*.ics
  Content-Type: text/calendar; charset=utf-8
  Cache-Control: no-cache
```

Some things to know, the first two of which `check` warns about, in the static directory and in `--output`:

- **No comment lines in `_headers`.** A `#` line made every request on Cloudflare Pages answer an empty 404 when we
  tested it on 2026-10-30.
- **A header value is limited to about 2,000 bytes** on Cloudflare, which a Content-Security-Policy listing many hashes
  can reach.
- **Rules combine rather than override** on Cloudflare Pages, so a general `Cache-Control` plus a specific one sends both.
- **A strict Content-Security-Policy needs hashes** of the inline `<style>` and any JSON-LD on each page. vados doesn't
  generate these: compute them from the built pages, in a step after `generate`, and rerun it whenever vados changes.
  The speculation rules need `'inline-speculation-rules'` in `script-src` instead; see [Faster navigation](/guides/look-and-feel#faster-navigation).
  Once `script-src` has any hash, such as the one for the [Mermaid import map](/guides/writing#diagrams), Chromium no longer
  accepts `'inline-speculation-rules'` on its own, so add the speculation rules' hash too.
- **Calendar files need that `Content-Type`** for calendar apps to subscribe, which is what the example above is for.

## Checking links

`vados check --output public` or `vados generate --check-links` check the generated site itself, which catches what
source checks can't, such as mistakes in hand-written HTML:

- links to pages on the site, including absolute ones using `siteUrl`, resolved the way hosts do (`/agenda` is
  `agenda.html`, even with an `agenda/` directory next to it)
- `#fragments`, which must exist as an `id` on the target page
- images and `srcset` entries, stylesheets and scripts, and files named by `url()` in CSS
- every address in `sitemap.xml`

Problems are errors, naming the page and the target. Other sites aren't contacted unless you ask, because their
availability shouldn't block a build. A directory that can't be read is an error, so a mistyped path doesn't pass.

`--external` asks them too, each site one request at a time. Problems are only ever warnings, and only a clear "not
there" (404, 410) or no answer at all counts, since many sites refuse anything that isn't a browser. Addresses on private
networks are skipped, also through a redirect, so that content can't make your machine call its own network. Building vados
with `--no-default-features --features highlight` leaves this out, along with its HTTP client.

Plain `vados check` needs no build, and warns about links in your content to pages that don't exist. It only looks at
addresses starting with `/` without a file extension, since a file could be something `generate` writes, and it knows
your static files.

## Page weight

Static pages with hardly any script are light, but images add up quickly. `vados check --output public --weight`
shows what a first visit to each page of a site already generated there downloads, heaviest first:

```
     total       html        css         js     images      fonts      other third-party  page
  648.4 kB    10.1 kB          -     1.6 kB   636.7 kB          -          -           0  /photos/2026
  248.3 kB     9.6 kB     4.0 kB     1.6 kB   233.2 kB          -          -           1  /tech/2026/replace-the-newsroom
  ...

41 page(s): median 153.8 kB, heaviest 648.4 kB (/photos/2026)
estimated CO2e per visit: median 0.02 g, heaviest 0.10 g (Sustainable Web Design model v4, ...)
not weighed, from another site: https://www.youtube-nocookie.com/embed/s8nC8lIAcB8 (1 page(s))
```

How to read it:

- **A first visit, with an empty cache.** The HTML, its stylesheets and what they point at (fonts, background
  images), its scripts, its favicon and every image on the page, the lazy ones too, since a reader scrolling through
  the page fetches them. Shared files such as the stylesheet count on every page, so a page's number is what a visitor
  arriving there downloads. Later pages of the same visit cost less, because the browser keeps what it already has.
  Links, feeds, the search index and anything a script fetches later don't count.
- **Text counts compressed.** HTML, CSS, JavaScript and SVG count at the size gzip compresses them to, as Netlify,
  Cloudflare and most hosts send them (Brotli does a little better). Images and fonts are compressed already and count
  as they are.
- **Images as a phone picks them.** Of an image with several sizes, the one a browser picks on a phone 412 CSS pixels
  wide at 1.75 device pixels per CSS pixel (Lighthouse's mobile setting) counts, and AVIF where vados offers it, as
  current browsers support it. A wide screen at the same density fetches larger variants of a page's main image, a
  phone at 3x larger ones still.
- **Other sites are counted, not weighed.** vados never contacts them, so a YouTube video, a Luma embed or Mermaid
  from jsDelivr shows up as a third-party request, and its address is listed below the table. These are often the
  heaviest part of a page: an embedded video player alone is several hundred kB.
- **Files that aren't there** aren't weighed either, and are listed, such as a stylesheet your host compiles after
  `generate`. The link check reports them too.
- **The CO2e estimate** uses the [Sustainable Web Design model](https://sustainablewebdesign.org/estimating-digital-emissions/),
  version 4: 0.3 kWh per GB transferred across data centres, networks and devices, at the global average of 494 g
  CO2e per kWh, so about 0.15 g per MB, every visitor counted as new. It is an estimate from the bytes alone, not a
  measurement of your site: a green host or a reader on a laptop on solar power changes the real number, while the
  model gives a fair way to compare pages and to see a change.

With `"pageWeightBudget": 500000` in `main.json`, `check --output` and `generate --check-links` warn about every page
that weighs more than 500 kB, without `--weight` too. It is a warning, never an error, so a heavy page doesn't stop a
build. For scale: the HTTP Archive's median page on a phone weighed over 2 MB in 2024, while the median page of the
vados blog, photo pages included, weighs about 150 kB.

To make a page lighter: fewer or smaller images on it (each image in `images.json` is published in several sizes, so
the source size matters less than how many images a page shows), a picture or link in place of an embedded video, and
no extra `jsFiles` or `cssFiles` a page doesn't need.


## [Site search and contact form](</guides/search-and-contact>)

## [Look and feel](</guides/look-and-feel>)

## [Accessibility](</guides/accessibility>)
