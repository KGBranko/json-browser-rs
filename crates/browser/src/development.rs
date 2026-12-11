//! Launch-only loopback authority, independent of document/history identity.
use crate::source::{Source, validate_https};
use url::{Host, Url};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin(url::Origin);

impl Origin {
    pub fn of(url: &Url) -> Result<Self, String> {
        if url.scheme() != "http"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url.port_or_known_default() == Some(0)
            || !matches!(url.host(), Some(Host::Ipv4(ip)) if ip.is_loopback())
                && !matches!(url.host(), Some(Host::Ipv6(ip)) if ip.is_loopback())
        {
            return Err("development mode requires HTTP with a literal loopback address, a nonzero port, and no credentials or fragment".into());
        }
        Ok(Self(url.origin()))
    }

    pub fn permits(&self, url: &Url) -> bool {
        Self::of(url).is_ok() && self.0 == url.origin()
    }

    pub fn label(&self) -> String {
        self.0.ascii_serialization()
    }
}

pub fn starting_source(text: &str) -> Result<Source, String> {
    if text.len() > 4096
        || text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err("development URL exceeds 4096 bytes or contains control characters".into());
    }
    let url = Url::parse(text).map_err(|e| e.to_string())?;
    Origin::of(&url)?;
    // URL parsing accepts numeric shorthand, hex IPs and backslashes. The launch
    // contract deliberately requires the literal spelling shown to the user.
    let authority = text
        .split_once("://")
        .map(|(_, rest)| rest.split(['/', '?', '#']).next().unwrap_or(""));
    let host = url.host_str().unwrap();
    let port = url.port_or_known_default().unwrap();
    if text.contains('\\')
        || !matches!(authority, Some(value) if value == host || value == format!("{host}:{port}"))
    {
        return Err("use a literal loopback URL such as http://127.0.0.1:8080/app.json".into());
    }
    Ok(Source::Loopback(url))
}

#[derive(Clone, Debug, Default)]
pub enum Policy {
    #[default]
    Public,
    Loopback(Origin),
}

impl Policy {
    pub fn validate(&self, url: &Url) -> Result<(), String> {
        match self {
            Self::Public => validate_https(url),
            Self::Loopback(origin) if origin.permits(url) => Ok(()),
            Self::Loopback(_) => Err("request is outside the authorized loopback origin".into()),
        }
    }
}

#[derive(Default)]
pub enum Session {
    #[default]
    Off,
    Launch(Source),
    Loading {
        id: u64,
        origin: Origin,
    },
    Active(Origin),
}

impl Session {
    pub fn argument(
        &self,
        argument: &std::ffi::OsStr,
    ) -> Result<Source, Box<dyn std::error::Error>> {
        if matches!(self, Self::Active(_))
            && let Some(text) = argument.to_str().filter(|text| {
                text.get(..7)
                    .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
            })
        {
            return Ok(starting_source(text)?);
        }
        Source::from_argument(argument)
    }

    pub fn document(&mut self, id: u64, source: Option<&Source>) -> Result<Policy, String> {
        let launch = if matches!(self, Self::Launch(_)) {
            Some(std::mem::take(self))
        } else {
            None
        };
        if let Some(Source::Loopback(url)) = source {
            if let Self::Active(origin) = self
                && origin.permits(url)
            {
                return Ok(Policy::Loopback(origin.clone()));
            }
            if matches!(launch, Some(Self::Launch(ref starting)) if Some(starting) == source) {
                let origin = Origin::of(url)?;
                *self = Self::Loading {
                    id,
                    origin: origin.clone(),
                };
                return Ok(Policy::Loopback(origin));
            }
            return Err("loopback development authority is unavailable; explicitly relaunch with --dev-loopback URL".into());
        }
        Ok(Policy::Public)
    }

    pub fn resource(&self, source: Option<&Source>) -> Result<Policy, String> {
        match source {
            Some(Source::Loopback(url)) => match self {
                Self::Active(origin) if origin.permits(url) => Ok(Policy::Loopback(origin.clone())),
                _ => Err("loopback resources require an active development session".into()),
            },
            _ => Ok(Policy::Public),
        }
    }

    pub fn cancel_pending(&mut self) {
        if matches!(self, Self::Loading { .. }) {
            *self = Self::Off;
        }
    }

    pub fn commit(&mut self, id: u64, source: Option<&Source>) {
        let origin = match (&*self, source) {
            (
                Self::Loading {
                    id: pending,
                    origin,
                },
                Some(Source::Loopback(url)),
            ) if *pending == id && origin.permits(url) => Some(origin.clone()),
            (Self::Active(origin), Some(Source::Loopback(url))) if origin.permits(url) => {
                Some(origin.clone())
            }
            _ => None,
        };
        *self = origin.map_or(Self::Off, Self::Active);
    }

    pub fn status(&self) -> String {
        match self {
            Self::Active(origin) => format!("Development mode: {}", origin.label()),
            _ => String::new(),
        }
    }
}
