# Using the examples

Explore the ISO catalogs in the [example gallery](../examples/). Each page
shows the library values used to populate a picker or display related data.
Open **Rust source** on a page to see the code for that example.

## Switch the display language

1. Open **All catalogs & subsets**.
2. Find the country code `US`.
3. Choose French under **Interface language**. The label becomes **États-Unis**
   and your selection stays in place.

The gallery supports English and French. Catalog entries without a French
label display their English name. To use catalog labels in your own app, see
[Localize catalog and picker labels](localization.md).

## Explore a data area

- In **Countries & subdivisions**, select a country and browse its subdivision
  hierarchy. The subdivision list updates to match the selected country.
- In **Currencies**, clear **Limit currencies to a country** to browse all active
  currencies. Turn the filter back on to see what the selected country uses.
- In **Telephone data**, enter an international prefix to see the detected
  region. It can differ from the default region you selected.
- In **All catalogs & subsets**, enter a code or supported alias to see the
  canonical value. The controls show both the code and its display label.

## Run the gallery locally

From a repository checkout, use the pinned Rust toolchain, its
`wasm32-unknown-unknown` target, Dioxus CLI 0.7.10, `just`, and Bun.

```sh
just web-build
just web-preview
```

Open the preview URL ending in `/iso-types/` and choose **Demos**.
