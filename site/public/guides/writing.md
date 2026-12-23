Canonical: https://vados.gklijs.tech/guides/writing

# Writing content

## Blogs and dated pages

A page can carry a publication date in its `page.json`, and a section can list its pages by that date instead of by
`order`, so a new post appears first without renumbering anything:

```jsonc
// blog/page.json
{ "title": "Blog", "content": "posts.md", "childOrder": "dateDesc" }

// blog/my-post/page.json
{ "title": "My post", "content": "post.md", "date": "2026-10-22" }
```

- `date` is `YYYY-MM-DD`, optionally with a time (`2026-10-22T09:30`) to order posts published the same day. It's
  shown under the page's title and on the tiles advertising it, written the way the site's language writes dates
  (`22 October 2026`, `22 oktober 2026`, ...).
- `childOrder` is `order` (the default: by `order`, then title), `dateDesc` (newest first) or `dateAsc` (oldest
  first). It applies wherever the section's pages are listed: the main menu dropdown, the side menu and the side
  tiles. Undated pages come after the dated ones; pages with the same date fall back to `order`, then title.
- In a `dateDesc` section, the side tiles show the newest pages.

A page can also show the newest dated pages from elsewhere -- a home page showing the blog's latest posts, at any
depth below it (`/blog/2026/my-post`):

```json
"latest": { "from": "/blog", "limit": 4, "depth": 2 }
```

`from` is a path or a list of them; `limit` defaults to 4, and `depth` (how many levels below `from` to look) to any.
They're shown as tiles with their date, summary and image, newest first, before the page's own notifications. `check`
warns about a `from` that matches no page.

`vados page new --path /blog --title Blog --child-order date-desc` creates such a section; every `page new` beneath it
then gets today's date unless `--date` says otherwise.

`check` reports a `date` it can't read as an error (`generate` treats that page as undated), and an undated page
under a parent ordered by date as a warning.

## Feeds

A page can publish an [Atom](https://en.wikipedia.org/wiki/Atom_%28web_standard%29) feed of its dated children, so
readers can subscribe to a blog or news section:

```jsonc
// main.json
"siteUrl": "https://example.com"

// blog/page.json
{ "title": "Blog", "content": "posts.md", "childOrder": "dateDesc", "feed": true }
```

- `feed` is `true`, or `{ "title": "My blog", "limit": 10 }` to name the feed (default: the site title plus the
  page's) and cap its size (default 20). It's published at the page's path plus `/feed.xml`, e.g. `/blog/feed.xml`,
  or `/feed.xml` for the home page.
- It lists the page's children that have a `date`, newest first whatever their `childOrder`, each with its title,
  `summary` and full content. A feed has no time zone to go by, so dates are given as UTC.
- `siteUrl` is required: a feed is read away from the site, so every link in it is given in full. Without a usable
  one, `generate` publishes the site without feeds.
- Every page of the section links the feed in its `<head>`, where feed readers look for it, and the section's own
  page shows a "Subscribe" link in the site's language.

A feed can also draw from elsewhere, the way [`latest`](/guides/writing#blogs-and-dated-pages) does, for content that is nested or
unlisted:

```json
"feed": { "from": "/i", "depth": 1, "limit": 50, "includeUnlisted": true, "content": "summary" }
```

- `from` is a path or a list of them, and `depth` how many levels below it to look: any depth when `from` is given,
  and only direct children when it isn't.
- `includeUnlisted` takes pages with `"listed": false` too, which are otherwise left out of feeds.
- `content` is `full` (the default) or `summary`, for entries that carry only their `summary`. A page without one keeps
  its full content, since an entry needs one or the other.

`check` reports a feed without a usable `siteUrl`, and a `siteUrl` that isn't an absolute http(s) URL, as errors. It
warns about a feed with no entries, a `from` that matches no page and, for a feed of its own children, an undated page
it leaves out.

## Tags and topics

A page can say which topics it's about, so a post about two subjects can be found under both:

```json
"tags": ["Accessibility", "Events"]
```

- **Topic pages.** vados publishes a page per tag at `/topics/<tag>`, such as `/topics/accessibility`, listing every
  listed page with that tag as tiles: dated pages newest first, then the rest. `/topics` lists every tag with how
  many pages it has. Link to it from the menu or a [spare tile](/guides/look-and-feel#bulma-and-dark-mode); vados doesn't add a menu entry.
- **On the page** its tags are shown under the content, linking to their pages, in the site's language ("Topics" in
  English, "Onderwerpen" in Dutch).
- **Elsewhere** tags go into the site search, the structured data's `keywords` and feeds as Atom categories.
- **Same tag, same page.** A tag's address is lowercase, without accents and with hyphens for spaces and punctuation,
  so `Café culture` and `café-culture` are one tag, named as the first page (by path) writes it. `check` warns about
  tags written differently and about pairs like `event` and `events`, which are probably meant to be one, and about a
  tag with no letters or digits, which is left out.
- **Your own words.** `"tags": { "path": "/onderwerpen" }` in `main.json` moves the pages. A `page.json` of your own at
  the overview or a tag's path gives it a title and text; the list goes below them. The pages vados makes are
  [unlisted](/guides/writing#static-files-and-unlisted-pages): they stay out of menus, tiles and the sitemap, but search engines
  may index them. Unlisted pages' tags are shown on those pages, but don't make a topic page by themselves.

To tag existing pages, `vados page add-tag --source root --path /blog/my-post --tag Accessibility` adds tags without
touching the rest of the page.

## Static files and unlisted pages

Files a site needs at a fixed address -- `robots.txt`, search engine verification files, `.well-known/...`,
[`_headers`/`_redirects`](/guides/publishing#hosting), downloads -- go in a static directory, named in `main.json`:

```json
"staticDir": "static"
```

Everything in it is published as it is, at the same path under the site root (`static/.well-known/security.txt`
becomes `/.well-known/security.txt`). The path is relative to the source root; a directory inside it isn't a page.
Pages are written after static files, so a page at the same path replaces one; `check` warns about that, and about a
`staticDir` that doesn't exist. A `.gitkeep` is never published, so it can keep an empty static directory in git;
`vados init` scaffolds `root/static/` with one and sets `staticDir` for you.

A page with `"listed": false` in its `page.json` is published in the site's layout but listed nowhere: not in menus,
side tiles, feeds or the sitemap. Search engines can still find it if something links to it.

`"noindex": true` is the opposite question: it writes `<meta name="robots" content="noindex, follow">` and leaves the
page out of the sitemap and the [site search](/guides/search-and-contact#site-search). That suits confirmation pages and lists not worth showing
in search results. `check` warns about a noindexed page that is still listed, which is sometimes what you want and
sometimes a mistake. The two combine for a 404 page: `root/404/page.json` with `"listed": false, "noindex": true`
publishes `404.html`, which Netlify, GitHub Pages and Cloudflare Pages serve for unknown paths. Links in it must start
with `/`, since it's served at any depth.

## Markdown versions

Set `"markdown": true` in `main.json` to publish a Markdown alternate alongside
every HTML page. The homepage gets `/index.md`; `/blog/post` gets `/blog/post.md`.
Each HTML page links its alternate with `rel="alternate"` and `type="text/markdown"`.
This is off by default and needs no `siteUrl`; with one, the Markdown includes
the full canonical HTML URL, otherwise the site-root path.

Markdown versions contain the title, subtitle, dates, hero image, page content,
child listings, notifications, latest posts, event details, agendas and Luma links.
Navigation, footer, forms, scripts and embedded frames are omitted. Authored
Markdown keeps its formatting; HTML content becomes readable Markdown. Relative
links and image URLs resolve against the original HTML page URL, including
fragment links, so their targets remain the same. Page links continue to use HTML.

Unlisted and `noindex` pages also get alternates: these settings control discovery,
not access. A Markdown alternate does not carry HTML's robots meta tag; apply an
`X-Robots-Tag: noindex` hosting header to its `.md` URL if it must stay out of
search results. Markdown alternates are not added to the XML sitemap.

Generated Markdown replaces static files at the same path, which `vados check`
reports. Configure your host to serve `.md` as `text/markdown; charset=utf-8`.
For example, in a Netlify or Cloudflare Pages `_headers` file:

```
/*.md
  Content-Type: text/markdown; charset=utf-8
```

`/llms.txt` is not generated.

## Code blocks

Fenced Markdown code blocks that name a language (```` ```rust ````, ```` ```python ````, ...) are highlighted when the
site is generated: no script, and they read the same without one. Blocks without a language, in one vados doesn't
know, or indented stay plain, as does inline code. The colours (GitHub's light theme, and base16 Ocean in Bulma's dark
theme, each adjusted where needed to stay readable on Bulma's code background in that theme) come from `/css/vados-highlight.css`, which only pages with highlighted code
load. `"codeHighlight": false` in `main.json` turns it off. Building vados with `--no-default-features` leaves the
highlighter out, about 1 MB of the binary.

## Diagrams

A fenced `mermaid` block in Markdown becomes a diagram in the reader's browser:

````markdown
```mermaid
flowchart LR
    accTitle: Publishing a site
    accDescr: Markdown passes through vados to become a website.
    Markdown --> vados --> Site
```
````

On this page, that block becomes:

```mermaid
flowchart LR
    accTitle: Publishing a site
    accDescr: Markdown passes through vados to become a website.
    Markdown --> vados --> Site
```

Give each diagram an `accTitle` or `accDescr` (preferably both) so Mermaid can
label its SVG for assistive technology. See [Mermaid's accessibility syntax](https://mermaid.js.org/config/accessibility.html).
`vados check` warns about missing alternatives and empty diagrams. It doesn't
validate diagram syntax; an invalid diagram stays visible as source code.

Diagrams work in page content, Markdown notifications and the footer. Only pages
showing one load the loader and Mermaid. Without JavaScript, or if loading or
rendering fails, the source remains readable. Wide diagrams scroll within their
column. Mermaid follows the reader's light/dark preference, `colorScheme`, and a
notification's `.theme-light` or `.theme-dark`, and updates on preference changes.
Diagram colours use Mermaid's default and dark themes; authored colours and all
Mermaid diagram types are not covered by the code highlighter's 4.5:1 contrast
guarantee. Check the colours of your diagrams before publishing.

`"mermaid": false` in `main.json` leaves the blocks as ordinary code and makes
`check` warn that diagram rendering is disabled. This is independent of
`codeHighlight`. HTML content is left alone. Atom feeds keep ordinary Mermaid
code blocks, and Markdown alternates keep the diagram source.

By default, diagram pages import Mermaid **13.0.0** from jsDelivr. Visitors to those
pages make requests to that CDN, which receives their IP address. Those pages also
carry an import map with the [Subresource Integrity](https://developer.mozilla.org/docs/Web/Security/Subresource_Integrity)
hash of the module and each of its chunks, taken from the npm release. A browser
then refuses any file the CDN serves differently, and the diagram stays as source. Browsers
without import map integrity (before Chrome 127, Safari 18 and Firefox 138) load it
unchecked. A `mermaidScript` of your own gets no hashes. To self-host,
copy the Mermaid npm package's complete `dist` directory (including its chunks)
into `staticDir`, for example `root/static/vendor/mermaid`, then set:

```json
"mermaidScript": "/vendor/mermaid/mermaid.esm.min.mjs"
```

The override must be an absolute HTTP(S) module URL or a root-relative file path
that exists in `staticDir`; `check` reports invalid or missing paths as errors.
The module must export the Mermaid API as its default export. A strict
Content-Security-Policy needs `script-src` to allow the module and its chunks
(`'self'` when self-hosted, `https://cdn.jsdelivr.net` for the default), plus the
styles used by Mermaid's SVGs. With the default it also needs the hash of the inline
`<script type="importmap">`, which is the same on every diagram page; a browser that
blocks the import map loads Mermaid without the integrity check. The local loader is `/js/vados-mermaid.js`.
No Node.js or browser is needed to generate a site.

## Icons

Icons -- on menu entries (`icon` in `menu.json` and `page.json`), social links, breadcrumbs and the side menu -- are
[Material Design Icons](https://pictogrammers.com/library/mdi/) names (`home`, `github`, `rss`, ...), drawn inline as
SVG in the colour of the surrounding text, and `list` is short for `format-list-bulleted`. Pages load no icon font.
The bundled set also includes `bluesky`, `threads`, `tiktok`, `discord`, `codeberg`, `medium`, `telegram` and
`signal-messenger` from [Simple Icons](https://github.com/simple-icons/simple-icons) (CC0; see
[icon sources](https://github.com/gklijs/vados/blob/main/assets/mdi/README.md)). `signal` itself remains MDI's signal-strength icon.
`check` warns about a name that isn't in the set,
suggesting close ones when there are any; that icon is then left out, with no gap where it would have been. Content that uses the font's own classes (`<span class="mdi mdi-github">`) needs its
stylesheet in `cssFiles`.


## [Look and feel](</guides/look-and-feel>)

## [Publishing](</guides/publishing>)

## [Accessibility](</guides/accessibility>)
