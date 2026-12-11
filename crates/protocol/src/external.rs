use url::Url;

/// The three target forms accepted by a user-activated external link.
pub enum ExternalTarget<'a> {
    Web(Url),
    Mail(&'a str),
    Resource(&'a str),
}

impl<'a> ExternalTarget<'a> {
    pub fn parse(value: &'a str) -> Result<Self, &'static str> {
        if value.is_empty()
            || value.len() > 4096
            || value.trim() != value
            || value.contains(['\\', '"'])
            || value.chars().any(char::is_control)
        {
            return Err("invalid external link");
        }
        if value
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        {
            let url = Url::parse(value).map_err(|_| "invalid HTTPS URL")?;
            if value[8..].starts_with('/')
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err("expected an HTTPS URL without credentials");
            }
            return Ok(Self::Web(url));
        }
        if value
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("mailto:"))
        {
            let (user, domain) = value[7..]
                .split_once('@')
                .ok_or("expected one email address")?;
            if user.is_empty()
                || user.starts_with('-')
                || domain.is_empty()
                || !user
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
                || !domain.split('.').all(|label| {
                    !label.is_empty()
                        && !label.starts_with('-')
                        && !label.ends_with('-')
                        && label
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
            {
                return Err("expected one email address without headers");
            }
            return Ok(Self::Mail(value));
        }
        let extension = value.rsplit_once('.').map(|(_, ext)| ext);
        if !extension
            .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf") || ext.eq_ignore_ascii_case("ics"))
            || value.contains([':', '%', '?', '#', '*', '<', '>', '|'])
            || !value.split('/').all(valid_file_component)
        {
            return Err("expected an HTTPS URL, mailto address or relative PDF/calendar file");
        }
        Ok(Self::Resource(value))
    }
}

fn valid_file_component(part: &str) -> bool {
    if part.is_empty() || part.ends_with(['.', ' ']) {
        return false;
    }
    // Windows interprets device names specially even when they have an extension.
    let stem = part
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "NUL" | "AUX" | "PRN" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    let port = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"));
    !port.is_some_and(|suffix| suffix.chars().count() == 1 && "123456789¹²³".contains(suffix))
}
