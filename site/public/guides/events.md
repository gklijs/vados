Canonical: https://vados.gklijs.tech/guides/events

# Events

## Events

A page becomes an event with `event` in its `page.json`:

```json
"event": {
  "start": "2026-11-05T14:00:00-05:00",
  "end": "2026-11-05T15:30:00-05:00",
  "timeZone": "America/New_York",
  "attendance": "online",
  "status": "scheduled",
  "organiser": "Community group",
  "venue": "Online",
  "address": null,
  "cost": null,
  "registrationUrl": "https://example.com/register",
  "virtualUrl": null,
  "sequence": 0
}
```

Only `start` and `timeZone` are required. `attendance` is `online`, `inPerson` or `mixed`; `status` is `scheduled`,
`cancelled`, `postponed` or `rescheduled`.

- **Nothing is made up.** A detail left out shows as "not confirmed" and is left out of structured data and calendar
  files. No `cost` never means free, and no `virtualUrl` is taken from a registration link.
- **Times are checked strictly.** `start` and `end` need a UTC offset, and must be what `timeZone` really shows at that
  moment. That catches a winter offset in summer and a time a clock change skips, while either occurrence of a repeated
  autumn hour stays valid. An invalid event, including one that's missing a field or has a misspelt status, is an error
  in `check`, and `generate` leaves it off the page and publishes the rest.
- **Search engines** get schema.org `Event` data instead of `BlogPosting`. Its identity is the page's address plus
  `#event`, so keep the path when you reschedule or cancel.
- **Rich results.** Google shows an event more readily with a few more details, all optional and never guessed:

  ```json
  "event": {
    "start": "2026-11-05T19:30:00+01:00",
    "timeZone": "Europe/Amsterdam",
    "address": { "street": "Street 1", "postalCode": "1234 AB", "locality": "Utrecht", "country": "NL" },
    "organiser": "Example Network",
    "organiserUrl": "https://example.org",
    "performers": ["Alice", "Bob"],
    "cost": "Free",
    "price": 0, "currency": "EUR", "availability": "inStock",
    "validFrom": "2026-10-01T09:00:00+02:00"
  }
  ```

  An address in parts becomes a `PostalAddress`, and readers and calendars see it on one line; a text `address` keeps
  working. `price` and `currency` go to search engines only, while readers see `cost`; `check` warns when only one of
  them is given. Performers are shown under "With" and named as `performer`s. `validFrom` is when registration or
  ticket sales open; `check` warns when it's after the start.
- **Calendars:** with a `siteUrl`, each event gets a calendar file next to its page, `/agenda/jam.ics`, linked from the
  page. Raise `sequence` whenever an event changes, so subscribers take the change; `vados page set-event` does that for
  you. Serve `.ics` files as `text/calendar`, with short caching. `check` warns about events without a `siteUrl`.

A page can list events with `"agenda": true`, or `{ "from": "/events", "depth": 1, "includeUnlisted": true }`. Without
`from` it takes those below it. They're listed soonest first, and with a `siteUrl` also published as a subscribable
`calendar.ics`. [Luma events](/guides/events#luma-events) that say when they are join in, linking to Luma: those on the selected pages,
and those on the agenda's own page, whatever `from` says. To keep one of its own out, leave off its `start` and
`timeZone`. Every event is in the page, and a small script hides those that have ended, with a button to show them
again, so a page cached for days stays right. Without JavaScript all of them stay visible.

## Luma events

A page can show events hosted on [Luma](https://luma.com) in its main area, right after its own content. Each one is
listed under `lumaEvents` in the page's `page.json`; most pages link one, but any number is fine:

```json
"lumaEvents": [
  { "eventId": "evt-AbC123", "title": "Spring jam", "display": "both", "buttonLabel": "Sign up" }
]
```

- `eventId` is Luma's event ID (`evt-...`), shown in the event's embed options on Luma.
- `title` is required: it's the text of a plain link to the event on Luma, always shown, and the accessible name of
  the embedded event page.
- `display` is `eventPage` (Luma's embedded event page, which includes registration -- the default),
  `registerButton` (a button opening Luma's registration over the page), or `both`.
- `buttonLabel` is the register button's text, defaulting to "Register" in the site's language.

An event is shown only on the page that lists it, not on pages beneath it. Luma's button script is loaded only on
pages that show a register button; pages without a Luma event make no requests to Luma. `check` reports an event
ID that isn't of the form `evt-...` or an event without a title as errors (`generate` leaves such an event off the
page), and the same event listed twice on one page as a warning. Nothing is fetched from Luma by `check` or
`generate`, so whether the event actually exists isn't checked.

An event can also say when it happens, with `start`, `end` and `timeZone` read the same way as a page's
[`event`](/guides/events#events). Those are typed by hand, since nothing is fetched from Luma, and they only matter to agendas and
calendars: an event without them is shown on its page as usual and stays out of those.


## [Look and feel](</guides/look-and-feel>)

## [Publishing](</guides/publishing>)

## [Accessibility](</guides/accessibility>)
