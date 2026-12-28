# Research: linting CSS for invalid values

2026-12-28. This doc compares tools that find CSS declarations that browsers ignore, such as the two
`display: span` rules in `assets/bookmarks.css`. It is for whoever decides whether fosdem lints its
CSS. It came up while working on the slice "tidy the web app".

## The problem

A browser drops a declaration whose value does not match its property's grammar, and applies the
rest of the rule ([CSS Syntax Level 3, consume a declaration](https://www.w3.org/TR/css-syntax-3/#consume-declaration);
[MDN, CSS error handling](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_syntax/Error_handling)).
No warning reaches the page. `span` is not one of the values that
[CSS Display Level 3](https://www.w3.org/TR/css-display-3/#the-display-properties) defines for
`display`, so `display: span` has no effect.

fosdem holds CSS in two places:

- `assets/bookmarks.css`
- `<style>` blocks in the Askama templates `webapp/templates/index.html` and
  `webapp/templates/timetables.html`

## Tools tested

Each tool was run on `assets/bookmarks.css` as committed at `4280d78`, which holds both
`display: span` declarations.

| Tool | Version | Licence | Governed by | Finds `display: span` |
| --- | --- | --- | --- | --- |
| [Stylelint](https://stylelint.io/), rule [`declaration-property-value-no-unknown`](https://stylelint.io/user-guide/rules/declaration-property-value-no-unknown/) | 18.3.0 | MIT | [stylelint](https://github.com/stylelint/stylelint) maintainers | Yes, both |
| [ESLint](https://eslint.org/) with [`@eslint/css`](https://github.com/eslint/css), rule [`no-invalid-properties`](https://github.com/eslint/css/blob/main/docs/rules/no-invalid-properties.md) | eslint 10.17.0, @eslint/css 2.0.1 | Apache-2.0 | [OpenJS Foundation](https://openjsf.org/) | Yes, both |
| [Biome](https://biomejs.dev/linter/css/rules), every rule group on | 2.6.12 | MIT OR Apache-2.0 | [Biome](https://github.com/biomejs/biome) maintainers | No |
| [lightningcss](https://github.com/parcel-bundler/lightningcss), strict parse, then error recovery with warnings collected | 1.0.0-alpha.72 | MPL-2.0 | [Parcel](https://github.com/parcel-bundler) | No |

Stylelint reports:

```
33:14  ✖  Unknown value "span" for property "display"  declaration-property-value-no-unknown
45:14  ✖  Unknown value "span" for property "display"  declaration-property-value-no-unknown
```

ESLint reports the same two positions, and lists the grammar that `display` accepts:

```
33:14  error  Invalid value 'span' for property 'display'. Expected [ <display-outside> || <display-inside> ] | <display-listitem> | <display-internal> | <display-box> | <display-legacy> | <-non-standard-display>  css/no-invalid-properties
```

Stylelint and ESLint both check values against the property grammars in
[CSSTree](https://github.com/csstree/csstree) (3.2.1, MIT). The two tools are two front ends to
one source of grammar data.

Biome has rules for unknown properties, units and functions, but none for an unknown value of a
known property.

lightningcss parses `display: span` without an error in strict mode, and reports no warning with
error recovery on. It prints the declaration back out unchanged. A test that flattens CSS through
lightningcss therefore cannot detect an invalid value.

## Templates

Stylelint lints the `<style>` blocks in HTML through the custom syntax
[`postcss-html`](https://github.com/ota-meshi/postcss-html) (2.0.1, MIT):

```js
export default {
  rules: {
    "declaration-property-value-no-unknown": true,
    "property-no-unknown": true,
  },
  overrides: [{ files: ["**/*.html"], customSyntax: "postcss-html" }],
};
```

Askama's `{% %}` and `{{ }}` tags outside the `<style>` blocks did not disturb it. The two
templates pass. A copy of `timetables.html` with `display: span` added inside its `<style>` block
fails at the right line and column.

ESLint's CSS language was not tried on HTML.

## Requirements

- Stylelint 18.3.0 needs Node `^22.22.2 || ^24.15.0 || >=26.0.0`. On Node 20 it fails at startup.
- eslint 10.17.0 and @eslint/css 2.0.1 need Node `^20.19.0 || ^22.13.0 || >=24`.
- Either tool adds a `package.json` and a Node toolchain to a repository that is otherwise Rust.

## Recommendation

Stylelint, with only `declaration-property-value-no-unknown` and `property-no-unknown` switched on,
and `postcss-html` for the templates. It is the one tool tested that covers both places fosdem
keeps CSS. A shared config such as `stylelint-config-standard` adds rules on formatting and naming,
which this question does not need.

It could run as a recipe in `just test`, with Node 22.22 or later added to `just prerequisites`.

## Open questions

- Whether `just test` takes on a Node toolchain, or the check runs on its own recipe.
- Whether Font Awesome's or Bulma's CSS, which the pages load from a CDN, is in scope. Neither is in
  the repository.
