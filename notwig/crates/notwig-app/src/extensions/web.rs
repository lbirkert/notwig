#![allow(clippy::unused_self)]

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;

use notwig_core::dsp::{DeviceFactory, DeviceSpec};
use notwig_ext::{
    ExtensionArchive, WebExtensionPackage, read_archive, read_extension_files,
    validate_extension_id,
};
use super::web_host::{WebTypedHost, build_runtime};
use notwig_ext_api::{
    AudioSubEditorDescriptor, AudioSubEditorHost, CommandContext, CommandDescriptor, CommandEffect,
    DevicePanelHost, ExtensionConfig, ExtensionIndexEntry, ExtensionInfo, ExtensionStatus,
};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;

use super::ExtensionEvent;
use super::UninstalledExtensions;
use super::index::{
    IndexFetchResult, MAX_INDEX_BYTES, merge_indexes, normalize_indexes, select_download,
    sha256_hex, verify_sha256,
};
use crate::web::storage::OpfsEntryKind;

const EXTENSIONS_DIR: &str = "notwig-extensions";
const CONFIG_KEY: &str = "notwig.extension-config";
const UNINSTALLED_KEY: &str = "notwig.uninstalled-extensions";
const STOCK_PACKAGE: &str = "extensions/ext-devices-wasm.zip";
const MAX_ICON_BYTES: usize = 4 * 1024 * 1024;

pub(crate) struct ExtensionManager {
    config: ExtensionConfig,
    uninstalled: UninstalledExtensions,
    host: Option<WebTypedHost>,
    infos: Vec<ExtensionInfo>,
    errors: Vec<String>,
    failed_paths: BTreeMap<String, Option<String>>,
    icons: BTreeMap<String, Arc<Vec<u8>>>,
    loading: bool,
    index_entries: Vec<ExtensionIndexEntry>,
    index_icons: BTreeMap<String, Arc<Vec<u8>>>,
    index_errors: Vec<String>,
    index_loading: bool,
    index_loaded: bool,
    load_rx: Option<mpsc::Receiver<LoadOutcome>>,
    index_rx: Option<mpsc::Receiver<IndexFetchResult>>,
    admin_rx: Option<mpsc::Receiver<Result<AdminEvent, String>>>,
}

struct LoadOutcome {
    host: Option<WebTypedHost>,
    errors: Vec<String>,
    icons: BTreeMap<String, Arc<Vec<u8>>>,
    failed_infos: Vec<ExtensionInfo>,
    failed_paths: BTreeMap<String, Option<String>>,
}

enum AdminEvent {
    Installed {
        id: String,
        name: String,
        version: String,
        hash: String,
    },
    Removed {
        id: String,
    },
}

impl ExtensionManager {
    pub(crate) fn load() -> Self {
        let config = load_config();
        let mut manager = Self {
            config,
            uninstalled: load_uninstalled(),
            host: None,
            infos: Vec::new(),
            errors: Vec::new(),
            failed_paths: BTreeMap::new(),
            icons: BTreeMap::new(),
            loading: false,
            index_entries: Vec::new(),
            index_icons: BTreeMap::new(),
            index_errors: Vec::new(),
            index_loading: false,
            index_loaded: false,
            load_rx: None,
            index_rx: None,
            admin_rx: None,
        };
        manager.reload();
        manager.start_index_fetch();
        manager
    }

    fn start_load(&mut self) {
        self.loading = true;
        let (sender, receiver) = mpsc::channel();
        self.load_rx = Some(receiver);
        let config = self.config.clone();
        let uninstalled = self.uninstalled.clone();
        spawn_local(async move {
            let (packages, mut errors, icons, failed_infos, failed_paths) =
                load_packages(&uninstalled).await;
            let host = build_runtime(&packages)
                .map(|runtime| WebTypedHost::new(Arc::new(runtime)));
            if host.is_none() {
                errors.push("Could not load the browser extension runtime.".into());
            }
            let _ = sender.send(LoadOutcome {
                host,
                errors,
                icons,
                failed_infos,
                failed_paths,
            });
        });
    }

    pub(crate) fn reload(&mut self) {
        self.start_load();
    }

    pub(crate) fn busy(&self) -> bool {
        self.load_rx.is_some() || self.index_rx.is_some() || self.admin_rx.is_some()
    }

    pub(crate) fn poll(&mut self) -> Vec<ExtensionEvent> {
        let mut events = Vec::new();
        if self.poll_load() {
            events.push(ExtensionEvent::Loaded);
        }
        self.poll_index();
        self.poll_admin(&mut events);
        events
    }

    fn poll_load(&mut self) -> bool {
        let outcome = match self.load_rx.as_ref().map(mpsc::Receiver::try_recv) {
            Some(Ok(outcome)) => outcome,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.load_rx = None;
                self.loading = false;
                self.errors = vec!["Extension loading stopped.".into()];
                return false;
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => return false,
        };
        self.load_rx = None;
        self.loading = false;
        tracing::debug!(errors = outcome.errors.len(), "loaded browser extensions");
        self.infos = outcome.failed_infos;
        self.host = outcome.host;
        self.errors = outcome.errors;
        self.icons = outcome.icons;
        self.failed_paths = outcome.failed_paths;
        true
    }

    fn poll_index(&mut self) {
        let result = match self.index_rx.as_ref().map(mpsc::Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Disconnected)) => IndexFetchResult {
                entries: Vec::new(),
                errors: vec!["Extension index request stopped.".into()],
                images: BTreeMap::new(),
            },
            Some(Err(mpsc::TryRecvError::Empty)) | None => return,
        };
        self.index_rx = None;
        self.index_loading = false;
        self.index_loaded = true;
        self.index_entries = result.entries;
        self.index_icons = result
            .images
            .into_iter()
            .map(|(id, bytes)| (id, Arc::new(bytes)))
            .collect();
        self.index_errors = result.errors;
    }

    fn poll_admin(&mut self, events: &mut Vec<ExtensionEvent>) {
        let result = match self.admin_rx.as_ref().map(mpsc::Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                Err("Extension operation stopped.".into())
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => return,
        };
        self.admin_rx = None;
        match result {
            Ok(AdminEvent::Installed {
                id,
                name,
                version,
                hash,
            }) => {
                if self.uninstalled.clear(&id) {
                    if let Err(error) = self.persist_uninstalled() {
                        events.push(ExtensionEvent::Error(error));
                    }
                }
                let settings = self.config.settings.entry(id).or_default();
                settings.installed_hash = Some(hash);
                if let Err(error) = self.persist_result() {
                    events.push(ExtensionEvent::Error(error));
                }
                events.push(ExtensionEvent::Installed { name, version });
                self.start_load();
            }
            Ok(AdminEvent::Removed { id }) => {
                self.infos.retain(|info| info.id != id);
                self.start_load();
            }
            Err(error) => events.push(ExtensionEvent::Error(error)),
        }
    }

    pub(crate) fn commands(&self) -> Vec<CommandDescriptor> {
        self.host.as_ref().map(WebTypedHost::commands).unwrap_or_default()
    }

    pub(crate) fn audio_sub_editors(&self) -> Vec<AudioSubEditorDescriptor> {
        self.host.as_ref().map(WebTypedHost::audio_sub_editors).unwrap_or_default()
    }

    pub(crate) fn execute_command(
        &self,
        id: &str,
        context: &CommandContext,
    ) -> Result<CommandEffect, String> {
        let host = self
            .host
            .as_ref()
            .ok_or_else(|| "Extension host is not loaded.".to_owned())?;
        host.execute_command(id, context)
    }

    pub(crate) fn specs(&self) -> Vec<DeviceSpec> {
        self.host.as_ref().map(WebTypedHost::specs).unwrap_or_default()
    }

    pub(crate) fn factory(&self) -> Option<Arc<dyn DeviceFactory>> {
        self.host.as_ref().map(WebTypedHost::factory)
    }

    pub(crate) fn audio_sub_editor_host(&self) -> Option<Box<dyn AudioSubEditorHost>> {
        self.host
            .as_ref()
            .map(|host| Box::new(WebTypedHost::clone_ref(host)) as Box<dyn AudioSubEditorHost>)
    }

    pub(crate) fn bottom_panel_host(&self) -> Option<Box<dyn notwig_ext_api::BottomPanelHost>> {
        self.host.as_ref().map(|host| {
            Box::new(WebTypedHost::clone_ref(host)) as Box<dyn notwig_ext_api::BottomPanelHost>
        })
    }

    pub(crate) fn panel_host(&self) -> Option<Box<dyn DevicePanelHost>> {
        self.host
            .as_ref()
            .map(|host| Box::new(WebTypedHost::clone_ref(host)) as Box<dyn DevicePanelHost>)
    }

    pub(crate) fn engine_runtime(&self) -> Option<crate::engine_build::EngineExtensionRuntime> {
        None
    }

    pub(crate) fn infos(&self) -> Vec<ExtensionInfo> {
        self.infos.clone()
    }

    pub(crate) fn error(&self) -> Option<&str> {
        self.errors.first().map(String::as_str)
    }

    pub(crate) fn errors(&self) -> Vec<String> {
        self.errors.clone()
    }

    pub(crate) fn icons(&self) -> BTreeMap<String, Arc<Vec<u8>>> {
        let mut icons = self.icons.clone();
        for (id, bytes) in &self.index_icons {
            icons.entry(id.clone()).or_insert_with(|| Arc::clone(bytes));
        }
        icons
    }

    pub(crate) fn indexes(&self) -> Vec<String> {
        self.config.indexes.clone()
    }

    pub(crate) fn index_entries(&self) -> Vec<ExtensionIndexEntry> {
        self.index_entries.clone()
    }

    pub(crate) fn index_errors(&self) -> Vec<String> {
        self.index_errors.clone()
    }

    pub(crate) fn index_loading(&self) -> bool {
        self.index_loading
    }

    pub(crate) fn index_loaded(&self) -> bool {
        self.index_loaded
    }

    pub(crate) fn set_indexes(&mut self, indexes: Vec<String>) {
        let indexes = normalize_indexes(indexes);
        if self.config.indexes == indexes {
            return;
        }
        self.config.indexes = indexes;
        self.persist();
        self.index_entries.clear();
        self.index_errors.clear();
        self.index_loading = false;
        self.index_loaded = false;
        self.index_rx = None;
        self.start_index_fetch();
    }

    pub(crate) fn refresh_index(&mut self) {
        if self.index_loading {
            return;
        }
        self.start_index_fetch();
    }

    fn start_index_fetch(&mut self) {
        if self.config.indexes.is_empty() {
            self.index_rx = None;
            self.index_entries.clear();
            self.index_errors.clear();
            self.index_loading = false;
            self.index_loaded = true;
            return;
        }
        let indexes = self.config.indexes.clone();
        self.index_loading = true;
        let (sender, receiver) = mpsc::channel();
        self.index_rx = Some(receiver);
        spawn_local(async move {
            let result = fetch_indexes(indexes).await;
            let _ = sender.send(result);
        });
    }

    pub(crate) fn install_from_index(&mut self, id: &str) -> Result<(), String> {
        if self.admin_rx.is_some() {
            return Err("An extension operation is already running.".into());
        }
        let entry = self
            .index_entries
            .iter()
            .find(|entry| entry.id == id)
            .cloned()
            .ok_or_else(|| format!("Extension {id} is not in the current index."))?;
        let download = select_download(&entry)
            .cloned()
            .ok_or_else(|| format!("Extension {id} has no WASM package."))?;
        let hash = download.hash.clone();
        let (sender, receiver) = mpsc::channel();
        self.admin_rx = Some(receiver);
        spawn_local(async move {
            let result = async {
                let bytes = crate::web::storage::fetch_bytes(&download.url)
                    .await?
                    .ok_or_else(|| format!("{}: not found", download.url))?;
                verify_sha256(&bytes, &download.hash)?;
                let archive = read_archive(&bytes, Some(entry.id.as_str()))
                    .map_err(|error| error.to_string())?;
                let package = WebExtensionPackage::from_archive(archive.clone())
                    .map_err(|error| error.to_string())?;
                let name = package.name().to_owned();
                let version = package.version().to_owned();
                install_archive(package.id(), &archive).await?;
                Ok(AdminEvent::Installed {
                    id: entry.id,
                    name,
                    version,
                    hash,
                })
            }
            .await;
            let _ = sender.send(result);
        });
        Ok(())
    }

    pub(crate) fn install_zip(&mut self, _path: PathBuf) -> Result<(), String> {
        Err("Use the browser ZIP picker to install a WASM extension.".into())
    }

    pub(crate) fn install_zip_bytes(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        if self.admin_rx.is_some() {
            return Err("An extension operation is already running.".into());
        }
        let archive = read_archive(&bytes, None).map_err(|error| error.to_string())?;
        let package = WebExtensionPackage::from_archive(archive.clone())
            .map_err(|error| error.to_string())?;
        let id = package.id().to_owned();
        let name = package.name().to_owned();
        let version = package.version().to_owned();
        let hash = sha256_hex(&bytes);
        let (sender, receiver) = mpsc::channel();
        self.admin_rx = Some(receiver);
        spawn_local(async move {
            let result = install_archive(&id, &archive)
                .await
                .map(|()| AdminEvent::Installed {
                    id,
                    name,
                    version,
                    hash,
                });
            let _ = sender.send(result);
        });
        Ok(())
    }

    pub(crate) fn uninstall(&mut self, id: &str) -> Result<(), String> {
        if self.admin_rx.is_some() {
            return Err("An extension operation is already running.".into());
        }
        if let Some(path) = self.failed_paths.get(id).cloned() {
            self.uninstalled.mark(id);
            self.persist_uninstalled()?;
            let id = id.to_owned();
            let (sender, receiver) = mpsc::channel();
            self.admin_rx = Some(receiver);
            spawn_local(async move {
                let result = match path {
                    Some(path) => crate::web::storage::remove_opfs_path(&path).await,
                    None => Ok(()),
                }
                .map(|()| AdminEvent::Removed { id });
                let _ = sender.send(result);
            });
            return Ok(());
        }
        validate_extension_id(id).map_err(|error| error.to_string())?;
        self.config.settings.remove(id);
        self.persist_result()?;
        self.uninstalled.mark(id);
        self.persist_uninstalled()?;
        let id = id.to_owned();
        let (sender, receiver) = mpsc::channel();
        self.admin_rx = Some(receiver);
        spawn_local(async move {
            let result = crate::web::storage::remove_opfs_path(&extension_dir(&id))
                .await
                .map(|()| AdminEvent::Removed { id });
            let _ = sender.send(result);
        });
        Ok(())
    }

    pub(crate) fn set_enabled(&mut self, id: &str, enabled: bool) {
        let entry = self.config.settings.entry(id.to_owned()).or_default();
        entry.enabled = enabled;
        self.persist();
        self.reload();
    }

    fn persist(&self) {
        if let Err(error) = self.persist_result() {
            tracing::warn!(error = %error, "could not save extension config");
        }
    }

    fn persist_result(&self) -> Result<(), String> {
        let text = self.config.to_json()?;
        let storage =
            local_storage().ok_or_else(|| "browser local storage is unavailable".to_string())?;
        storage
            .set_item(CONFIG_KEY, &text)
            .map_err(|error| format!("save extension config: {error:?}"))
    }

    fn persist_uninstalled(&self) -> Result<(), String> {
        let text = self.uninstalled.to_json()?;
        let storage =
            local_storage().ok_or_else(|| "browser local storage is unavailable".to_string())?;
        storage
            .set_item(UNINSTALLED_KEY, &text)
            .map_err(|error| format!("save uninstalled extensions: {error:?}"))
    }
}

type ExtensionIcons = BTreeMap<String, Arc<Vec<u8>>>;

async fn load_packages(
    uninstalled: &UninstalledExtensions,
) -> (
    Vec<WebExtensionPackage>,
    Vec<String>,
    ExtensionIcons,
    Vec<ExtensionInfo>,
    BTreeMap<String, Option<String>>,
) {
    let mut packages = BTreeMap::new();
    let mut errors = Vec::new();
    let mut icons = ExtensionIcons::new();
    let mut failed_infos = Vec::new();
    let mut failed_paths = BTreeMap::new();
    let entries = crate::web::storage::list_opfs_entries(EXTENSIONS_DIR)
        .await
        .unwrap_or_else(|error| {
            errors.push(format!("{EXTENSIONS_DIR}: {error}"));
            Vec::new()
        });
    for (name, kind) in entries {
        match kind {
            OpfsEntryKind::Directory => {
                let path = format!("{EXTENSIONS_DIR}/{name}");
                match load_directory(&path).await {
                    Ok((package, image)) => {
                        insert_package(&mut packages, &mut icons, package, image);
                    }
                    Err(error) => {
                        let message = format!("{path}: {error}");
                        failed_infos.push(failed_extension_info(
                            path.clone(),
                            name.clone(),
                            message.clone(),
                        ));
                        failed_paths.insert(path.clone(), Some(path.clone()));
                        errors.push(message);
                    }
                }
            }
            OpfsEntryKind::File if is_zip_name(&name) => {
                let path = format!("{EXTENSIONS_DIR}/{name}");
                match migrate_zip(&path).await {
                    Ok(Some((package, image))) => {
                        insert_package(&mut packages, &mut icons, package, image);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let message = format!("{path}: {error}");
                        failed_infos.push(failed_extension_info(
                            path.clone(),
                            name.clone(),
                            message.clone(),
                        ));
                        failed_paths.insert(path.clone(), Some(path.clone()));
                        errors.push(message);
                    }
                }
            }
            OpfsEntryKind::File => {}
        }
    }
    let stock_id = "stock:ext-devices-wasm.zip";
    match load_stock_package(uninstalled).await {
        Ok(Some((package, image))) => insert_package(&mut packages, &mut icons, package, image),
        Ok(None) => {}
        Err(error) => {
            failed_infos.push(failed_extension_info(
                stock_id.to_string(),
                stock_package_file_name(),
                error.clone(),
            ));
            failed_paths.insert(stock_id.to_string(), None);
            errors.push(error);
        }
    }
    failed_infos.retain(|info| !uninstalled.contains(&info.id));
    failed_paths.retain(|id, _| !uninstalled.contains(id));
    let packages = packages
        .into_iter()
        .filter(|(id, _)| !uninstalled.contains(id))
        .map(|(_, package)| package)
        .collect();
    icons.retain(|id, _| !uninstalled.contains(id));
    (packages, errors, icons, failed_infos, failed_paths)
}

fn insert_package(
    packages: &mut BTreeMap<String, WebExtensionPackage>,
    icons: &mut ExtensionIcons,
    package: WebExtensionPackage,
    image: Option<Vec<u8>>,
) {
    let id = package.id().to_owned();
    if let Some(image) = image {
        icons.entry(id.clone()).or_insert_with(|| Arc::new(image));
    }
    packages.entry(id).or_insert(package);
}

fn failed_extension_info(id: String, name: String, error: String) -> ExtensionInfo {
    ExtensionInfo {
        id,
        name,
        vendor: "Unknown".into(),
        version: String::new(),
        description: Some("Failed to parse extension manifest.".into()),
        image_path: None,
        capabilities: Vec::new(),
        status: ExtensionStatus::Failed,
        enabled: true,
        device_count: 0,
        targets: Vec::new(),
        installed_hash: None,
        error: Some(error),
    }
}

fn stock_package_file_name() -> String {
    Path::new(STOCK_PACKAGE).file_name().map_or_else(
        || STOCK_PACKAGE.to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

async fn load_stock_package(
    uninstalled: &UninstalledExtensions,
) -> Result<Option<(WebExtensionPackage, Option<Vec<u8>>)>, String> {
    let stock_id = "stock:ext-devices-wasm.zip";
    if uninstalled.contains(stock_id) {
        return Ok(None);
    }
    let Some(base) = site_base_url() else {
        return Ok(None);
    };
    let url = format!("{base}/{STOCK_PACKAGE}");
    let Some(bytes) = crate::web::storage::fetch_bytes(&url).await? else {
        tracing::debug!(url = %url, "stock extension package not found");
        return Ok(None);
    };
    let archive = read_archive(&bytes, None).map_err(|error| format!("{url}: {error}"))?;
    package_with_image(archive)
        .map(Some)
        .map_err(|error| format!("{url}: {error}"))
}

async fn load_directory(path: &str) -> Result<(WebExtensionPackage, Option<Vec<u8>>), String> {
    let files = crate::web::storage::read_opfs_directory_files(path)
        .await?
        .ok_or_else(|| "extension directory is missing".to_string())?;
    let files = files
        .into_iter()
        .map(|(path, bytes)| (PathBuf::from(path), bytes))
        .collect();
    let archive = read_extension_files(files, None).map_err(|error| error.to_string())?;
    package_with_image(archive)
}

async fn migrate_zip(path: &str) -> Result<Option<(WebExtensionPackage, Option<Vec<u8>>)>, String> {
    let Some(bytes) = crate::web::storage::read_opfs_optional(path).await? else {
        return Ok(None);
    };
    let archive = read_archive(&bytes, None).map_err(|error| error.to_string())?;
    let (package, image) = package_with_image(archive.clone())?;
    install_archive(package.id(), &archive).await?;
    if let Err(error) = crate::web::storage::remove_opfs_path(path).await {
        tracing::warn!(path = %path, error = %error, "could not remove migrated extension ZIP");
    }
    Ok(Some((package, image)))
}

fn package_with_image(
    archive: ExtensionArchive,
) -> Result<(WebExtensionPackage, Option<Vec<u8>>), String> {
    let image = archive
        .manifest
        .image
        .as_deref()
        .and_then(|path| archive.files.get(Path::new(path)))
        .cloned();
    let package = WebExtensionPackage::from_archive(archive).map_err(|error| error.to_string())?;
    Ok((package, image))
}

async fn install_archive(id: &str, archive: &ExtensionArchive) -> Result<(), String> {
    validate_extension_id(id).map_err(|error| error.to_string())?;
    let dir = extension_dir(id);
    crate::web::storage::remove_opfs_path(&dir).await?;
    let files: BTreeMap<String, Vec<u8>> = archive
        .files
        .iter()
        .map(|(path, bytes)| (opfs_path(path), bytes.clone()))
        .collect();
    if let Err(error) = crate::web::storage::write_opfs_files(&dir, &files).await {
        let _ = crate::web::storage::remove_opfs_path(&dir).await;
        return Err(error);
    }
    Ok(())
}

async fn fetch_indexes(indexes: Vec<String>) -> IndexFetchResult {
    let mut documents = Vec::new();
    let mut errors = Vec::new();
    for source in indexes {
        match crate::web::storage::fetch_bytes(&source).await {
            Ok(Some(bytes)) if bytes.len() > MAX_INDEX_BYTES => {
                errors.push(format!("{source}: index is too large"));
            }
            Ok(Some(bytes)) => documents.push((source, bytes)),
            Ok(None) => errors.push(format!("{source}: not found")),
            Err(error) => errors.push(format!("{source}: {error}")),
        }
    }
    let mut result = merge_indexes(documents);
    result.errors.splice(0..0, errors);
    result.images = fetch_index_images(&result.entries).await;
    result
}

async fn fetch_index_images(entries: &[ExtensionIndexEntry]) -> BTreeMap<String, Vec<u8>> {
    let mut images = BTreeMap::new();
    for entry in entries {
        let Some(image) = &entry.image else {
            continue;
        };
        match crate::web::storage::fetch_bytes(image).await {
            Ok(Some(bytes)) if bytes.len() <= MAX_ICON_BYTES => {
                images.insert(entry.id.clone(), bytes);
            }
            Ok(Some(_)) => {
                tracing::warn!(extension = %entry.id, image, "extension index icon is too large");
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(extension = %entry.id, image, error = %error, "could not load extension index icon");
            }
        }
    }
    images
}

fn extension_dir(id: &str) -> String {
    format!("{EXTENSIONS_DIR}/{id}")
}

fn is_zip_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
}

fn opfs_path(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

fn load_uninstalled() -> UninstalledExtensions {
    let Some(text) =
        local_storage().and_then(|storage| storage.get_item(UNINSTALLED_KEY).ok().flatten())
    else {
        return UninstalledExtensions::default();
    };
    UninstalledExtensions::from_json(&text).unwrap_or_else(|error| {
        tracing::warn!(error = %error, "ignoring invalid uninstalled extension state");
        UninstalledExtensions::default()
    })
}

fn load_config() -> ExtensionConfig {
    let mut config =
        match local_storage().and_then(|storage| storage.get_item(CONFIG_KEY).ok().flatten()) {
            Some(text) => ExtensionConfig::from_json(&text).unwrap_or_else(|error| {
                tracing::warn!(error = %error, "ignoring invalid extension config");
                ExtensionConfig::default()
            }),
            None => ExtensionConfig::default(),
        };
    if let Some(base) = site_base_url() {
        config.resolve_default_index(&base);
    }
    config
}

/// The site base under which `extensions.json` and the stock package live.
/// This strips the usual `/app/` deployment suffix so those assets resolve
/// from the documentation root rather than the application subdirectory.
fn site_base_url() -> Option<String> {
    let window = web_sys::window()?;
    let location = js_sys::Reflect::get(&window, &JsValue::from_str("location")).ok()?;
    let origin = js_sys::Reflect::get(&location, &JsValue::from_str("origin"))
        .ok()?
        .as_string()?;
    if origin.is_empty() || origin == "null" {
        return None;
    }
    let pathname = js_sys::Reflect::get(&location, &JsValue::from_str("pathname"))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default();
    let path = pathname.trim_end_matches('/');
    let path = path.strip_suffix("/index.html").unwrap_or(path);
    let path = path.strip_suffix("/app").unwrap_or(path);
    let path = path.trim_end_matches('/');
    Some(format!("{origin}{path}"))
}
