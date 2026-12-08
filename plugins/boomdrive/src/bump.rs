//! The bump, `headwater bump <params>`: the one script of the kind
//! `headwater/bump`. It reads the releases a launch's parameters name,
//! spells each dependency's move from the place's checkout, runs it there,
//! commits each dependency that reached its release, and says by its exit
//! whether the place may land with no agent
//! (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
//!
//! It runs no text the parameters carry: their `move` is read as nothing,
//! and a version holds only characters a shell reads as text, so each
//! move it runs is headwater's own words
//! (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

use std::fmt;

use headwater_core::Identity;
use serde_json::Value;

/// What the notes of the releases since a dependency's pin say a host
/// does by hand: nothing, unknown, or each step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Steps {
    /// No release since the pin names a step by hand.
    None,
    /// The notes of a release since the pin could not be read, or the
    /// capture said nothing of them.
    Unread,
    /// Each step by hand that a release since the pin names.
    Named(Vec<String>),
}

/// One release a launch names: its dependency, its version and the steps
/// by hand since the pin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub identity: Identity,
    pub version: String,
    pub steps: Steps,
}

/// The releases of a launch's parameters, in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub releases: Vec<Release>,
}

/// Parameters out of their form: the field, by its place in the list, and
/// why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub field: String,
    pub why: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.why)
    }
}

fn refuse(field: impl Into<String>, why: impl Into<String>) -> Refusal {
    Refusal {
        field: field.into(),
        why: why.into(),
    }
}

/// Whether a version's character is one a shell reads as text alone.
fn version_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | '_' | '~')
}

impl Params {
    /// The parameters `text` spells: a JSON list of at least one fact
    /// object per release, each naming its `identity` and `version`, and
    /// its `host-steps` where the capture gives them. Every other fact is
    /// read as nothing.
    pub fn read(text: &str) -> Result<Params, Refusal> {
        let json: Value =
            serde_json::from_str(text).map_err(|e| refuse("params", format!("not JSON: {e}")))?;
        let Value::Array(list) = json else {
            return Err(refuse(
                "params",
                "not a list of fact objects, one for each release",
            ));
        };
        if list.is_empty() {
            return Err(refuse("params", "a list of no releases"));
        }
        let releases = list
            .iter()
            .enumerate()
            .map(|(n, given)| release(n, given))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Params { releases })
    }
}

fn release(n: usize, given: &Value) -> Result<Release, Refusal> {
    let at = format!("params[{n}]");
    let Value::Object(facts) = given else {
        return Err(refuse(&at, "not a fact object"));
    };
    let text = |name: &str| -> Result<&str, Refusal> {
        match facts.get(name) {
            None => Err(refuse(format!("{at}.{name}"), "absent")),
            Some(Value::String(text)) => Ok(text),
            Some(_) => Err(refuse(format!("{at}.{name}"), "not text")),
        }
    };
    let identity = text("identity")?;
    let identity = Identity::parse(identity).ok_or_else(|| {
        refuse(
            format!("{at}.identity"),
            format!("{identity} is no Package URL headwater reads"),
        )
    })?;
    let version = text("version")?;
    if version.is_empty() {
        return Err(refuse(format!("{at}.version"), "empty"));
    }
    if let Some(c) = version.chars().find(|c| !version_char(*c)) {
        return Err(refuse(
            format!("{at}.version"),
            format!(
                "{version} holds {c:?}, and a version holds only ASCII letters, digits and . + - _ ~"
            ),
        ));
    }
    let steps = steps(&format!("{at}.host-steps"), facts.get("host-steps"))?;
    Ok(Release {
        identity,
        version: version.to_string(),
        steps,
    })
}

/// `host-steps` as a capture states it: `none`, `unread`, one step, or a
/// list of steps. weir spells a fact of one value as the value, so one
/// step comes as its text; an absent fact is notes unread.
fn steps(field: &str, given: Option<&Value>) -> Result<Steps, Refusal> {
    match given {
        None => Ok(Steps::Unread),
        Some(Value::String(text)) => Ok(match text.as_str() {
            "none" => Steps::None,
            "unread" => Steps::Unread,
            step => Steps::Named(vec![step.to_string()]),
        }),
        Some(Value::Array(list)) if list.is_empty() => Err(refuse(
            field,
            "a list of no steps, where none says there is none",
        )),
        Some(Value::Array(list)) => list
            .iter()
            .enumerate()
            .map(|(n, step)| match step {
                Value::String(step) => Ok(step.clone()),
                _ => Err(refuse(format!("{field}[{n}]"), "not text")),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Steps::Named),
        Some(_) => Err(refuse(
            field,
            "neither none, unread, a step nor a list of steps",
        )),
    }
}
