use qnc_dir_browser::{BrowserEntry, BrowserSource, TransportBrowserSession};
use qnc_media_probe::{Binding as MediaBinding, Executor, OwnerConfig, ProbeBackend};
use qnc_source_bindings::{ProbeBinding, RegisteredSource, SourceBinding, TransportBindings};
use qnc_source_reader::{SourceReader, SourceReference};
use qnc_transport_resolver::ResolverConfig;
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub uri: String,
    pub file: Option<PathBuf>,
    pub endpoint: Option<String>,
    pub token_env: Option<String>,
}
impl Binding {
    pub fn resolver(&self) -> Result<ResolverConfig> {
        let p = qnc_contracts::parse_qnc_uri(&self.uri)?;
        let r = ResolverConfig::new(PathBuf::new());
        match (p.environment.as_str(), &self.file, &self.endpoint) {
            ("local" | "lan" | "intranet", Some(file), None)
                if file.is_absolute() && self.token_env.is_none() =>
            {
                Ok(r.with_local_binding(&self.uri, file))
            }
            ("lan", None, Some(url)) => {
                Ok(r.with_lan_authority(p.authority.ok_or("missing authority")?, url))
            }
            ("intranet", None, Some(url)) => {
                Ok(r.with_intranet_authority(p.authority.ok_or("missing authority")?, url))
            }
            _ => Err("invalid owner transport binding".into()),
        }
    }
    pub fn token(&self) -> Result<Option<String>> {
        self.token_env
            .as_ref()
            .map(|name| {
                std::env::var(name).map_err(|_| "transport credential is unavailable".into())
            })
            .transpose()
    }
    pub fn source(&self) -> Result<SourceReader> {
        self.resolver()?;
        if let Some(path) = &self.file {
            Ok(SourceReader::local(&self.uri, path)?)
        } else {
            Ok(SourceReader::remote(
                &self.uri,
                self.endpoint.as_deref().ok_or("source endpoint missing")?,
                self.token()?
                    .as_deref()
                    .ok_or("source credential missing")?,
            )?)
        }
    }
}

impl From<SourceBinding> for Binding {
    fn from(binding: SourceBinding) -> Self {
        Self {
            uri: binding.uri,
            file: binding.file,
            endpoint: binding.endpoint,
            token_env: binding.token_env,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProbeConfig {
    Local {
        executable: PathBuf,
        probe_size_bytes: u64,
        analyze_duration_us: u64,
    },
    Remote {
        binding: Binding,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceConfig {
    pub location: Binding,
    pub name: String,
    pub serial_number: String,
    pub volume_name: String,
    pub scope: qnc_camera_detector::SourceScope,
    pub probe: ProbeConfig,
}
impl SourceConfig {
    pub fn reader(&self) -> Result<SourceReader> {
        if let Some(path) = &self.location.file {
            qnc_dir_browser::verify_local_volume_serial(path, &self.serial_number)?;
        }
        self.location.source()
    }

    /// The bytes of a medium of this source, read only: directly from a local binding, through
    /// the media stream endpoint for a LAN or intranet binding. The caller never sees a path.
    pub fn media_stream(&self, media_uri: &str) -> Result<qnc_media_stream::MediaStream> {
        if let Some(root) = &self.location.file {
            qnc_dir_browser::verify_local_volume_serial(root, &self.serial_number)?;
            let local = qnc_media_stream::LocalSource::new(&self.location.uri, root)?;
            return Ok(qnc_media_stream::MediaStream::local(&local, media_uri)?);
        }
        let resolver = self.location.resolver()?;
        let token = self
            .location
            .token()?
            .ok_or_else(|| qnc_ui_text::text("import.source_credential_missing").to_string())?;
        Ok(qnc_media_stream::MediaStream::remote(&resolver, media_uri, &token)?)
    }

    /// The media stream of a URI as poster bytes, from the source it belongs to.
    fn poster_bytes(&self, media_uri: &str) -> Option<Box<dyn qnc_missing_posters::MediaBytes>> {
        self.media_stream(media_uri)
            .map(|stream| Box::new(stream) as Box<dyn qnc_missing_posters::MediaBytes>)
            .ok()
    }

    pub fn local_media_path(&self, media_uri: &str) -> Result<Option<PathBuf>> {
        let Some(root) = &self.location.file else {
            return Ok(None);
        };
        qnc_dir_browser::verify_local_volume_serial(root, &self.serial_number)?;
        let reference = SourceReference::from_uri(media_uri)?;
        if reference.source_uri() != self.location.uri {
            return Err("media source mismatch".into());
        }
        let root = root.canonicalize()?;
        let path = root.join(reference.relative_path()).canonicalize()?;
        if !path.starts_with(&root) || !path.is_file() {
            return Err("media escapes source binding".into());
        }
        Ok(Some(path))
    }

    /// A probe of media whose files the caller names (the copies the import made in the project,
    /// user 2026-11-12: when the clips are copied, the records are completed from the copy, never
    /// the card). Each medium keeps its own URI, so its record is the card's; only the bytes are
    /// the copy's. The probe of this computer is this source's (a local one).
    pub fn backend_with_files(&self, files: &[(String, PathBuf)]) -> Result<Box<dyn ProbeBackend + Send>> {
        let ProbeConfig::Local { executable, probe_size_bytes, analyze_duration_us } = &self.probe else {
            return Err("a copy in the project is probed on this computer".into());
        };
        let bindings = files.iter().map(|(media_uri, file)| MediaBinding { media_uri: media_uri.clone(), private_file: file.clone() }).collect();
        Ok(Box::new(Executor::new(OwnerConfig {
            executable: executable.clone(),
            bindings,
            timeout_ms: 30_000,
            probe_size_bytes: *probe_size_bytes,
            analyze_duration_us: *analyze_duration_us,
            demuxers: vec!["mov".into(), "mxf".into()],
        })?))
    }

    pub fn backend(&self, media: &[SourceReference]) -> Result<Box<dyn ProbeBackend + Send>> {
        match &self.probe {
            ProbeConfig::Remote { binding } => Ok(Box::new(qnc_media_probe::Client::connect(
                &binding.resolver()?,
                &binding.uri,
                binding
                    .token()?
                    .as_deref()
                    .ok_or("probe credential missing")?,
            )?)),
            ProbeConfig::Local {
                executable,
                probe_size_bytes,
                analyze_duration_us,
            } => {
                let root = self
                    .location
                    .file
                    .as_ref()
                    .ok_or("remote source requires a remote probe binding")?
                    .canonicalize()?;
                let bindings = media
                    .iter()
                    .map(|r| -> Result<MediaBinding> {
                        r.validate()?;
                        if r.source_uri() != self.location.uri {
                            return Err("probe source mismatch".into());
                        }
                        // This is the private storage owner's binding boundary, not a public path.
                        let path = root.join(r.relative_path()).canonicalize()?;
                        if !path.starts_with(&root) || !path.is_file() {
                            return Err("media escapes source binding".into());
                        }
                        Ok(MediaBinding {
                            media_uri: r.uri(),
                            private_file: path,
                        })
                    })
                    .collect::<Result<_>>()?;
                Ok(Box::new(Executor::new(OwnerConfig {
                    executable: executable.clone(),
                    bindings,
                    timeout_ms: 30_000,
                    probe_size_bytes: *probe_size_bytes,
                    analyze_duration_us: *analyze_duration_us,
                    demuxers: vec!["mov".into(), "mxf".into()],
                })?))
            }
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionConfig {
    pub version: String,
    pub catalog: Binding,
    pub sources: Vec<SourceConfig>,
    pub parallelism: usize,
}
impl SelectionConfig {
    /// Readers of the sources this computer can open now (an absent card is left out).
    pub fn source_readers(&self) -> Vec<SourceReader> {
        self.sources.iter().filter_map(|source| source.reader().ok()).collect()
    }

    pub fn load(root: &Path) -> Result<Self> {
        Self::from_transport_bindings(qnc_source_bindings::load(root)?)
    }

    pub fn from_transport_bindings(bindings: TransportBindings) -> Result<Self> {
        let mut config = Self {
            version: bindings.config_version,
            catalog: bindings
                .catalog
                .ok_or("transport catalog binding missing")?
                .into(),
            sources: bindings
                .registered_sources
                .into_iter()
                .map(source_config)
                .collect::<Result<Vec<_>>>()?,
            parallelism: bindings
                .parallelism
                .ok_or("transport parallelism missing")?,
        };
        if config.version != "0.1.0"
            || !(1..=8).contains(&config.parallelism)
            || config.sources.len() > 256
        {
            return Err("invalid Select configuration".into());
        }
        // Media records and the source index live in the project database (v5), never
        // in a database of the computer: this host configuration names none.
        for binding in [&mut config.catalog] {
            binding.resolver()?;
        }
        let mut ids = std::collections::BTreeSet::new();
        for source in &mut config.sources {
            source.location.resolver()?;
            SourceReference::new(&source.location.uri, ".")?;
            if !ids.insert(source.location.uri.clone()) || source.name.trim().is_empty() {
                return Err("invalid registered source".into());
            }
            match &mut source.probe {
                ProbeConfig::Local { .. } => {}
                ProbeConfig::Remote { binding } => {
                    binding.resolver()?;
                }
            }
        }
        Ok(config)
    }
    pub fn browser(&self) -> Result<TransportBrowserSession> {
        // Only the disks attached now are offered: a registered disk that is not attached is
        // not listed (user 2026-10-16), and comes back when it is. Without a list of the
        // attached disks (a system without that adapter) every source is offered.
        let attached = qnc_source_volumes::mounted();
        let offered = |s: &&SourceConfig| {
            attached.is_empty()
                || s.serial_number.trim().is_empty()
                || !s.location.uri.starts_with("qnc://local/")
                || attached.iter().any(|volume| volume.serial_number.eq_ignore_ascii_case(s.serial_number.trim()))
                // A card in a card reader on the network (its folder there, user 2026-11-22).
                || s.location.file.as_ref().is_some_and(|file| on_network(file) && file.is_dir())
        };
        let sources = self
            .sources
            .iter()
            .filter(offered)
            .map(|s| {
                let source = s.clone();
                let mut browser_source = BrowserSource::new(
                    BrowserEntry {
                        name: s.name.clone(),
                        qnc_uri: s.location.uri.clone(),
                        serial_number: s.serial_number.clone(),
                        // QNC-AI (user 2026-11-12): beside the name and serial, the disk's size,
                        // not its label again.
                        volume_name: attached
                            .iter()
                            .find(|volume| volume.serial_number.eq_ignore_ascii_case(s.serial_number.trim()))
                            .and_then(|volume| qnc_source_volumes::describe(&volume.root).size_bytes)
                            .map(qnc_source_bindings::size_label)
                            .unwrap_or_default(),
                    },
                    move || source.reader().map_err(|e| e.to_string()),
                );
                if let Some(path) = &s.location.file {
                    browser_source = browser_source.with_private_local_root(path.clone());
                    // A card of this computer in a card reader on the network is shown under LAN
                    // (user 2026-11-22: it stood under Computer); it stays the same source.
                    if on_network(path) {
                        browser_source = browser_source.on_tab("lan");
                    }
                }
                browser_source
            })
            .collect();
        Ok(TransportBrowserSession::new(sources)?)
    }
}

fn source_config(source: RegisteredSource) -> Result<SourceConfig> {
    let probe = match source.probe.ok_or("source probe missing")? {
        ProbeBinding::Local {
            executable,
            probe_size_bytes,
            analyze_duration_us,
        } => ProbeConfig::Local {
            executable,
            probe_size_bytes,
            analyze_duration_us,
        },
        ProbeBinding::Remote { binding } => ProbeConfig::Remote {
            binding: binding.into(),
        },
    };
    // A volume is checked by its serial; Incoming, a reader's folder and a base have none to check
    // (`qnc-source-identity`, audit 2026-11-29 B-K2 and C-V8: one such source failed all of them).
    let serial_number = qnc_source_identity::checked_serial(&source.location.uri, source.serial_number.as_deref())?;
    Ok(SourceConfig {
        location: source.location.into(),
        name: required(source.name, "source name missing")?,
        serial_number,
        volume_name: source.volume_name.unwrap_or_default(),
        scope: source_scope(required(source.scope, "source scope missing")?.as_str())?,
        probe,
    })
}

fn required(value: Option<String>, message: &'static str) -> Result<String> {
    value.ok_or_else(|| message.into())
}

fn source_scope(value: &str) -> Result<qnc_camera_detector::SourceScope> {
    match value {
        "card_relative" => Ok(qnc_camera_detector::SourceScope::CardRelative),
        "recording_relative" => Ok(qnc_camera_detector::SourceScope::RecordingRelative),
        "reel_relative" => Ok(qnc_camera_detector::SourceScope::ReelRelative),
        _ => Err("invalid source scope".into()),
    }
}

/// The bytes of a media URI through the transport of the source it belongs to, for the poster
/// block (a medium on LAN/Intranet; user 2026-11-10).
pub fn stream_of(sources: &[SourceConfig], media_uri: &str) -> Option<Box<dyn qnc_missing_posters::MediaBytes>> {
    let reference = SourceReference::from_uri(media_uri).ok()?;
    sources
        .iter()
        .find(|source| source.location.uri == reference.source_uri())?
        .poster_bytes(media_uri)
}

/// Whether a folder is on another computer of the network (`\\host\share`, `\\?\UNC\host\share`);
/// a long path of this computer (`\\?\C:\...`) is not.
fn on_network(path: &Path) -> bool {
    let text = path.to_string_lossy();
    text.starts_with(r"\\?\UNC\") || (text.starts_with(r"\\") && !text.starts_with(r"\\?\") && !text.starts_with(r"\\.\"))
}

#[cfg(test)]
mod network_tests {
    #[test]
    fn a_share_is_on_the_network_a_long_path_of_this_computer_is_not() {
        let on = |text: &str| super::on_network(std::path::Path::new(text));
        assert!(on(r"\\192.168.100.28\kartice\0473-9A66"));
        assert!(on(r"\\?\UNC\192.168.100.28\kartice"));
        assert!(!on(r"\\?\C:\Users\Public\QNC-IngestBase\base"));
        assert!(!on(r"C:\Users\Public"));
    }
}
