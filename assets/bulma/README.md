# Bulma

`bulma.min.css` is the part of [Bulma](https://bulma.io/) 1.0.4 (Jeremy Thomas, MIT; see `LICENSE`) that vados's pages
use: the modules in the documentation's list (`site/root/guides/look-and-feel/content.md`), compiled by Dart Sass with Bulma's own colours. vados publishes it as
`/css/bulma.min.css` unless a site turns that off.

A site's `colors` only change CSS variables Bulma derives from its named colours, in the rules that set its themes.
`src/stylesheet.rs` works those out as Bulma's Sass does (`utilities/css-variables.scss`) and replaces their values
in this file; nothing else in it depends on the colours.

To rebuild it, after upgrading Bulma or Sass in `tests/browser/package.json` or changing that list:

```
cd tests/browser
npm ci
npm run bulma
```

The browser tests fail while this file differs from what Dart Sass makes of the list, and when a site's colours
don't come out byte for byte as Dart Sass compiles them. After a Bulma upgrade, check `src/stylesheet.rs` against
the new `css-variables.scss` too.
