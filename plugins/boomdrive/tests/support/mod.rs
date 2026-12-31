//! A release held back, as each test of the plugin makes one: `acme/app` on
//! timber's `stable`, whose head is 0.98.0, where timber could not read
//! whether a version since the pin holds a breaking change.

#![allow(dead_code)]

use std::collections::BTreeMap;

use headwater_core::breaking_changes::hold_back;
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::drive::RepositoryReport;
use headwater_core::report::{AdvisoryAnswered, Answered};
use headwater_core::seams::{Advisories, Advisory, Listed, Listing, NotesAnswer, UnreadVersion};
use headwater_core::{derive, Identity, Options, Reading, RepositoryState, RunAccount, TagScheme};

/// The run's time, and a day before it.
pub const NOW: &str = "2026-12-09T09:00:00Z";
pub const DAY_AGO: &str = "2026-12-08T09:00:00Z";

/// Why timber could not read the version.
pub const NO_CHECKOUT: &str = "no command run in a checkout of it on this host has named it";

/// app as a flake pins it at `pin`, claimed at `flake.nix:42`.
pub fn flake(pin: &str) -> Declaration {
    Declaration {
        description: "nix-flake".into(),
        location: "flake.lock#/nodes/app".into(),
        says: format!("github:acme/app/v{pin}"),
        pin: Pin::Known(pin.into()),
        label: Some("app".into()),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec!["flake.nix:42".into()],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    }
}

/// app as a workflow pins its action at `pin`.
pub fn workflow(pin: &str) -> Declaration {
    Declaration {
        description: headwater_core::actions::PROFILE.into(),
        location: ".github/workflows/ci.yml:12".into(),
        says: format!("acme/app@v{pin}"),
        label: Some("acme/app".into()),
        claims: vec![],
        ..flake(pin)
    }
}

/// One repository whose app is held back.
pub struct Repo {
    pub repository: &'static str,
    /// The channel's head, 0.98.0 unless a test says otherwise.
    pub version: &'static str,
    pub declarations: Vec<Declaration>,
    /// When a run of the drive first could not read a version.
    pub first_unread_at: &'static str,
    pub unread: Vec<UnreadVersion>,
    /// What an advisory lookup answered of each pin, none where none knows
    /// the package; it names no release.
    pub advised: Option<Advisories>,
    pub notes: NotesAnswer,
}

impl Repo {
    pub fn new(
        repository: &'static str,
        declarations: Vec<Declaration>,
        first_unread_at: &'static str,
    ) -> Repo {
        Repo {
            repository,
            version: "0.98.0",
            declarations,
            first_unread_at,
            unread: vec![UnreadVersion {
                version: "0.98.0".into(),
                reason: NO_CHECKOUT.into(),
            }],
            advised: None,
            notes: NotesAnswer::Text("- a fix\n".into()),
        }
    }

    /// Its report at [`NOW`]: app held back where `unread` names a version,
    /// and offered as any other release where it names none.
    pub fn report(self) -> RepositoryReport {
        let identity = Identity::github("acme", "app");
        let advised: Vec<AdvisoryAnswered> = self
            .declarations
            .iter()
            .filter_map(|d| d.pin.version())
            .zip(self.advised.iter().cycle())
            .map(|(pin, answer)| AdvisoryAnswered {
                lookup: "advisories".into(),
                version: pin.into(),
                answer: answer.clone(),
            })
            .collect();
        let listed = Listed {
            tag: format!("v{}", self.version),
            version: self.version.into(),
            date: Some("2026-12-08T08:00:00Z".into()),
            link: format!("https://github.com/acme/app/releases/tag/v{}", self.version),
            prerelease: Some(false),
            withdrawn: false,
            notes: Some(("timber".into(), self.notes)),
            upstream_facts: BTreeMap::new(),
            breaking: vec![],
            breaking_unread: self.unread,
        };
        let reading = Reading {
            state: RepositoryState {
                path: "/work/app".into(),
                commit: None,
                changes: false,
            },
            deps: Deps {
                dependencies: vec![Dependency {
                    identity: identity.clone(),
                    declarations: self.declarations,
                }],
                unread: vec![],
            },
            config: Config::default(),
            descriptions: vec!["nix-flake".into()],
        };
        let mut answers = BTreeMap::from([(
            identity.clone(),
            vec![Answered {
                lookup: "timber".into(),
                notes_lookup: Some("timber".into()),
                listing: Listing::Listed(vec![listed]),
                asked_at: NOW.into(),
                held: None,
            }],
        )]);
        let release_advisories = BTreeMap::from([(
            identity.clone(),
            vec![AdvisoryAnswered {
                lookup: "advisories".into(),
                version: self.version.into(),
                answer: Advisories::Read(vec![]),
            }],
        )]);
        let mut held_back = hold_back(&reading, &mut answers);
        for withheld in held_back.values_mut() {
            withheld.first_unread_at = self.first_unread_at.into();
        }
        let advisories = match advised.is_empty() {
            true => BTreeMap::new(),
            false => BTreeMap::from([(identity, advised)]),
        };
        RepositoryReport {
            repository: self.repository.into(),
            report: derive(
                &reading,
                &answers,
                &advisories,
                &RunAccount {
                    held_back,
                    release_advisories,
                    ..RunAccount::default()
                },
                &Options {
                    notes_bytes: None,
                    asked_at: NOW.into(),
                    headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
                    disregard_acknowledgements: false,
                },
            ),
        }
    }
}

/// An advisory that names app's pin and not its newer release.
pub fn advisory() -> Advisory {
    Advisory {
        id: "GHSA-35jh-r3h4-6jhm".into(),
        aliases: vec![],
        summary: None,
        severity: vec![],
        database_severity: None,
        withdrawn: None,
        link: "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm".into(),
    }
}
