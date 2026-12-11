//! Document identity and source-specific navigation. No filesystem fallback for URLs.
use crate::development;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    ffi::OsString,
    path::{Path, PathBuf},
};
use url::{Host, Url};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    File(PathBuf),
    Https(Url),
    Loopback(Url),
}

impl Source {
    pub fn from_argument(argument: &std::ffi::OsStr) -> Result<Self, Box<dyn Error>> {
        if let Some(text) = argument.to_str() {
            json_browser_protocol::validate_navigation_path(text)?;
            if text
                .get(..8)
                .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
            {
                return Self::https(text);
            }
        }
        Ok(Self::File(std::path::absolute(Path::new(argument))?))
    }

    pub fn https(text: &str) -> Result<Self, Box<dyn Error>> {
        json_browser_protocol::validate_navigation_path(text)?;
        let url = Url::parse(text)?;
        validate_https(&url).map_err(|error| -> Box<dyn Error> { error.into() })?;
        Ok(Self::Https(url))
    }

    pub fn label(&self) -> String {
        match self {
            Self::File(path) => path.display().to_string(),
            Self::Https(url) | Self::Loopback(url) => url.to_string(),
        }
    }

    pub fn url(&self) -> Option<&Url> {
        match self {
            Self::Https(url) | Self::Loopback(url) => Some(url),
            Self::File(_) => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) enum Location {
    Demo,
    File(OsString),
    Url(String),
}

impl Location {
    pub(crate) fn current(source: Option<&Source>) -> Self {
        match source {
            None => Self::Demo,
            Some(Source::File(path)) => Self::File(path.as_os_str().into()),
            Some(Source::Https(url) | Source::Loopback(url)) => Self::Url(url.to_string()),
        }
    }

    pub(crate) fn source(
        &self,
        session: &development::Session,
    ) -> Result<Option<Source>, Box<dyn Error>> {
        match self {
            Self::Demo => Ok(None),
            Self::File(path) if Path::new(path).is_absolute() => {
                Ok(Some(Source::from_argument(path)?))
            }
            Self::File(_) => Err("Expected an absolute local document path".into()),
            Self::Url(url) if url.starts_with("http://") => {
                let source = development::starting_source(url)?;
                session.resource(Some(&source)).map_err(|_| "Opening this document requires an active --dev-loopback session for its origin")?;
                Ok(Some(source))
            }
            Self::Url(url) => Ok(Some(Source::https(url)?)),
        }
    }

    pub(crate) fn label(&self) -> String {
        match self {
            Self::Demo => "Embedded demo".into(),
            Self::File(path) => path.to_string_lossy().into_owned(),
            Self::Url(url) => url.clone(),
        }
    }
}

pub fn resolve_navigation(
    source: Option<&Source>,
    destination: &str,
) -> Result<Source, Box<dyn Error>> {
    json_browser_protocol::validate_navigation_path(destination)?;
    if let Some(Source::Loopback(base)) = source {
        if destination
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        {
            return Source::https(destination);
        }
        if destination.contains(':') || destination.contains('\\') {
            return Err(
                "development documents require relative references or public HTTPS navigation"
                    .into(),
            );
        }
        let url = base.join(destination)?;
        if !crate::development::Origin::of(base)?.permits(&url) {
            return Err("destination is outside the authorized loopback origin".into());
        }
        return Ok(Source::Loopback(url));
    }
    if let Some(Source::Https(base)) = source {
        // URL resolution must never reinterpret a native path as a document source.
        if destination.contains('\\')
            || destination.contains(':')
                && !destination
                    .get(..8)
                    .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        {
            return Err("remote documents can navigate only to HTTPS documents".into());
        }
        return Source::https(base.join(destination)?.as_str());
    }
    if destination
        .get(..8)
        .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
    {
        return Source::https(destination);
    }
    let path = Path::new(destination);
    if path.is_absolute() {
        return Ok(Source::File(std::path::absolute(path)?));
    }
    if !cfg!(windows) && destination.contains(':') {
        return Err("navigate: Windows drive paths are unsupported on this platform".into());
    }
    let base = match source {
        Some(Source::File(path)) => path.parent(),
        _ => None,
    }
    .ok_or(
        "navigate: relative paths require a file or HTTPS source; use an absolute destination",
    )?;
    Ok(Source::File(std::path::absolute(base.join(path))?))
}

pub fn validate_https(url: &Url) -> Result<(), String> {
    if url.scheme() != "https"
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err("expected an HTTPS URL without credentials or fragment".into());
    }
    match url.host() {
        Some(Host::Ipv4(ip)) if !public_ip(ip.into()) => {
            Err("non-public network destinations are blocked".into())
        }
        Some(Host::Ipv6(ip)) if !public_ip(ip.into()) => {
            Err("non-public network destinations are blocked".into())
        }
        _ => Ok(()),
    }
}

pub fn public_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !matches!(a, 0 | 10 | 127 | 224..=255)
                && !(a == 100 && (64..=127).contains(&b))
                && !(a == 169 && b == 254)
                && !(a == 172 && (16..=31).contains(&b))
                && !(a == 192 && (b == 168 || b == 0 || b == 2))
                && !(a == 192 && b == 88 && c == 99)
                && !(a == 198 && (b == 18 || b == 19 || b == 51 && c == 100))
                && !(a == 203 && b == 0 && c == 113)
        }
        std::net::IpAddr::V6(ip) => {
            let segments = ip.segments();
            // Allow ordinary global unicast only, excluding special-purpose ranges.
            (segments[0] & 0xe000) == 0x2000
                && !(segments[0] == 0x2001 && segments[1] < 0x0200)
                && !(segments[0] == 0x2001 && segments[1] == 0x0db8)
                && segments[0] != 0x2002
                && !(segments[0] == 0x3fff && segments[1] < 0x1000)
        }
    }
}
