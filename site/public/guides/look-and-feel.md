Canonical: https://vados.gklijs.tech/guides/look-and-feel

# Look and feel

## Bulma and dark mode

Pages are styled with [Bulma](https://bulma.io/) 1.0, by default [compiled by vados](/guides/look-and-feel#the-stylesheet). Bulma follows the reader's
colour-scheme preference, so pages show its dark theme to readers who prefer one, and so does the default background
(`has-background-light-soft`). Colours a site chooses -- the navbar, notification colours, brand colours of social
icons -- stay as chosen in both themes. What sits on a chosen colour follows that colour instead of the reader's
scheme (Bulma's `theme-light` on a light colour, `theme-dark` on a dark one), so a heading in a yellow notification
stays dark, and a yellow navbar's menus stay light. No brand colour is readable on every navbar: black logos (Threads,
TikTok, Medium and email) disappear on a black navbar, and bright ones (Instagram, Spotify, WhatsApp) on the default
yellow one. `check` warns about a social icon with less than 3:1 contrast against the navbar (WCAG's minimum for
graphics), worked out from `navbarColor` and the site's [`colors`](/guides/look-and-feel#the-stylesheet), and suggests black (`000000`) or
white (`ffffff`) instead; give it as `color` in `menu.json` or `--brand-color` when adding/updating the link. With
`"includeDefaultCss": false` vados can't know the navbar's colour and doesn't check, and a stylesheet that sets
`--vados-nav-bg` may need other colours than the ones `check` suggests.

A page's own content sits in Bulma columns, with its left and right notifications in a two-column Bulma grid below it,
read row by row; on a phone they stack in that same order. Side by side the tiles grow to end with a taller side
column. When one column has more tiles, the cells the other is missing can hold a block of links, such as an archive,
topics or a way to subscribe:

```json
"spareTile": { "title": "More to read", "links": [{ "url": "/topics", "title": "All topics" }] }
```

It's shown on a tablet and wider, since tiles stack on a phone and leave no cell over, and needs no script. `check`
warns about a link to a page that doesn't exist. Without one, the shorter column's last tile stretches down alongside
the longer one, unless it has an image: then the stretch would look like a large empty block, so the cell stays empty. With
`"stretchSideNotification": true` in `main.json` the last side notification also grows to end with the page's content;
without it, side notifications keep their own height. A site that brings its own stylesheet in `cssFiles`, or compiles
Bulma through `package.json`, must use Bulma 1.0 or later: Bulma 0.9's tiles are no longer used, and `check` fails on a stylesheet
or dependency still on Bulma 0.x. After bumping `package.json`, run `npm run build` to rewrite the compiled CSS.

A site with a fixed palette, which isn't meant to change with the reader's preference, can opt out: `"colorScheme":
"light"` (or `"dark"`) in `main.json` pins every page to that Bulma theme with `data-theme` on `<html>`. Colours chosen
for notifications and the navbar keep their own theme either way. The theme a chosen colour carries is based on Bulma's
default colours (a light `warning` and `info`, a dark `link`), so a site that recolours these to something of the
opposite brightness gets the wrong hint on that colour and needs CSS of its own for what sits on it.

### The stylesheet

`generate` compiles the part of Bulma vados's pages use (the [list below](/guides/look-and-feel#compiling-only-what-vados-needs)) into one
stylesheet, publishes it as `/css/bulma.min.css` and links it from every page. Nothing is loaded from another site, so
visitors' addresses aren't sent to a CDN, and no Node.js or Sass is needed: vados carries Bulma 1.0.4 compiled by Dart
Sass, and puts in the site's colours as Bulma's Sass would; see [`assets/bulma`](https://github.com/gklijs/vados/blob/main/assets/bulma/README.md).

Give the site's colours in `main.json`, as hex colours; those left out keep Bulma's own:

```json
"colors": { "primary": "#00796b", "link": "#1a5fb4" }
```

The names are Bulma's: `primary`, `link`, `info`, `success`, `warning` and `danger`, which also colour notifications
and the navbar (`navbarColor`). `check` fails on a colour that isn't hex (`#00796b` or `#077`), and warns about colours
set while `"includeDefaultCss": false` turns the compiled stylesheet off.

With `#00796b` as primary, the stylesheet is 580 KB, 53.3 KB with gzip, against 678 KB and 65.2 KB for all of Bulma
from jsDelivr: 18% less to download, over a connection the browser already has open. Most of what's left are Bulma's
colour variables for both themes and its colour helper classes.

To compile Bulma yourself, with other variables or modules, put your stylesheet in `cssFiles` and set
`"includeDefaultCss": false`; the [next sections](/guides/look-and-feel#moving-an-existing-site-to-bulma-10) show how. To keep loading all
of Bulma from jsDelivr, do the same with its address:

```json
"cssFiles": ["https://cdn.jsdelivr.net/npm/bulma@1.0.4/css/bulma.min.css"],
"includeDefaultCss": false
```

A site scaffolded by an earlier `vados init` compiles Bulma with npm. To let vados do it instead, move the `$primary`
from `sass/main.scss` to `colors.primary`, remove `/css/main.min.css` from `cssFiles` and the `includeDefaultCss` line,
delete `package.json`, `package-lock.json` and `sass/`, and drop `npm install && npm run build` from the `command` in
`netlify.toml`.

### Moving an existing site to Bulma 1.0

1. Set `"bulma": "^1.0.4"` in `package.json` and run `npm install`.
2. In `sass/main.scss`, replace `$primary: ...; @import "bulma/bulma";` by
   `@use "bulma/sass" with ($primary: ...);`. Bulma's variables are given as it is loaded now; `@import` still works
   but is deprecated. In `package.json`, build with `sass --load-path=node_modules --quiet-deps ...`.
3. Check the other variables you set. Bulma 1.0 has no `$colors` map: the named colours are `$primary`, `$link`, `$info`,
   `$success`, `$warning` and `$danger`, and `$custom-colors` adds more. Bulma's own defaults for `$link` and the
   others now apply where the old stylesheet left them out, so a tile in a colour you never styled may now show one.
   `$footer-background-color` and the other footer variables still exist, but default to colours that follow the colour
   scheme; set `--bulma-footer-background-color` in CSS to colour the footer in both.
4. Drop CSS that was written for Bulma 0.9's tiles or for vados's old mobile layout: anything on `.tile`, `.is-ancestor`,
   `.is-parent`, `#child-tiles-left`, `#child-tiles-right`, or an inline `order` on `#sub-l-*`/`#sub-r-*`. vados no
   longer emits them.
5. Run `npm run build`, then `vados check`: it fails while `cssFiles` or `package.json` still name Bulma 0.x, and warns
   about an `@import` of Bulma left in `sass/main.scss`.
6. Look at dark mode, or pin the site with `colorScheme`. Your own `$title-color` or other colour overrides apply in
   both themes.

### Compiling only what vados needs

These are the parts of Bulma that vados's templates use, in Bulma's own order, and what [its own
stylesheet](/guides/look-and-feel#the-stylesheet) compiles. A site that compiles its own stylesheet can load just these instead of all of
Bulma. A test keeps the list in step with the templates, so check it again when you upgrade vados:

```scss
@use "bulma/sass/themes";
@use "bulma/sass/base";
@use "bulma/sass/elements/block";
@use "bulma/sass/elements/box";
@use "bulma/sass/elements/button";
@use "bulma/sass/elements/content";
@use "bulma/sass/elements/icon";
@use "bulma/sass/elements/image";
@use "bulma/sass/elements/notification";
@use "bulma/sass/elements/title";
@use "bulma/sass/form/shared";          // these three only for the site search and contact form
@use "bulma/sass/form/input-textarea";
@use "bulma/sass/form/tools";
@use "bulma/sass/components/breadcrumb";
@use "bulma/sass/components/menu";
@use "bulma/sass/components/navbar";
@use "bulma/sass/grid/columns";
@use "bulma/sass/grid/grid";
@use "bulma/sass/layout/container";
@use "bulma/sass/layout/footer";
@use "bulma/sass/layout/section";
@use "bulma/sass/helpers/color";
@use "bulma/sass/helpers/flexbox";
@use "bulma/sass/helpers/gap";
@use "bulma/sass/helpers/spacing";
@use "bulma/sass/helpers/typography";
@use "bulma/sass/helpers/visibility";
```

Give your colours to the first one that takes them, for example `@use "bulma/sass/utilities" with ($primary: #00796b);`
before this list. Classes your own content uses need their modules added too.

## The navbar

A main menu entry with children has a normal link to its page, plus a button that opens the list of its children. The
button follows the [disclosure navigation pattern](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/examples/disclosure-navigation/):
opening one list closes the others, `Escape` closes it and returns focus to the button, and it closes when focus leaves
it or on a click elsewhere. `Escape` also closes the burger menu. Without JavaScript the button stays hidden and
hovering or focusing opens the list. `"includeDefaultJs": false` leaves that script out, so a site doing this needs its
own.

No menu item is ever out of reach. A menu too wide for its bar wraps onto a second line, and the page moves down to stay
clear of the taller bar (that part needs the script). Open lists stay on the screen and scroll when long. A dropdown
lists up to 12 children, newest first in a section ordered by date, then ends in a link to the section;
`"menuDropdownLimit"` in `main.json` changes the number. Pages not shown there stay listed everywhere else.

Bulma's burger breakpoint, 1024px by default, is compiled into its stylesheet, so `main.json` can't set it. A long menu
that looks better with a burger on a small laptop can raise it in a [stylesheet of its own](/guides/look-and-feel#the-stylesheet), where
Bulma is loaded:
`@use "bulma/sass/components/navbar" with ($navbar-breakpoint: 1216px);`. vados's own rules follow whichever one you
compile.

The bar's text follows its colour, and the page you're on is marked by a bottom line and heavier text. With Bulma's
default colours every `navbarColor` reaches at least 4.5:1, in both colour schemes. A stylesheet that recolours the bar
can set these custom properties, with no need for selectors that depend on vados's markup:

| Property | What it colours | Default |
| --- | --- | --- |
| `--vados-nav-bg` | the bar and the open burger menu | Bulma's colour for `navbarColor` |
| `--vados-nav-ink` | text, icons, the burger and the dropdown buttons | what Bulma pairs with that colour |
| `--vados-nav-accent` | the line under the current and hovered item | the ink |
| `--vados-nav-hover` | the background of a hovered item | none |
| `--vados-nav-dropdown-bg` | an open list | Bulma's surface for the theme |
| `--vados-nav-dropdown-ink` | text in an open list | Bulma's strong text colour |

```css
:root { --vados-nav-bg: #4a1d96; --vados-nav-ink: #fff; }
```

vados can't see a colour compiled into your stylesheet, so when you make `$warning` deep violet, say which theme belongs
on it with `"navbarTheme": "dark"` in `main.json` (or `"light"`). Without it, the theme comes from the colour's default
brightness in Bulma. Set the properties on `:root` or `#nav-bar`. vados's inline style comes before your stylesheets, so
a rule of your own with the same weight wins.

## Faster navigation

Moving to another page of a vados site is an ordinary page load, made quicker and smoother by two browser features
that need no script. Browsers without them load pages as before.

- **Speculation Rules.** Every page carries a `<script type="speculationrules">` that has the browser fetch a page of
  the site in the background once the reader holds the pointer over a link to it for a moment, or starts pressing
  it, so the page is usually there by the time the click lands. Chrome and Edge support them. Only the page itself is
  fetched (a prefetch): its images and scripts load as usual once it opens, and none of its scripts run before then,
  so a hover never loads Mermaid, a Luma checkout or an embedded video. A hover that doesn't end in a click costs that
  page's HTML, typically about 10 kB.
- **View transitions.** Moving between pages of the site cross-fades instead of flashing white, through
  `@view-transition { navigation: auto; }` in vados's inline style. Readers who ask their system for reduced motion
  get the ordinary page change. Chrome, Edge and Safari support it.

Links that are never fetched ahead: those to other sites, to a path ending in a file extension (feeds, calendar
files, Markdown versions, images and other downloads; vados's pages have none), to the contact form's endpoint, and
links marked `download`, `rel="nofollow"` or `class="no-prefetch"`. The browser fetches an address when any link to
it qualifies, so marking one link doesn't stop the fetch when another link on the page leads to the same address.

`"speculationRules": false` and `"viewTransitions": false` in `main.json` turn them off, each on its own. A strict
Content-Security-Policy needs `'inline-speculation-rules'` in `script-src` for the rules, or a hash of them: they're
the same on every page of a site. Without either, the browser ignores them and reports the policy violation, and
pages work as without them.


## [Site search and contact form](</guides/search-and-contact>)

## [Publishing](</guides/publishing>)

## [Accessibility](</guides/accessibility>)
