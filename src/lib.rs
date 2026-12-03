//! Build extensions for Portix, in the style of Zed's extensions.
//!
//! An extension is a folder:
//!
//! ```text
//! my-extension/
//!   extension.toml      what it is, what it adds, what it may do
//!   themes/*.json       terminal themes (no code)
//!   extension.wasm      code, for views (a later Portix)
//! ```
//!
//! This crate holds the rules Portix applies when it installs one: [`manifest`]
//! for `extension.toml`, [`theme`] for theme files, and [`package`] for the
//! folder as a whole. Portix uses this same crate, so `portix-extension check`
//! and Portix's Install dev extension never disagree.

pub mod manifest;
pub mod package;
pub mod registry;
pub mod theme;
pub mod ui;

/// The WebAssembly interface between Portix and an extension's code
/// (`portix:extension@0.1.0`). Portix embeds the same text and checks it
/// matches, so both sides always agree.
pub const WIT: &str = include_str!("../wit/portix.wit");

/// What an extension's code uses: the Portix interfaces it may call and the
/// `Guest` trait it implements, generated from [`WIT`]. Build the extension
/// with `cargo build --target wasm32-wasip2 --release` and copy the `.wasm`
/// to `extension.wasm`.
///
/// ```ignore
/// use portix_extension::guest::{Guest, export_extension};
///
/// struct Hello;
/// impl Guest for Hello {
///     fn render(_view: String) -> String { portix_extension::ui::Node::text("Hello", Default::default()).to_json() }
///     fn event(_view: String, _id: String, _value: String) {}
/// }
/// export_extension!(Hello);
/// ```
#[cfg(feature = "guest")]
pub mod guest {
    wit_bindgen::generate!({
        path: "wit",
        world: "extension",
        pub_export_macro: true,
        export_macro_name: "export_extension",
        default_bindings_module: "portix_extension::guest",
    });
}
