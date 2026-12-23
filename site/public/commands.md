Canonical: https://vados.gklijs.tech/commands

# Commands

Run `vados <command> --help` (or `vados <command> <subcommand> --help`) for the full flag list; this is a summary.

## `generate`

Reads the source and image trees and publishes a complete site to `--destination`.

```
vados generate --source root --img-source imgroot --destination public
```

Image processing, page rendering and HTML minification use available CPUs by default. Set `--jobs N` to
limit the workers, or `--jobs 1` for a serial run. Output bytes and diagnostic order are independent of the
worker count. Image cache reuse and cleanup follow the same rules in either mode.

Before writing, generation checks the source and reads every configuration file. Invalid JSON, unreadable source
folders, unsupported content references and incomplete menu or social entries fail with file-specific diagnostics,
leaving an existing destination untouched. Unreadable or malformed image manifests and missing image source files also
fail; an image that cannot be decoded or processed fails during publication. Invalid events and Luma events are
omitted with warnings, which are counted at the end. Other tolerated source problems are warnings too.

Output creation, writing and cleanup failures exit non-zero. An I/O or image-processing failure during publication
can leave partial output; fix the reported problem and run generation again. The output manifest advances only after
a complete run.

The library's `generator::generate` returns `Result<GenerateReport, GenerateError>`; the report contains the warnings,
and the error contains the findings that prevented publication. `generator::generate_with_jobs` accepts a
`NonZeroUsize` worker limit.

`--check-links` also runs the [link check](/guides/publishing#checking-links) on the result, and fails if it finds anything broken;
`--external` adds other sites to it, as warnings.

## `check`

Reads the same trees as `generate` and reports every problem it can find -- unreadable files, dangling content or
image references, incomplete social links, [accessibility problems](/guides/accessibility) in content, and so on -- without writing anything. Exits non-zero iff at least one
error-severity finding turned up; warnings are reported but never fail the check. Safe (and fast) to run on every
save.

Unknown JSON keys are warnings, including nested keys, with a close-name suggestion where possible.
Authoring commands refuse to rewrite a file containing unknown keys, so your data is not silently lost.
There are no exemptions for `_` or `x-` keys. In `main.json`, omitted `jsFiles` and `cssFiles` default to empty lists.

```
vados check --source root --img-source imgroot
```

`--output public` also runs the [link check](/guides/publishing#checking-links) on a site already generated there; `--external` adds
other sites to it, and `--weight` reports what each page [weighs](/guides/publishing#page-weight).

## Authoring content into an existing project

These subcommands change one piece of an already-scaffolded project at a time, instead of reading it wholesale the way
`generate`/`check` do. Each one checks itself against the same problems `check` would find before writing anything.
Any flag left unset is asked for interactively (a plain terminal prompt); a required piece with no terminal available
fails fast with a clear message instead of hanging.

- **`vados page new --source root --path /blog/my-post --title "My Post"`** -- creates a `page.json` for a path not
  yet in the source tree. `--content` names a `.md`/`.html` file or inline HTML; omitted, the page gets a bare
  `<h1>` heading. `--image` attaches an already-declared image as the hero, given `--img-source` to resolve it
  against. `--date 2026-10-22` (or `2026-10-22T09:30`) sets its publication date; under a parent ordered by date
  (see [Blogs and dated pages](/guides/writing#blogs-and-dated-pages)) it defaults to today. `--child-order date-desc` (or
  `date-asc`, or `order`, the default) sets how the new page lists its own children -- e.g. for a new blog section.
- **`vados image add --img-source imgroot --dir team --file-name alice.jpg --alt-text "Alice smiling"`** -- registers
  one image in an `images.json`, creating the file if the directory has none yet. `--alt-text` is required; images
  without it fail `check`.
- **`vados page add-image --source root --img-source imgroot --path /blog/my-post --existing-reference /team/alice`**
  -- attaches an image (freshly registered via `--dir`/`--file-name`, or already declared via
  `--existing-reference`) to a page. The first image attached to a page becomes its hero; every one after becomes a
  notification, unless `--as hero`/`--as notification` overrides that.
- **`vados social add --source root --provider github --handle gklijs`** -- adds a social link, named either by
  `--provider`/`--handle` for a recognised provider (see below) or by `--url`
  (plus `--icon`/`--brand-color`/`--label` for one vados doesn't recognise automatically -- `--label` is the link's
  accessible name, since it's rendered as an icon with no visible text). `--brand-color` (hex, with or without `#`)
  also overrides a recognised provider's own color, for example to show every icon in white on a dark navbar.
  `--provider mastodon --handle you@instance` adds a Mastodon link with its icon, color and label filled in.
  Supported providers: github, linkedin, facebook, youtube, twitter (X), bluesky, instagram, threads, tiktok,
  twitch, discord, reddit, gitlab, codeberg, stackoverflow, medium, spotify, soundcloud, vimeo, pinterest,
  telegram, whatsapp, signal and email. The init wizard offers these too. A URL alone is enough, for example
  `vados social add --source root --url https://bsky.app/profile/you.bsky.social` or
  `--url mailto:you@example.com`. Web links are recognised by their exact host, with or without `www.`,
  regardless of the path; a shared `/@you` path on an unknown host doesn't identify a provider.
  For `--handle`, omit a leading `@` (the provider's profile URL adds it where needed). Use a Discord user ID,
  Stack Overflow user ID, Spotify user ID, WhatsApp international phone number (digits only), Signal share-link
  token (the part after `#eu/`), or a full email address. For Discord invitations and Signal phone-number links,
  supply the complete `--url` instead. Self-hosted GitLab and other hosts still need custom metadata.
  Existing custom links to the new providers keep their explicit icon, colour and accessible name; missing
  fields get provider defaults. The original five providers keep their canonical icon and name.
- **`vados social update --source root --match github --url https://github.com/newhandle`** -- replaces an existing
  social link wholesale (same naming rules as `add`). `--match` is a substring of the existing link's url; `--index`
  disambiguates when more than one matches.
- **`vados social remove --source root --match github`** -- removes an existing social link.
- **`vados footer set --source root --content footer.md`** -- replaces the site-wide footer's content reference.
- **`vados menu add-item --source root --url /blog`** -- appends one entry to the main menu. `--title` is required
  for an external (`https://`) url; an internal one falls back to its target page's own title.
- **`vados menu remove-item --source root --match /blog`** -- removes a main-menu entry selected by a URL
  substring. When several match, `--index` selects one by its zero-based index among the matches.
- **`vados menu update-item --source root --match /blog --title News --position 0`** -- updates supplied
  `--url`, `--title` or `--icon` fields, keeping omitted fields. `--clear-title` restores an internal link's
  page title; `--clear-icon` removes its icon. `--position` moves the entry to a zero-based final position
  in the full menu. Selection uses the same `--match`/`--index` rules as removal. Invalid edits leave the file untouched.
- **`vados page add-luma-event --source root --path /events --event-id evt-AbC123 --title "Spring jam"`** -- links
  an event hosted on [Luma](https://luma.com) to a page; see [Luma events](/guides/events#luma-events). `--display` picks
  `event-page` (the default), `register-button` or `both`; `--button-label` changes the button's text (default
  "Register", in the site's language). `--start`, `--end` and `--time-zone` say when it is, so that
  [agendas](/guides/events#events) can list it.
- **`vados page enable-feed --source root --path /blog`** -- publishes an Atom feed of a page's dated children; see
  [Feeds](/guides/writing#feeds). `--title` and `--limit` set the feed's title and size. A feed needs the site's address, so when
  `main.json` has no `siteUrl` yet, `--site-url https://example.com` is required (or asked for) and written there.
  `--from`, `--depth`, `--include-unlisted` and `--summaries-only` choose its entries.
- **`vados page set-event --source root --path /agenda/jam --start 2026-11-05T14:00:00+01:00 --time-zone Europe/Amsterdam`**
  -- makes a page an event; see [Events](/guides/events#events). Takes `--end`, `--attendance`, `--status`, `--venue`, `--address`
  (or its parts: `--street`, `--postal-code`, `--locality`, `--region`, `--country`), `--organiser`,
  `--organiser-url`, `--performer` (repeated), `--cost`, `--price`, `--currency`, `--availability`, `--valid-from`,
  `--registration-url` and `--virtual-url`, and replaces any event the page has. An invalid event is refused. Changing an event raises its calendar `sequence`, unless `--sequence` sets it.
- **`vados page enable-agenda --source root --path /agenda`** -- lists events on a page. `--from`, `--depth` and
  `--include-unlisted` choose which.
- **`vados page add-tag --source root --path /blog/my-post --tag accessibility --tag events`** -- tags a page with
  [topics](/guides/writing#tags-and-topics), keeping the tags it has; `vados page remove-tag` takes them off again, however they're
  written. `page new` takes `--tag` too.
- **`vados page set-noindex --source root --path /check-your-email`** -- keeps a page out of search results and the
  sitemap; `--off` undoes it.
- **`vados search enable --source root`** -- publishes a [site search](/guides/search-and-contact#site-search). Takes `--from`, `--depth`,
  `--include-unlisted` and `--no-menu`.
- **`vados contact enable --source root --backend netlify`** -- publishes a [contact form](/guides/search-and-contact#contact-form). Takes
  `--page`, `--field` (once per field), `--success-page` and `--no-menu`, and for one backend each `--name`
  (Netlify), `--turnstile-site-key` (Cloudflare), or `--endpoint`, `--honeypot-field` and `--hidden-field name=value`
  (custom; `--endpoint` is also the Cloudflare Worker's path). Settings not given stay as they are; a new backend drops
  the old one's. For Cloudflare it writes the Worker if missing. `vados contact disable --source root` removes the form.
- **`vados spare-tile set --source root --title "More" --link "/topics=All topics" --link "/feed.xml=Subscribe"`** --
  sets the block of links (each `--link` splits at its last `=`) for [spare cells](/guides/look-and-feel#bulma-and-dark-mode); `vados spare-tile remove --source root` removes it.
- **`vados navbar set --source root --theme dark --dropdown-limit 8`** -- sets `navbarTheme` and `menuDropdownLimit`;
  see [The navbar](/guides/look-and-feel#the-navbar).


## [Configuration reference](</configuration>)

## [Guides](</guides>)

## [Developing vados](</developing>)
