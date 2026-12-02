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
pub mod theme;
