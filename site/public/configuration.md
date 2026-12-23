Canonical: https://vados.gklijs.tech/configuration

# Configuration reference

Paths below are relative to the source tree, except `images.json`, which lives in
an image-tree directory. Dotted keys describe nested objects; `[]` means each array
entry. Required nested keys apply only when their enclosing object is supplied.
“Absent” means no value or feature is supplied. Optional fields represented as nullable values in the schemas also accept `null`
(the defaulted `jsFiles` and `cssFiles` arrays do not).
The tables describe behaviour when a key is omitted, rather than values written by
`init`. Follow the section links for examples and constraints; the [schemas](/getting-started#editor-support)
provide enum values and editor validation. Unknown keys produce `check` warnings
and block authoring rewrites that would lose them.

## `main.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](/getting-started#editor-support). |
| `author` | object | Site title | Who writes the site, named in structured data and feeds. The site title when absent. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.logo` | string | Absent | An organization's logo, as an image reference such as `/logo`, at least 112×112 pixels. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.name` | string | Required | The author's name. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.parentOrganization` | object | Absent | The larger organization this one is part of, such as a party for one of its networks. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.parentOrganization.name` | string | Required | Its name. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.parentOrganization.url` | string | Absent | Its website. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.type` | `person`, `organization` | `person` | Whether a person or an organization (a club, network, association or company) runs the site. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `author.url` | string | Absent | The author's own page, when it isn't the site's home page. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `backgroundClass` | string | `has-background-light-soft` | The CSS class(es) on the page's background; `has-background-light-soft` when absent. [Details](/guides/look-and-feel#bulma-and-dark-mode). |
| `codeHighlight` | boolean | `true` (with highlight feature) | Whether fenced Markdown code blocks that name a language are highlighted. On when absent. [Details](/guides/writing#code-blocks). |
| `colorScheme` | `light`, `dark` | Reader preference | Pins every page to Bulma's light or dark theme. Without it, pages follow the reader's colour-scheme preference. [Details](/guides/look-and-feel#bulma-and-dark-mode). |
| `contact` | object | Absent | Publishes a contact form, at `/contact` unless `page` says otherwise. [Details](/guides/search-and-contact#contact-form). |
| `contact.backend` | `netlify`, `cloudflare`, `custom` | Required | Where submissions go: Netlify Forms, a Cloudflare Worker next to the site, or a form service of your own. [Details](/guides/search-and-contact#contact-form). |
| `contact.endpoint` | string | `/api/contact` (`cloudflare`) | `custom`: the form service's full `https://` address (required). `cloudflare`: the path the Worker answers. [Details](/guides/search-and-contact#contact-form). |
| `contact.fields` | array of `name`, `firstName`, `lastName`, `email`, `phone`, `subject`, `message` | `["name", "email", "message"]` | The form's fields, in this order. `email` and `message` are required. [Details](/guides/search-and-contact#contact-form). |
| `contact.hiddenFields` | object of strings | Absent | `custom` only: hidden fields sent with every submission, such as a redirect address or a public access key. Nothing secret: they are in the page's HTML. [Details](/guides/search-and-contact#contact-form). |
| `contact.honeypotField` | string | Absent | `custom` only: the hidden spam-trap field your form service expects, such as `_gotcha`, `_honey` or `botcheck`. [Details](/guides/search-and-contact#contact-form). |
| `contact.menu` | boolean | `true` | Whether the main menu gets an entry for the form's page. On when absent. [Details](/guides/search-and-contact#contact-form). |
| `contact.name` | string | `contact` | `netlify` only: the form's name in Netlify's dashboard. [Details](/guides/search-and-contact#contact-form). |
| `contact.page` | string | `/contact` | The page showing the form. A page of your own there gives the title and text above it. [Details](/guides/search-and-contact#contact-form). |
| `contact.successPage` | string | `page` + `/thanks` | The page visitors see after sending, made by vados when the site has none there. No default for `custom`, where the form service decides. [Details](/guides/search-and-contact#contact-form). |
| `contact.turnstileSiteKey` | string | Absent | `cloudflare` only: your Turnstile widget's site key, checked by the Worker with its secret key. [Details](/guides/search-and-contact#contact-form). |
| `colors` | object | Absent | Bulma's named colours in the stylesheet vados compiles, as hex colours such as `#00796b`. Bulma's own for those left out. [Details](/guides/look-and-feel#the-stylesheet). |
| `colors.danger` | string | Bulma's red | The colour of `danger` notifications. [Details](/guides/look-and-feel#the-stylesheet). |
| `colors.info` | string | Bulma's cyan | The colour of `info` notifications. [Details](/guides/look-and-feel#the-stylesheet). |
| `colors.link` | string | Bulma's blue | The colour of links. [Details](/guides/look-and-feel#the-stylesheet). |
| `colors.primary` | string | `#00d1b2` | The site's main colour, of `primary` notifications and the like. [Details](/guides/look-and-feel#the-stylesheet). |
| `colors.success` | string | Bulma's green | The colour of `success` notifications. [Details](/guides/look-and-feel#the-stylesheet). |
| `colors.warning` | string | Bulma's yellow | The colour of `warning` notifications and the navbar's default. [Details](/guides/look-and-feel#the-stylesheet). |
| `comfortableTypography` | boolean | `false` | Typography that is easier on the eyes in a page's own content: lines of at most about 70 characters, and more space between lines and paragraphs. Off when absent. [Details](/guides/accessibility#readability). |
| `cssFiles` | array of strings | `[]` | Extra stylesheets every page loads, as URLs or paths from the site root. They must use Bulma 1.0 or later. [Details](/guides/look-and-feel#bulma-and-dark-mode). |
| `defaultImage` | string | Absent | An image reference, like a page's `image` (`/team/alice`), shown in link previews of pages without a hero image of their own. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `description` | string | Absent | A short description of the site for search engines and link previews, used on every page without a `summary` of its own. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `favicon` | string | Absent | A file in the source root, such as `favicon.svg`, `favicon.png` or `favicon.ico`, published at the site root as every page's icon. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `fediverseCreator` | string | From Mastodon social link | Your fediverse handle, `@user@instance`, which Mastodon shows as the author of link previews. Taken from a Mastodon social link when absent. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `footerContent` | string | Required | The footer on every page: inline HTML, or the name of a `.md` or `.html` file in the source root. [Details](/getting-started#project-layout). |
| `includeDefaultCss` | boolean | `true` | Whether vados publishes the part of Bulma its pages use, compiled with `colors`, as `/css/bulma.min.css`, and pages load it. On when absent; turn it off when `cssFiles` holds a Bulma of your own. [Details](/guides/look-and-feel#the-stylesheet). |
| `includeDefaultJs` | boolean | `true` | Whether pages also load vados's own script, which runs the navbar's dropdowns and burger menu. On when absent. [Details](/getting-started#project-layout). |
| `jsFiles` | array of strings | `[]` | Extra scripts every page loads, as URLs or paths from the site root. [Details](/getting-started#project-layout). |
| `language` | string | `en` | The site's language as a BCP 47 tag, such as `en`, `nl` or `nl-BE`; `en` when absent. It sets each page's `lang` and the language of the text vados adds itself. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `markdown` | boolean | `false` | Publishes a Markdown version of every page next to its HTML, such as `/blog/post.md`. Off when absent. [Details](/guides/writing#markdown-versions). |
| `menuDropdownLimit` | unsigned integer | `12` | How many children a main menu dropdown lists before ending in a link to the section; 12 when absent. [Details](/guides/look-and-feel#the-navbar). |
| `mermaid` | boolean | `true` | Whether fenced `mermaid` blocks become diagrams in the reader's browser. On when absent. [Details](/guides/writing#diagrams). |
| `mermaidScript` | string | jsDelivr Mermaid module | Where pages with a diagram load Mermaid from: an http(s) module URL, or a path from the site root to a file in `staticDir`. jsDelivr when absent. [Details](/guides/writing#diagrams). |
| `navbarColor` | `White`, `Black`, `Light`, `Dark`, `Primary`, `Link`, `Info`, `Success`, `Warning`, `Danger` | `Warning` | The navbar's Bulma colour; `Warning` when absent. [Details](/guides/look-and-feel#the-navbar). |
| `navbarTheme` | `light`, `dark` | Navbar colour brightness | Which Bulma theme sits on the navbar, for a stylesheet that recolours `navbarColor` to the opposite brightness. Without it, the colour's default brightness decides. [Details](/guides/look-and-feel#the-navbar). |
| `pageWeightBudget` | unsigned integer | No budget | The most a page may weigh on a first visit, in bytes: `check --output` warns about every published page that weighs more. No budget when absent. [Details](/guides/publishing#page-weight). |
| `readingTime` | boolean | `false` | Shows how long a dated page takes to read, next to its date on the page and on the tiles that link to it. Off when absent. [Details](/guides/accessibility#readability). |
| `search` | boolean / object | Disabled | Publishes a site search at `/search`: `true`, or which pages to search. [Details](/guides/search-and-contact#site-search). |
| `search.depth` | unsigned integer | Unlimited | How many levels below `from` to look; any depth when absent. [Details](/guides/search-and-contact#site-search). |
| `search.from` | string / array of strings | Every page | Only pages below this path, or these paths. Every page when absent. [Details](/guides/search-and-contact#site-search). |
| `search.includeUnlisted` | boolean | `false` | Also search pages with `"listed": false`. [Details](/guides/search-and-contact#site-search). |
| `search.menu` | boolean | `true` | Whether the main menu gets an entry for the search. On when absent. [Details](/guides/search-and-contact#site-search). |
| `siteTitle` | string | Required | The site's name: the home page's title, and part of every other page's `<title>`. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `siteUrl` | string | Absent | Where the site is published, such as `https://example.com`. Feeds, the sitemap, calendar files and link-preview images need it. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `spareTile` | object | Absent | A block of links for the cells the shorter column of tiles leaves empty, such as an archive or a way to subscribe. [Details](/guides/look-and-feel#the-navbar). |
| `spareTile.links` | array of objects | Required | Links shown in the spare tile. [Details](/guides/look-and-feel#the-navbar). |
| `spareTile.links[].title` | string | Required | The link's text. [Details](/guides/look-and-feel#the-navbar). |
| `spareTile.links[].url` | string | Required | A page's path, such as `/topics`, or a full URL. [Details](/guides/look-and-feel#the-navbar). |
| `spareTile.title` | string | Absent | The block's heading. [Details](/guides/look-and-feel#the-navbar). |
| `speculationRules` | boolean | `true` | Whether pages tell the browser to fetch a page of the site in the background once the reader hovers over a link to it, so it opens sooner. On when absent. [Details](/guides/look-and-feel#faster-navigation). |
| `staticDir` | string | Absent | A directory, relative to the source root, whose files are published as they are at the site root: `robots.txt`, `_headers`, downloads. [Details](/guides/writing#static-files-and-unlisted-pages). |
| `stretchSideNotification` | boolean | `false` | Whether the last side notification grows to end where the page's content does. Off when absent. [Details](/getting-started#project-layout). |
| `tags` | object | Absent | Where the pages for pages' `tags` are published. [Details](/guides/writing#tags-and-topics). |
| `tags.path` | string | `/topics` | The path of the page listing every topic, such as `/onderwerpen`; each topic's page goes below it. `/topics` when absent. [Details](/guides/writing#tags-and-topics). |
| `titleSeparator` | string | ` · ` | What goes between a page's title and the site title in `<title>`; ` · ` when absent. [Details](/guides/publishing#search-engines-and-browser-tabs). |
| `viewTransitions` | boolean | `true` | Whether moving between pages of the site cross-fades instead of flashing, unless the reader asks for reduced motion. On when absent. [Details](/guides/look-and-feel#faster-navigation). |

## `menu.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](/getting-started#editor-support). |
| `mainMenu` | array of objects | Required | The navbar's entries, in order. [Details](/guides/look-and-feel#the-navbar). |
| `mainMenu[].icon` | string | Page icon | A Material Design Icons name, such as `home`; the page's own icon when absent. [Details](/guides/look-and-feel#the-navbar). |
| `mainMenu[].title` | string | Page title; required for external URL | The entry's text. Required for a full URL; a page's own title when absent. [Details](/guides/look-and-feel#the-navbar). |
| `mainMenu[].url` | string | Required | A page's path, such as `/blog`, or a full URL. [Details](/guides/look-and-feel#the-navbar). |
| `socials` | array of objects | Required | Links to your profiles on other sites, in order. [Details](/guides/look-and-feel#the-navbar). |
| `socials[].color` | string | Provider default; required for custom URL | The icon's colour, in hex with or without `#`, such as `6364FF`. Required for a site vados doesn't recognise; it also overrides a recognised site's own colour. [Details](/guides/look-and-feel#the-navbar). |
| `socials[].icon` | string | Provider default; required for custom URL | A bundled icon name (Material Design Icons plus extra social logos). Required for a site vados doesn't recognise. [Details](/guides/look-and-feel#the-navbar). |
| `socials[].label` | string | Provider default; required for custom URL | What screen readers announce for the link, which has no visible text. Required for a site vados doesn't recognise. [Details](/guides/look-and-feel#the-navbar). |
| `socials[].url` | string | Required | The profile address or mailto: email link, or a page of the site itself such as `/contact`. Common providers are recognised by host (with or without www.); [`vados social add`](/commands#authoring-content-into-an-existing-project) lists them. [Details](/guides/look-and-feel#the-navbar). |

## `page.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](/getting-started#editor-support). |
| `agenda` | boolean / object | Disabled | Lists events from elsewhere on this page, soonest first: `true` for those below it, or which pages to take them from. [Details](/guides/events#events). |
| `agenda.depth` | unsigned integer | Unlimited | How many levels below `from` to look; any depth when absent. [Details](/guides/events#events). |
| `agenda.from` | string / array of strings | Current page | Events on pages below this path, or these paths. The pages below this one when absent. [Details](/guides/events#events). |
| `agenda.includeUnlisted` | boolean | `false` | Also list events on pages with `"listed": false`. [Details](/guides/events#events). |
| `childOrder` | `order`, `dateDesc`, `dateAsc` | `order` | How this page's children are ordered in menus and tiles; `order` when absent. [Details](/guides/writing#blogs-and-dated-pages). |
| `content` | string | Required | The page's content: inline HTML, or the name of a `.md` or `.html` file in the page's directory. [Details](/guides/writing#blogs-and-dated-pages). |
| `date` | string | Absent | When the page was published: `YYYY-MM-DD`, optionally with a time, such as `2026-10-22T09:30`. [Details](/guides/writing#blogs-and-dated-pages). |
| `event` | object | Absent | Makes the page an event. [Details](/guides/events#events). |
| `event.address` | string / object | Absent | The venue's address: a line of text, or its parts, which search engines read best. [Details](/guides/events#events). |
| `event.address.country` | string | Absent | The country: a two-letter code such as `NL`, or its name. [Details](/guides/events#events). |
| `event.address.locality` | string | Absent | The town or city. [Details](/guides/events#events). |
| `event.address.postalCode` | string | Absent | The postal code, such as `1234 AB`. [Details](/guides/events#events). |
| `event.address.region` | string | Absent | The province, state or region. [Details](/guides/events#events). |
| `event.address.street` | string | Absent | The street and number, such as `Street 1`. [Details](/guides/events#events). |
| `event.attendance` | `online`, `inPerson`, `mixed` | Not confirmed | How people attend. [Details](/guides/events#events). |
| `event.availability` | `inStock`, `soldOut`, `preOrder` | Absent | Whether tickets or places are still to be had. [Details](/guides/events#events). |
| `event.cost` | string | Absent | What it costs, as the organiser states it. Leaving it out means unknown, never free. [Details](/guides/events#events). |
| `event.currency` | string | Absent | The currency of `price`, as an ISO 4217 code such as `EUR`. [Details](/guides/events#events). |
| `event.end` | string | Absent | When it ends, in the same form as `start`. [Details](/guides/events#events). |
| `event.organiser` | string | Absent | Who organises it. [Details](/guides/events#events). |
| `event.organiserUrl` | string | Absent | The organiser's website, as an http(s) URL. [Details](/guides/events#events). |
| `event.performers` | array of strings | Absent | Who performs or speaks, by name. [Details](/guides/events#events). |
| `event.price` | number | Absent | The price as a number, `0` when free, for search engines; `cost` stays what readers see. Needs `currency`. [Details](/guides/events#events). |
| `event.registrationUrl` | string | Absent | Where to register, as an http(s) URL. [Details](/guides/events#events). |
| `event.sequence` | unsigned integer | `0` | Raise it whenever the event changes, so calendar subscribers take the change. `vados page set-event` does so for you. [Details](/guides/events#events). |
| `event.start` | string | Required | When it starts, with the UTC offset `timeZone` shows at that moment: `2026-11-05T14:00:00-05:00`. [Details](/guides/events#events). |
| `event.status` | `scheduled`, `cancelled`, `postponed`, `rescheduled` | Not confirmed | Whether it goes ahead. [Details](/guides/events#events). |
| `event.timeZone` | string | Required | The IANA time zone it happens in, such as `America/New_York`. [Details](/guides/events#events). |
| `event.validFrom` | string | Absent | When registration or ticket sales open, in the same form as `start`. [Details](/guides/events#events). |
| `event.venue` | string | Absent | Where it happens: the venue's name. [Details](/guides/events#events). |
| `event.virtualUrl` | string | Absent | Where to attend online, as an http(s) URL. Never taken from `registrationUrl`. [Details](/guides/events#events). |
| `feed` | boolean / object | Disabled | Publishes an Atom feed of the page's dated children at the page's path plus `/feed.xml`: `true`, or the feed's settings. Needs main.json's `siteUrl`. [Details](/guides/writing#feeds). |
| `feed.content` | `full`, `summary` | `full` | What an entry carries; the page's full content when absent. [Details](/guides/writing#feeds). |
| `feed.depth` | unsigned integer | Direct children without from; unlimited with from | How many levels below `from` to look: any depth when `from` is given, only direct children when it isn't. [Details](/guides/writing#feeds). |
| `feed.from` | string / array of strings | Absent | Takes entries from below this path, or these paths, instead of the page's own direct children. [Details](/guides/writing#feeds). |
| `feed.includeUnlisted` | boolean | `false` | Also takes pages with `"listed": false`, which feeds otherwise leave out. [Details](/guides/writing#feeds). |
| `feed.limit` | unsigned integer | `20` | How many entries the feed holds; 20 when absent. [Details](/guides/writing#feeds). |
| `feed.title` | string | Site title plus page title | The feed's title; the site title plus the page's when absent. [Details](/guides/writing#feeds). |
| `icon` | string | Absent | A Material Design Icons name, such as `home` or `rss`, shown with the page in menus. [Details](/guides/writing#blogs-and-dated-pages). |
| `image` | string | Absent | The page's hero image, as an image reference: the image's directory in the image tree and its file name without extension, such as `/team/alice`. [Details](/guides/writing#blogs-and-dated-pages). |
| `latest` | object | Absent | Shows the newest dated pages from elsewhere in the site as tiles. [Details](/guides/writing#feeds). |
| `latest.depth` | unsigned integer | Unlimited | How many levels below a section to look; any depth when absent. [Details](/guides/writing#feeds). |
| `latest.from` | object | Required | A section's path, such as `/blog`, or a list of them. [Details](/guides/writing#feeds). |
| `latest.limit` | unsigned integer | `4` | How many pages to show; 4 when absent. [Details](/guides/writing#feeds). |
| `leftNotifications` | array of objects | Absent | Tiles in the left column below the page's content. [Details](/guides/writing#blogs-and-dated-pages). |
| `leftNotifications[].color` | `White`, `Black`, `Light`, `Dark`, `Primary`, `Link`, `Info`, `Success`, `Warning`, `Danger` | `Info` or `Link`, by tile | The tile's Bulma colour; `Info` or `Link` when absent, depending on the tile. [Details](/guides/writing#blogs-and-dated-pages). |
| `leftNotifications[].content` | string | Required | The tile's text: inline HTML, or the name of a `.md` or `.html` file in the page's directory. [Details](/guides/writing#blogs-and-dated-pages). |
| `leftNotifications[].image` | string | Absent | An image reference, such as `/team/alice`, shown in the tile. [Details](/guides/writing#blogs-and-dated-pages). |
| `leftNotifications[].title` | string | Absent | The tile's heading. [Details](/guides/writing#blogs-and-dated-pages). |
| `leftNotifications[].url` | string | Absent | Where the tile links to: a page's path or a full URL. [Details](/guides/writing#blogs-and-dated-pages). |
| `listed` | boolean | `true` | `false` publishes the page but keeps it out of menus, side tiles, feeds, the site search and the sitemap. [Details](/guides/writing#static-files-and-unlisted-pages). |
| `lumaEvents` | array of objects | Absent | Events hosted on Luma, shown after the page's content. [Details](/guides/events#luma-events). |
| `lumaEvents[].buttonLabel` | string | Localized “Register” | The register button's text; "Register" in the site's language when absent. [Details](/guides/events#luma-events). |
| `lumaEvents[].display` | `eventPage`, `registerButton`, `both` | `eventPage` | How the event is shown; `eventPage` when absent. [Details](/guides/events#luma-events). |
| `lumaEvents[].end` | string | Absent | When it ends, in the same form as `start`. [Details](/guides/events#luma-events). |
| `lumaEvents[].eventId` | string | Required | Luma's event ID, `evt-...`, shown in the event's embed options on Luma. [Details](/guides/events#luma-events). |
| `lumaEvents[].start` | string | Absent | When it starts, for agendas and calendars, in the same form as an event's `start`. Nothing is fetched from Luma. [Details](/guides/events#luma-events). |
| `lumaEvents[].timeZone` | string | Absent | The IANA time zone it happens in, such as `Europe/Amsterdam`. [Details](/guides/events#luma-events). |
| `lumaEvents[].title` | string | Required | The text of the link to the event on Luma, and the embedded event page's accessible name. Required. [Details](/guides/events#luma-events). |
| `noindex` | boolean | `false` | Keeps the page out of search results, the site search and the sitemap, while it stays listed in menus. [Details](/guides/writing#blogs-and-dated-pages). |
| `order` | unsigned integer | `4294967295` (after explicit orders) | Where the page comes among its siblings when they are ordered by `order`: lower first, then by title. [Details](/guides/writing#blogs-and-dated-pages). |
| `rightNotifications` | array of objects | Absent | Tiles in the right column below the page's content. [Details](/guides/writing#blogs-and-dated-pages). |
| `rightNotifications[].color` | `White`, `Black`, `Light`, `Dark`, `Primary`, `Link`, `Info`, `Success`, `Warning`, `Danger` | `Info` or `Link`, by tile | The tile's Bulma colour; `Info` or `Link` when absent, depending on the tile. [Details](/guides/writing#blogs-and-dated-pages). |
| `rightNotifications[].content` | string | Required | The tile's text: inline HTML, or the name of a `.md` or `.html` file in the page's directory. [Details](/guides/writing#blogs-and-dated-pages). |
| `rightNotifications[].image` | string | Absent | An image reference, such as `/team/alice`, shown in the tile. [Details](/guides/writing#blogs-and-dated-pages). |
| `rightNotifications[].title` | string | Absent | The tile's heading. [Details](/guides/writing#blogs-and-dated-pages). |
| `rightNotifications[].url` | string | Absent | Where the tile links to: a page's path or a full URL. [Details](/guides/writing#blogs-and-dated-pages). |
| `subTitle` | string | Absent | A line shown under the title. [Details](/guides/writing#blogs-and-dated-pages). |
| `summary` | string | Absent | A short description of the page for search engines, link previews, feeds and the tiles advertising it. [Details](/guides/writing#blogs-and-dated-pages). |
| `tags` | array of strings | Absent | The topics the page is about, such as `["accessibility", "events"]`. Each topic gets a page listing the pages tagged with it. [Details](/guides/writing#tags-and-topics). |
| `title` | string | Required | The page's title: its heading, and its name in menus and tiles. [Details](/guides/writing#blogs-and-dated-pages). |
| `updated` | string | Absent | When the page last changed meaningfully, in the same form as `date`. [Details](/guides/writing#blogs-and-dated-pages). |

## `images.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](/getting-started#editor-support). |
| `list` | array of objects | Required | The images, each published as responsive AVIF and WebP variants. [Details](/getting-started#project-layout). |
| `list[].altText` | string | Required | What the image shows, for readers who can't see it. Required; `check` warns about a file name or "image of ...". [Details](/guides/accessibility). |
| `list[].fileName` | string | Required | The image file, in the same directory as this images.json. [Details](/getting-started#project-layout). |
| `list[].title` | string | Absent | The image's caption. [Details](/getting-started#project-layout). |
| `title` | string | Absent | A title for the directory's images. [Details](/getting-started#project-layout). |


## [Commands](</commands>)

## [Guides](</guides>)

## [Developing vados](</developing>)
