Canonical: https://vados.gklijs.tech/guides/accessibility

# Accessibility

Every published page declares the site's language (`main.json`'s `language`, defaulting to `en`) on its root
element, offers a skip-to-content link and marked-up navigation/main/footer landmarks, and gives every icon-only
control (social links, the menu toggles, the [dropdown buttons](/guides/look-and-feel#the-navbar)) an accessible name -- a social link's is
its provider's own name, or an explicit `--label` for one vados doesn't recognise. Every declared image requires alternative text; `check` flags
one that doesn't.

A page's title is its one `<h1>`, and the titles of its tiles and Luma events are `<h2>`s under it, so headings
outline the page for search engines and for screen-reader users jumping between headings. Start a page's own content
at `##` (or `<h2>`): `check` warns about a `#` heading or `<h1>` in it, since that would make a second one.

`check` also warns about common problems in what you write, in pages' content, tiles and the footer. They are
warnings, so a site still builds:

- **Vague link text.** Screen-reader users often list a page's links, out of context, so a link's text should say
  where it goes. `check` warns about links reading "click here", "read more", "here", "link", "more" and the like (in
  English, Dutch, German, French and Spanish, ignoring case and surrounding punctuation such as "»"), and about links
  with no text at all: no words, no `aria-label`, no image with alternative text in them. A link whose `aria-label`
  names the destination passes, whatever its visible text.
- **Skipped heading levels.** Headings go down one level at a time: `##` followed by `####` makes screen-reader users
  look for the missing `###`. Content right below the page title starts at `##`, and a tile's content below its title
  at `###`. Going back up any number of levels is fine.
- **Tables without header cells.** A `<table>` with no `<th>` leaves screen readers unable to say which column a cell
  is in. Markdown tables always have a header row.
- **Alternative text that says nothing**, in `images.json` and in images in content: a file name (`IMG_1234.jpg`,
  `photo.png`), a camera's file name (`DSC_0042`), just "image" or "photo", or a description starting with "image of",
  "picture of" or "photo of" (or "foto van", "Bild von", "photo de", "imagen de"), which screen readers already
  announce. An empty `alt=""` in content marks a decorative image and is left alone.
- **Social icons that hardly stand out from the navbar**; see [Bulma and dark mode](/guides/look-and-feel#bulma-and-dark-mode).
- **Very long sentences and paragraphs**; see [Readability](/guides/accessibility#readability).

The text vados adds itself -- the skip link, the names of the navigation landmarks and menu toggles, event details, the
site search and a Luma register button's default label -- follows the site language. It's available in English, Dutch, German, French and
Spanish (matched on the language alone, so `nl-BE` gets Dutch); for any other language it falls back to English and
`check` warns about it.

## Readability

Accessibility is more than screen readers. Readers with dyslexia or ADHD, autistic readers and readers in a second
language all do better with text that is easy to scan. vados helps with that without any script in the browser:

- **Reading time.** With `"readingTime": true` in `main.json`, dated pages show how long they take to read after
  their date, such as "12 March 2026 · 4 min read", on the page itself and on the tiles and side notifications that
  link to it. It counts the words of the page's content at 200 a minute, a bit below the average adult's pace so it
  also holds for slower readers, rounded up. The text follows the site language.
- **Comfortable typography.** With `"comfortableTypography": true`, the text of a page's own content -- paragraphs,
  lists, quotes and headings, not images, tables or code -- runs at most about 70 characters wide, with lines 1.6 times
  the font size apart and more space between paragraphs and list items. It is part of the inline style, so it works
  with your own stylesheet too, and like the rest of vados's styling it is in `rem`/`em`, so it follows the reader's
  font size.
- **Long sentences and paragraphs.** `check` warns about a sentence of more than 40 words and a paragraph of more than
  150, in pages' content and tiles, naming how long it is and how it starts. Plain-language guides advise 15 to 25
  words a sentence on average, so only the sentences far past that are flagged. Sentence ends take the site language's
  common abbreviations into account (English, Dutch, German, French and Spanish), such as "e.g.", "bijv.", "z.B.",
  "p.ex." or "p.ej.", and initials. Lists, table cells and lines ended by a line break count on their own; code blocks
  don't count.

Beyond that, plain language helps most: short sentences, one idea per paragraph, common words, headings that say what
follows, lists for steps and options, and explaining a term the first time it's used. vados doesn't score readability
(that needs dictionaries or language models per language), so read your text back, or have someone else read it.


## [Site search and contact form](</guides/search-and-contact>)

## [Look and feel](</guides/look-and-feel>)

## [Publishing](</guides/publishing>)
