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

use headwater_core::{describe_move, Dependency, Identity, Order, Pin, Reading, Rules, TagScheme};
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

/// What the bump does for one dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Run each move, in order, in the checkout.
    Move(Vec<String>),
    /// Nothing: the checkout pins the release or newer.
    Met,
    /// Nothing, and why the bump cannot move it.
    Cannot(String),
}

/// One dependency the bump takes: its identity and name, its pin in the
/// checkout where known, the release it moves to, that release's steps by
/// hand, and what it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub identity: Identity,
    pub name: String,
    pub pin: Option<String>,
    pub version: String,
    pub steps: Steps,
    pub verdict: Verdict,
}

/// Each dependency the parameters name, once, in the order of its first
/// release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub planned: Vec<Planned>,
}

/// The plan of `params` over the checkout `reading` gives, with no process
/// and no file read. Each dependency moves to the newest of its releases
/// by its version rules, the later in the list of two they cannot order,
/// and its moves are spelled from the checkout's declarations, as its
/// capture spelled them.
pub fn plan(params: &Params, reading: &Reading) -> Plan {
    let mut identities: Vec<&Identity> = Vec::new();
    for release in &params.releases {
        if !identities.contains(&&release.identity) {
            identities.push(&release.identity);
        }
    }
    let planned = identities
        .into_iter()
        .map(|identity| {
            let dependency = reading
                .deps
                .dependencies
                .iter()
                .find(|d| &d.identity == identity);
            let rules = dependency.map_or_else(
                || Rules::of(identity, &TagScheme::default()),
                Dependency::rules,
            );
            let release = params
                .releases
                .iter()
                .filter(|r| &r.identity == identity)
                .reduce(
                    |held, next| match rules.order(&next.version, &held.version) {
                        Order::Older => held,
                        Order::Newer | Order::Same | Order::Undecided => next,
                    },
                )
                .expect("each identity is listed from a release of it");
            planned(identity, dependency, release)
        })
        .collect();
    Plan { planned }
}

fn planned(identity: &Identity, dependency: Option<&Dependency>, release: &Release) -> Planned {
    let name = dependency
        .and_then(|d| d.labels().into_iter().next())
        .unwrap_or_else(|| identity.name().to_string());
    let pin = dependency.map(Dependency::pin);
    let verdict = match (dependency, &pin) {
        (None, _) | (_, None) => Verdict::Cannot("declared nowhere in the checkout".to_string()),
        (_, Some(Pin::Unknown(why))) => Verdict::Cannot(format!("its pin is unknown: {why}")),
        (Some(dependency), Some(Pin::Known(pin))) => verdict(dependency, pin, &release.version),
    };
    Planned {
        identity: identity.clone(),
        name,
        pin: pin.and_then(|p| p.version().map(str::to_string)),
        version: release.version.clone(),
        steps: release.steps.clone(),
        verdict,
    }
}

fn verdict(dependency: &Dependency, pin: &str, version: &str) -> Verdict {
    let rules = dependency.rules();
    match rules.order(version, pin) {
        Order::Older | Order::Same => return Verdict::Met,
        Order::Undecided => {
            return Verdict::Cannot(format!("not ordered against its pin {pin}"));
        }
        Order::Newer => {}
    }
    let mut moves: Vec<String> = Vec::new();
    for declaration in &dependency.declarations {
        let inside = declaration
            .range
            .as_ref()
            .and_then(|range| rules.inside(&declaration.description, range, version));
        match describe_move(&dependency.identity, declaration, version, inside) {
            None => {
                return Verdict::Cannot(format!(
                    "its declaration {} spells no move",
                    declaration.location
                ))
            }
            Some(spelled) if !moves.contains(&spelled) => moves.push(spelled),
            Some(_) => {}
        }
    }
    Verdict::Move(moves)
}

/// How the bump ended for one dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// Moved from its pin to its release by these moves, and committed.
    Moved(Vec<String>),
    /// The checkout pins its release or newer.
    Met,
    /// Not moved, and why.
    NotMoved(String),
}

/// One planned dependency and how the bump ended for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub planned: Planned,
    pub end: End,
}

/// The end of a bump: refused with its words, running nothing, or each
/// planned dependency's outcome, in the plan's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    Refused(String),
    Ran(Vec<Outcome>),
}

impl Ended {
    fn outcomes(&self) -> &[Outcome] {
        match self {
            Ended::Refused(_) => &[],
            Ended::Ran(outcomes) => outcomes,
        }
    }

    fn moved(&self) -> impl Iterator<Item = &Outcome> {
        self.outcomes()
            .iter()
            .filter(|o| matches!(o.end, End::Moved(_)))
    }

    /// The bump's report: a line for each dependency, then each step by
    /// hand of each moved one and each whose notes are unread, then the
    /// count.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Ended::Refused(words) = self {
            lines.push(format!("refused {words}"));
        }
        for Outcome { planned, end } in self.outcomes() {
            let Planned {
                identity,
                pin,
                version,
                ..
            } = planned;
            let pin = pin.as_deref().unwrap_or("unknown");
            lines.push(match end {
                End::Moved(moves) => {
                    format!(
                        "moved {identity} from {pin} to {version}: {}",
                        moves.join("; ")
                    )
                }
                End::Met => format!("met {identity}: the checkout pins {pin}"),
                End::NotMoved(why) => format!("not moved {identity} {version}: {why}"),
            });
        }
        for Outcome { planned, .. } in self.moved() {
            if let Steps::Named(steps) = &planned.steps {
                for step in steps {
                    lines.push(format!(
                        "step by hand for {} {}: {step}",
                        planned.identity, planned.version
                    ));
                }
            }
        }
        for Outcome { planned, .. } in self.moved() {
            if planned.steps == Steps::Unread {
                lines.push(format!(
                    "notes unread for {} {}: a release since the pin may name a step by hand",
                    planned.identity, planned.version
                ));
            }
        }
        let count = |f: fn(&End) -> bool| self.outcomes().iter().filter(|o| f(&o.end)).count();
        lines.push(format!(
            "headwater bump: {} moved, {} met, {} not moved, {} with a step by hand",
            count(|e| matches!(e, End::Moved(_))),
            count(|e| matches!(e, End::Met)),
            count(|e| matches!(e, End::NotMoved(_))),
            self.moved()
                .filter(|o| o.planned.steps != Steps::None)
                .count(),
        ));
        lines
    }

    /// The bump's exit: 2 refused; else 1 where a dependency was not
    /// moved; else 3 where a moved one's steps are not none; else 4 where
    /// none moved, every one met; else 0.
    pub fn exit(&self) -> u8 {
        if matches!(self, Ended::Refused(_)) {
            return 2;
        }
        let outcomes = self.outcomes();
        if outcomes.iter().any(|o| matches!(o.end, End::NotMoved(_))) {
            1
        } else if self.moved().any(|o| o.planned.steps != Steps::None) {
            3
        } else if self.moved().next().is_none() {
            4
        } else {
            0
        }
    }
}
