// Compiles the documentation's list of Bulma modules with Dart Sass. With Bulma's own
// colours this is the stylesheet vados publishes, `assets/bulma/bulma.min.css`;
// with others it's what the browser tests compare vados's recoloured copy with.
//
//   npm run bulma    rewrites assets/bulma/bulma.min.css
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "../..");
export const committedStylesheet = path.join(repo, "assets/bulma/bulma.min.css");

// The stylesheet as bytes, for colours such as `{ primary: "#00796b" }`.
export function compileBulma(colors = {}) {
  const guide = fs.readFileSync(path.join(repo, "site/root/guides/look-and-feel/content.md"), "utf8");
  const modules = guide.match(/^@use "bulma\/sass\/[a-z/-]+";/gm);
  const settings = Object.entries(colors).map(([name, value]) => `$${name}: ${value}`);
  // Loaded first either way, so its rules come first either way too.
  const configuration = [`@use "bulma/sass/utilities"${settings.length ? ` with (${settings.join(", ")})` : ""};`];
  return execFileSync(
    path.join(here, "node_modules/.bin/sass"),
    [`--load-path=${path.join(here, "node_modules")}`, "--quiet-deps", "--no-source-map", "--style=compressed", "--stdin"],
    { input: [...configuration, ...modules].join("\n") },
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  fs.writeFileSync(committedStylesheet, compileBulma());
  console.log(`wrote ${path.relative(repo, committedStylesheet)}`);
}
