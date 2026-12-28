//! Configured locale expansion: validate the model, then emit Rust.

use std::io::Write as _;

use es_fluent_shared::inventory;
use proc_macro2::TokenStream;

mod emit;
mod model;
mod scope;

pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let model = model::Model::parse(attr, item)?;
    // The ES Fluent CLI reads build-time inventory without linking the runtime registry.
    if model.custom
        && let Some(path) = std::env::var_os(inventory::EXPORT_ENV)
    {
        export_custom_labels(&model, &path).map_err(|error| {
            syn::Error::new_spanned(
                &model.input.ident,
                format!("cannot export custom locale labels: {error}"),
            )
        })?;
    }
    Ok(emit::emit(&model))
}

fn export_custom_labels(model: &model::Model, path: &std::ffi::OsStr) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(&model.inventory()?)?;
    line.push(b'\n');
    std::fs::OpenOptions::new()
        .append(true)
        .open(path)?
        .write_all(&line)
}
