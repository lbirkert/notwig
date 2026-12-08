use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::error::{Error, Result};

const DEFAULT_ICON: &[u8] = include_bytes!("../assets/icon.png");

/// Creates a new extension project directory.
///
/// Fails if `path` already exists. `package_name` defaults to the directory
/// name and `extension_id` defaults to `com.example.<name>`.
pub fn new(
    path: PathBuf,
    package_name: Option<String>,
    extension_id: Option<String>,
) -> Result<()> {
    if path.exists() {
        return Err(Error::message(format!("{} already exists", path.display())));
    }
    create(&path, package_name, extension_id)
}

/// Adds extension files to an existing directory.
///
/// `package_name` defaults to the directory name and `extension_id` defaults to
/// `com.example.<name>`.
pub fn init(
    path: PathBuf,
    package_name: Option<String>,
    extension_id: Option<String>,
) -> Result<()> {
    create(&path, package_name, extension_id)
}

fn create(path: &Path, package_name: Option<String>, extension_id: Option<String>) -> Result<()> {
    fs::create_dir_all(path).map_err(|error| Error::io(path, error))?;
    let directory_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty() && *name != ".")
        .map(ToOwned::to_owned)
        .or_else(|| {
            std::env::current_dir().ok().and_then(|dir| {
                dir.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
        })
        .ok_or_else(|| Error::message("could not derive an extension name from the path"))?;

    let package_name = package_name.unwrap_or_else(|| sanitize_pack_name(&directory_name));
    let slug = package_name.replace('_', "-");
    let extension_id = extension_id.unwrap_or_else(|| format!("com.example.{slug}"));
    let display_name = display_name(&directory_name);

    let files = [
        (PathBuf::from("Cargo.toml"), cargo_toml(&package_name)),
        (PathBuf::from("src/lib.rs"), library_rs()),
        (PathBuf::from("src/contract.rs"), contract_rs(&extension_id)),
        (PathBuf::from("src/hello.rs"), hello_rs()),
        (
            PathBuf::from("pack.json"),
            pack_json(&extension_id, &display_name),
        ),
        (PathBuf::from("build.rs"), BUILD_TEMPLATE.into()),
    ];
    for (relative, _) in &files {
        let target = path.join(relative);
        if target.exists() {
            return Err(Error::message(format!(
                "{} already exists; init does not overwrite files",
                target.display()
            )));
        }
    }
    let icon = path.join("icon.png");
    if icon.exists() {
        return Err(Error::message(format!(
            "{} already exists; init does not overwrite files",
            icon.display()
        )));
    }

    fs::create_dir_all(path.join("src")).map_err(|error| Error::io(path.join("src"), error))?;
    for (relative, contents) in files {
        let target = path.join(relative);
        fs::write(&target, contents).map_err(|error| Error::io(&target, error))?;
    }
    fs::write(&icon, DEFAULT_ICON).map_err(|error| Error::io(&icon, error))?;

    println!("created extension {extension_id} in {}", path.display());
    println!(
        "next: cd {} && cargo teilbar build --entrypoint wasm && cargo teilbar build --pack wasm",
        path.display()
    );
    Ok(())
}

fn sanitize_pack_name(name: &str) -> String {
    let mut out = String::new();
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
            out.push(character.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    let out = out.trim_matches(['-', '_']).to_owned();
    if out.is_empty() {
        "my-extension".into()
    } else if out.starts_with(|character: char| character.is_ascii_digit()) {
        format!("ext-{out}")
    } else {
        out
    }
}

fn display_name(name: &str) -> String {
    let mut out = String::new();
    for word in name.split(['-', '_']).filter(|word| !word.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            out.extend(first.to_uppercase());
            out.push_str(characters.as_str());
        }
    }
    if out.is_empty() {
        "My Extension".into()
    } else {
        out
    }
}

fn cargo_toml(package_name: &str) -> String {
    let repo = repo_root();
    CARGO_TEMPLATE
        .replace("__PACKAGE_NAME__", package_name)
        .replace(
            "__EXT_PATH__",
            &toml_path(&repo.join("teilbar/teilbar-ext")),
        )
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn toml_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn library_rs() -> String {
    LIB_TEMPLATE.into()
}

fn contract_rs(extension_id: &str) -> String {
    CONTRACT_TEMPLATE.replace("__EXTENSION_ID__", extension_id)
}

fn hello_rs() -> String {
    HELLO_TEMPLATE.into()
}

fn pack_json(extension_id: &str, display_name: &str) -> String {
    let manifest = json!({
        "manifest_version": teilbar_container::CURRENT_MANIFEST_VERSION,
        "id": extension_id,
        "name": display_name,
        "vendor": "Example",
        "author": "example",
        "version": "0.1.0",
        "api_version": teilbar_ext::ABI_VERSION,
        "targets": ["wasm", "native"],
        "capabilities": [],
        "description": "A new Teilbar extension.",
        "image": "icon.png"
    });
    let mut text = serde_json::to_string_pretty(&manifest).unwrap_or_default();
    text.push('\n');
    text
}

const CARGO_TEMPLATE: &str = r#"[package]
name = "__PACKAGE_NAME__"
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"

[lib]
crate-type = ["cdylib", "rlib"]

[workspace]

[dependencies]
teilbar-ext = { path = "__EXT_PATH__" }
serde = { version = "1", features = ["derive"] }

[build-dependencies]
serde_json = "1"
"#;

#[allow(clippy::needless_raw_string_hashes)]
const BUILD_TEMPLATE: &str = r#"//! Pass the pack author to the point macro.

use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=pack.json");
    let text = fs::read_to_string("pack.json").expect("read pack.json");
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid pack.json");
    if let Some(author) = value.get("author").and_then(|value| value.as_str()) {
        println!("cargo:rustc-env=TEILBAR_PACK_AUTHOR={author}");
    }
}
"#;

#[allow(clippy::needless_raw_string_hashes)]
const CONTRACT_TEMPLATE: &str = r#"use teilbar_ext::{ExtensionError, teilbar_ext_point, teilbar_ext_trait};

#[teilbar_ext_point(Greeter)]
pub struct GreeterPoint;

#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, name: String) -> Result<String, ExtensionError>;
}
"#;

const HELLO_TEMPLATE: &str = r#"use teilbar_ext::ExtensionError;

use crate::contract::Greeter;

pub struct Hello;

impl Greeter for Hello {
    async fn greet(&self, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}!"))
    }
}
"#;

#[allow(clippy::needless_raw_string_hashes)]
const LIB_TEMPLATE: &str = r#"//! Extension wiring and lifecycle entrypoints.

mod contract;
mod hello;

pub use contract::*;
pub use hello::*;

use teilbar_ext::{ExtensionPackBuilder, teilbar_ext_pack};

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(GreeterPoint);
    pack.add(GreeterPoint, || Hello);
}
"#;
