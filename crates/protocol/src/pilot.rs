//! Experimental trusted-mount data, separate from ordinary document syntax.
use super::*;
use serde::de::{MapAccess, SeqAccess, Visitor};
use std::collections::BTreeMap;

pub const MAX_BYTES: usize = 16 * 1024;
pub fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
fn require(ok: bool, message: &str) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error(format!("component pilot: {message}")))
    }
}

/// Reject duplicate keys at every depth before conversion to a typed envelope.
pub fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, Error> {
    struct Unique(Value);
    impl<'de> Deserialize<'de> for Unique {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Unique;
                fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.write_str("JSON without duplicate keys")
                }
                fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Unique, E> {
                    Ok(Unique(v.into()))
                }
                fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Unique, E> {
                    Ok(Unique(v.into()))
                }
                fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Unique, E> {
                    Ok(Unique(v.into()))
                }
                fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Unique, E> {
                    Ok(Unique(Value::from(v)))
                }
                fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Unique, E> {
                    Ok(Unique(v.into()))
                }
                fn visit_unit<E: serde::de::Error>(self) -> Result<Unique, E> {
                    Ok(Unique(Value::Null))
                }
                fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Unique, A::Error> {
                    let mut values = Vec::new();
                    while let Some(Unique(v)) = a.next_element()? {
                        values.push(v);
                    }
                    Ok(Unique(Value::Array(values)))
                }
                fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Unique, A::Error> {
                    let mut values = Map::new();
                    while let Some((key, Unique(v))) = a.next_entry::<String, Unique>()? {
                        if values.insert(key, v).is_some() {
                            return Err(serde::de::Error::custom("duplicate JSON key"));
                        }
                    }
                    Ok(Unique(Value::Object(values)))
                }
            }
            d.deserialize_any(V)
        }
    }
    require(text.len() <= MAX_BYTES, "JSON exceeds 16 KiB")?;
    let Unique(value) =
        serde_json::from_str(text).map_err(|e| Error(format!("component pilot JSON: {e}")))?;
    serde_json::from_value(value).map_err(|e| Error(format!("component pilot fields: {e}")))
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Domain {
    String {
        #[serde(rename = "maxBytes")]
        max_bytes: usize,
    },
    Bool,
    U32 {
        min: u32,
        max: u32,
    },
}
impl Domain {
    pub fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::String { max_bytes } => {
                (1..=256).contains(max_bytes)
                    && value
                        .as_str()
                        .is_some_and(|s| s.len() <= *max_bytes && !s.chars().any(char::is_control))
            }
            Self::Bool => value.is_boolean(),
            Self::U32 { min, max } => {
                min < max
                    && value
                        .as_u64()
                        .is_some_and(|n| u64::from(*min) <= n && n <= u64::from(*max))
            }
        }
    }
    fn valid(&self) -> bool {
        match self {
            Self::String { max_bytes } => (1..=256).contains(max_bytes),
            Self::Bool => true,
            Self::U32 { min, max } => min < max,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Input {
    State { state: String },
    Literal { literal: Value },
}
impl Input {
    pub fn value<'a>(&'a self, state: &'a Map<String, Value>) -> Option<&'a Value> {
        match self {
            Self::State { state: key } => state.get(key),
            Self::Literal { literal } => Some(literal),
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Descriptor {
    pub version: u32,
    pub properties: BTreeMap<String, Domain>,
    pub events: BTreeMap<String, String>,
    pub root: Part,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Part {
    Container {
        id: String,
        #[serde(default)]
        style: Style,
        #[serde(default)]
        layout: Layout,
        children: Vec<Part>,
    },
    Text {
        id: String,
        #[serde(default)]
        style: Style,
    },
    Button {
        id: String,
        #[serde(default)]
        style: Style,
        event: String,
        enabled: Option<String>,
    },
    Surface {
        id: String,
        #[serde(default)]
        style: Style,
        width: f64,
        height: f64,
        semantics: Semantics,
    },
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Semantics {
    pub role: String,
    pub label: String,
    pub value: String,
}
impl Part {
    pub fn id(&self) -> &str {
        match self {
            Self::Container { id, .. }
            | Self::Text { id, .. }
            | Self::Button { id, .. }
            | Self::Surface { id, .. } => id,
        }
    }
    pub fn walk<'a>(&'a self, out: &mut Vec<&'a Part>) {
        out.push(self);
        if let Self::Container { children, .. } = self {
            for child in children {
                child.walk(out);
            }
        }
    }
    fn check(
        &self,
        d: &Descriptor,
        ids: &mut HashSet<String>,
        depth: usize,
        surfaces: &mut usize,
    ) -> Result<(), Error> {
        require(
            depth <= 8 && ids.len() < 64 && identifier(self.id()) && ids.insert(self.id().into()),
            "invalid/duplicate ID, depth or node count",
        )?;
        match self {
            Self::Container { children, .. } => {
                for c in children {
                    c.check(d, ids, depth + 1, surfaces)?;
                }
            }
            Self::Button { event, enabled, .. } => {
                require(d.events.contains_key(event), "button event is undeclared")?;
                require(
                    enabled
                        .as_ref()
                        .is_none_or(|p| matches!(d.properties.get(p), Some(Domain::Bool))),
                    "enabled must name a bool property",
                )?;
            }
            Self::Surface {
                width,
                height,
                semantics,
                ..
            } => {
                *surfaces += 1;
                require(
                    *surfaces <= 1
                        && (32.0..=512.0).contains(width)
                        && (32.0..=512.0).contains(height),
                    "surface size/count",
                )?;
                require(
                    semantics.role == "progress"
                        && matches!(
                            d.properties.get(&semantics.label),
                            Some(Domain::String { .. })
                        )
                        && matches!(d.properties.get(&semantics.value), Some(Domain::U32 { .. })),
                    "surface requires declared label and numeric range",
                )?;
            }
            Self::Text { .. } => {}
        }
        Ok(())
    }
}
impl Descriptor {
    pub fn validate(&self) -> Result<(), Error> {
        require(
            self.version == 1 && self.properties.len() <= 8 && self.events.len() <= 4,
            "descriptor version/count",
        )?;
        require(
            self.properties
                .iter()
                .all(|(n, d)| identifier(n) && d.valid())
                && self
                    .events
                    .iter()
                    .all(|(n, p)| identifier(n) && self.properties.contains_key(p)),
            "invalid property/event declaration",
        )?;
        self.root.check(self, &mut HashSet::new(), 1, &mut 0)
    }
    pub fn snapshot(
        &self,
        bindings: &BTreeMap<String, Input>,
        state: &Map<String, Value>,
    ) -> Result<BTreeMap<String, Value>, Error> {
        require(
            bindings.len() == self.properties.len(),
            "property mapping count",
        )?;
        self.properties
            .iter()
            .map(|(name, domain)| {
                let value = bindings
                    .get(name)
                    .and_then(|b| b.value(state))
                    .ok_or_else(|| Error(format!("component pilot: missing property {name}")))?;
                require(
                    domain.accepts(value),
                    &format!("property {name}: wrong type or outside domain"),
                )?;
                Ok((name.clone(), value.clone()))
            })
            .collect()
    }
    pub fn parts(&self) -> Vec<&Part> {
        let mut p = Vec::new();
        self.root.walk(&mut p);
        p
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presentation {
    pub version: u32,
    pub nodes: Vec<Leaf>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Leaf {
    Text { id: String, text: String },
    Surface { id: String, commands: Vec<Value> },
}
impl Leaf {
    pub fn id(&self) -> &str {
        match self {
            Self::Text { id, .. } | Self::Surface { id, .. } => id,
        }
    }
}
impl Presentation {
    pub fn validate(&self, d: &Descriptor) -> Result<(), Error> {
        require(self.version == 1, "presentation version")?;
        let parts = d.parts();
        let leaves: Vec<_> = parts
            .into_iter()
            .filter(|p| !matches!(p, Part::Container { .. }))
            .collect();
        require(self.nodes.len() == leaves.len(), "presentation leaf count")?;
        let mut seen = HashSet::new();
        for leaf in &self.nodes {
            require(seen.insert(leaf.id()), "duplicate presentation target")?;
            let part = leaves
                .iter()
                .find(|p| p.id() == leaf.id())
                .ok_or_else(|| Error("component pilot: unknown presentation target".into()))?;
            match (leaf, part) {
                (Leaf::Text { text, .. }, Part::Text { .. } | Part::Button { .. }) => {
                    let button = matches!(part, Part::Button { .. });
                    require(
                        text.len() <= 512
                            && (!button || !text.is_empty())
                            && text
                                .chars()
                                .all(|c| !c.is_control() || !button && c == '\n'),
                        "invalid leaf text",
                    )?;
                }
                (Leaf::Surface { commands, .. }, Part::Surface { .. }) => {
                    validate_commands(commands)?
                }
                _ => return Err(Error("component pilot: presentation kind mismatch".into())),
            }
        }
        Ok(())
    }
}
fn validate_commands(commands: &[Value]) -> Result<(), Error> {
    require(
        !commands.is_empty() && commands.len() <= 64,
        "drawing command count",
    )?;
    let coordinates = |v: &Value, n| {
        v.as_array().is_some_and(|a| {
            a.len() == n
                && a.iter().all(|v| {
                    v.as_f64()
                        .is_some_and(|n| n.is_finite() && n.abs() <= 2048.0)
                })
        })
    };
    let mut vertices = 0;
    for c in commands {
        let o = c
            .as_object()
            .ok_or_else(|| Error("component pilot: expected drawing command".into()))?;
        require(
            o.get("color").and_then(Value::as_array).is_some_and(|a| {
                a.len() == 3 && a.iter().all(|v| v.as_u64().is_some_and(|n| n <= 255))
            }),
            "drawing RGB",
        )?;
        let valid = match o.get("op").and_then(Value::as_str) {
            Some("rect") => {
                o.len() == 3
                    && coordinates(&c["bounds"], 4)
                    && c["bounds"][0].as_f64() < c["bounds"][2].as_f64()
                    && c["bounds"][1].as_f64() < c["bounds"][3].as_f64()
            }
            Some("circle") => {
                o.len() == 4
                    && coordinates(&c["center"], 2)
                    && c["radius"]
                        .as_f64()
                        .is_some_and(|r| (0.0..=2048.0).contains(&r))
            }
            Some("polygon") => {
                if let Some(p) = c["points"].as_array() {
                    vertices += p.len();
                    o.len() == 3 && p.len() >= 3 && p.iter().all(|v| coordinates(v, 2))
                } else {
                    false
                }
            }
            _ => false,
        };
        require(valid && vertices <= 256, "invalid drawing geometry")?;
    }
    Ok(())
}
