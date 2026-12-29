//! `DriveStore`, the profile of the core's `Store` seam that keeps each
//! repository's held state in headwater's store for the drive. A command
//! opens the store for one read or one write and shuts it, each on a
//! runtime of its own, so no command holds the store while a lookup
//! answers (a-headwater-command-opens-its-store-only-to-read-or-write-it).
//! An opening that finds the store held by another process tries again
//! for up to the family's limit, and then says another process holds it.
//! A write to a store with a backend waits, within its own bound, for its
//! event to reach the cloud before it shuts the store; an event still
//! waiting stays on the host's copy, and a read never waits for the cloud.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use headwater_core::held::{
    Acknowledgement, Failure, FoundRelease, Held, HeldAnswer, NewestScan, Recorded, UnreadRun,
    UnreadVersions,
};
use headwater_core::store::{Place, Store, Version, WriteError};
use livestore_schema::EventInput;
use serde_json::{Map, Value};
use tokio::runtime::Runtime;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::tasks::Tasks;

use crate::events::{self, Event};
use crate::open::{self, json_of, Accounts, Build};

/// How long a write to a store with a backend waits for none of its events
/// to wait on the cloud before it shuts the store.
pub const PUSH_FOR: Duration = Duration::from_secs(30);

/// How often an opening of a held store, and a write's wait for its push,
/// look again.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// The store's profile of the seam: the drive's store in headwater's state
/// folder, synced through the account whose `host.toml` names the drive
/// and lists the store.
#[derive(Clone)]
pub struct DriveStore {
    /// headwater's state folder, or why it is unknown.
    state: Result<PathBuf, String>,
    drive: DriveId,
    /// This binary's build, which the store's tables are named by.
    build: Build,
    accounts: Option<Accounts>,
    /// How long an opening tries again while another process holds the
    /// store.
    held_for: Duration,
    /// How long a write waits for its push.
    push_for: Duration,
}

impl DriveStore {
    /// The store of `drive` in the state folder `state`, or none where it is
    /// unknown, its tables filled by the build `build`, synced where an
    /// account of `accounts` names the drive and lists its store.
    pub fn new(
        state: Option<PathBuf>,
        drive: DriveId,
        build: Build,
        accounts: Option<Accounts>,
    ) -> DriveStore {
        DriveStore {
            state: state.ok_or_else(|| {
                "headwater's state folder is unknown: neither XDG_STATE_HOME nor HOME names a folder"
                    .to_string()
            }),
            drive,
            build,
            accounts,
            held_for: weir_bounded::TRY_FOR,
            push_for: PUSH_FOR,
        }
    }

    /// The store of `drive` on this host: in headwater's state folder,
    /// `$XDG_STATE_HOME/headwater`, else `~/.local/state/headwater`, synced
    /// through flume's accounts, `$XDG_CONFIG_HOME/flume/accounts`, else
    /// `~/.config/flume/accounts`, its tables filled by the build `build`.
    pub fn of_host(drive: DriveId, build: Build) -> DriveStore {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let (home, state, config) = (var("HOME"), var("XDG_STATE_HOME"), var("XDG_CONFIG_HOME"));
        DriveStore::new(
            open::state_folder(state.as_deref(), home.as_deref()),
            drive,
            build,
            open::accounts_folder(config.as_deref(), home.as_deref())
                .map(|folder| Accounts::at(&folder)),
        )
    }

    /// The same store, whose opening tries again for `held_for` while
    /// another process holds it, and whose write waits `push_for` for its
    /// push.
    pub fn waiting(self, held_for: Duration, push_for: Duration) -> DriveStore {
        DriveStore {
            held_for,
            push_for,
            ..self
        }
    }

    /// The store's id, `headwater_<drive>`.
    pub fn id(&self) -> String {
        open::store_id(&self.drive)
    }

    /// `act` run on the store opened on a runtime of its own, which is shut
    /// once `act` returns; why where it does not open.
    fn with_store<T>(&self, act: impl FnOnce(&OpenStore, &Runtime) -> T) -> Result<T, String> {
        let state = self.state.clone()?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("no runtime could be made for {}: {error}", self.id()))?;
        let tasks = Tasks::new();
        let attached = self
            .accounts
            .as_ref()
            .and_then(|accounts| accounts.attached(&self.drive, &state, &tasks));
        let started = Instant::now();
        let opened = loop {
            let tried = runtime.block_on(open::open(
                &state,
                &self.drive,
                self.build.clone(),
                attached.clone(),
                tasks.tracker(),
                tasks.token().child_token(),
            ));
            match tried {
                Err(OpenError::Held(_) | OpenError::LiveStoreHeld { .. })
                    if started.elapsed() < self.held_for =>
                {
                    std::thread::sleep(LOOKS_EVERY);
                }
                Err(OpenError::Held(_) | OpenError::LiveStoreHeld { .. }) => {
                    break Err(format!(
                        "another process holds {}, after {} seconds",
                        self.id(),
                        self.held_for.as_secs()
                    ))
                }
                Err(error) => break Err(error.to_string()),
                Ok(store) => break Ok(store),
            }
        };
        let answer = opened.map(|store| {
            let answer = act(&store, &runtime);
            // A lock still held at the end is released with the folder's
            // own lock all the same, and the act's answer stands.
            let _ = runtime.block_on(store.shut());
            answer
        });
        // Each read of the host's key ends here too, its process gone and its
        // record out of `children/`, before the runtime it runs on drops.
        tasks.token().cancel();
        tasks.tracker().close();
        runtime.block_on(tasks.tracker().wait());
        answer
    }

    /// Waits up to `push_for` for none of the store's events to wait on the
    /// cloud, where the store has a backend.
    fn wait_for_push(&self, store: &OpenStore, runtime: &Runtime) {
        let started = Instant::now();
        while waiting(store) > 0 && started.elapsed() < self.push_for {
            runtime.block_on(async { tokio::time::sleep(LOOKS_EVERY).await });
        }
    }
}

/// How many of the store's events wait on the cloud: none with no backend.
fn waiting(store: &OpenStore) -> usize {
    match store.health() {
        SyncHealth::NoBackend => 0,
        SyncHealth::Cloud(sync) => sync.waiting,
    }
}

/// `text` as an SQL string literal.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// The rows of `table` of `repository`, in `order`.
fn rows(
    store: &OpenStore,
    table: &str,
    repository: &str,
    order: &str,
) -> Result<Vec<Map<String, Value>>, String> {
    let of = format!("repository = {}", quoted(repository));
    rows_where(store, table, &of, order)
}

/// The rows of `table` that the SQL condition `holds` of, in `order`.
fn rows_where(
    store: &OpenStore,
    table: &str,
    holds: &str,
    order: &str,
) -> Result<Vec<Map<String, Value>>, String> {
    let leader = store
        .leader()
        .ok_or_else(|| format!("{} is shut", store.id()))?;
    leader
        .query(&format!(
            "select * from \"{table}\" where {holds} order by {order}"
        ))
        .map_err(|error| format!("{} does not read its {table}: {error}", store.id()))
}

/// A text column of a row.
fn text_of(row: &Map<String, Value>, column: &str) -> Option<String> {
    row.get(column).and_then(Value::as_str).map(str::to_string)
}

/// The version of `repository`'s held state: the count of its events.
fn version(store: &OpenStore, repository: &str) -> Result<Version, String> {
    let rows = rows(store, "repositories", repository, "repository")?;
    let events = rows
        .first()
        .and_then(|row| row.get("events"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    Ok(Version(events))
}

/// Why a row of `table` does not read.
fn row_unread(store: &OpenStore, table: &str, why: &str) -> String {
    format!(
        "{} holds a row of {table} that does not read: {why}",
        store.id()
    )
}

/// The answer that a row of `answers` keeps.
fn answer_of(store: &OpenStore, row: &Map<String, Value>) -> Result<HeldAnswer, String> {
    let releases: Vec<FoundRelease> = serde_json::from_value(json_of(&row["releases"]))
        .map_err(|error| row_unread(store, "answers", &error.to_string()))?;
    Ok(HeldAnswer {
        asked_at: text_of(row, "asked_at").unwrap_or_default(),
        pin: text_of(row, "pin"),
        notes_lookup: text_of(row, "notes_lookup"),
        releases: releases.iter().map(FoundRelease::listed).collect(),
    })
}

/// The versions of `identity` that `lookup` could not read, as the store's
/// tables keep them, over every repository.
fn unread_versions(
    store: &OpenStore,
    identity: &str,
    lookup: &str,
) -> Result<UnreadVersions, String> {
    let of = format!(
        "identity = {} and lookup = {}",
        quoted(identity),
        quoted(lookup)
    );
    let mut unread = UnreadVersions::default();
    for row in rows_where(store, "unread_versions", &of, "repository, version")? {
        let (Some(repository), Some(version), Some(asked_at)) = (
            text_of(&row, "repository"),
            text_of(&row, "version"),
            text_of(&row, "asked_at"),
        ) else {
            return Err(row_unread(store, "unread_versions", "a column is no text"));
        };
        unread.runs.insert(UnreadRun {
            repository,
            version,
            asked_at,
        });
    }
    for row in rows_where(store, "answers", &of, "repository")? {
        let repository = text_of(&row, "repository")
            .ok_or_else(|| row_unread(store, "answers", "no repository"))?;
        unread.answers.insert(repository, answer_of(store, &row)?);
    }
    Ok(unread)
}

/// `repository`'s held state as the store's tables keep it, and its
/// version: each identity's scans, each release lookup's answer and its
/// failure while later, and every acknowledgement, oldest first.
fn held(store: &OpenStore, repository: &str) -> Result<(Held, Version), String> {
    let unread = |table: &str, why: String| row_unread(store, table, &why);
    let mut held = Held::default();
    for row in rows(store, "scans", repository, "identity")? {
        let identity =
            text_of(&row, "identity").ok_or_else(|| unread("scans", "no identity".into()))?;
        let scans = &mut held.identities.entry(identity).or_default().scans;
        scans.newest = Some(NewestScan {
            began: text_of(&row, "newest_began").unwrap_or_default(),
            complete: row.get("newest_complete").is_some_and(|value| {
                value
                    .as_i64()
                    .map_or(value.as_bool() == Some(true), |n| n != 0)
            }),
        });
        scans.last_complete = text_of(&row, "last_complete");
    }
    for row in rows(store, "answers", repository, "identity, lookup")? {
        let (Some(identity), Some(lookup)) = (text_of(&row, "identity"), text_of(&row, "lookup"))
        else {
            return Err(unread("answers", "no identity or lookup".into()));
        };
        held.identities
            .entry(identity)
            .or_default()
            .lookups
            .entry(lookup)
            .or_default()
            .answer = Some(answer_of(store, &row)?);
    }
    for row in rows(store, "failures", repository, "identity, lookup")? {
        let (Some(identity), Some(lookup)) = (text_of(&row, "identity"), text_of(&row, "lookup"))
        else {
            return Err(unread("failures", "no identity or lookup".into()));
        };
        held.identities
            .entry(identity)
            .or_default()
            .lookups
            .entry(lookup)
            .or_default()
            .failed = Some(Failure {
            asked_at: text_of(&row, "asked_at").unwrap_or_default(),
            reason: text_of(&row, "reason").unwrap_or_default(),
        });
    }
    for identity in held.identities.values_mut() {
        for lookup in identity.lookups.values_mut() {
            lookup.settle();
        }
    }
    for row in rows(store, "acknowledgements", repository, "seq")? {
        let mut row = row;
        row.remove("seq");
        let given: Acknowledgement = serde_json::from_value(Value::Object(row))
            .map_err(|error| unread("acknowledgements", error.to_string()))?;
        held.acknowledgements.push(given);
    }
    held.acknowledgements.sort_by(Acknowledgement::oldest_first);
    Ok((held, version(store, repository)?))
}

/// LiveStore's input of `event`, once it passes its version's check.
pub fn input(event: &Recorded) -> Result<EventInput, String> {
    let (name, args) = match event {
        Recorded::Scanned(findings) => ("v1.Scanned", serde_json::to_value(findings)),
        Recorded::Acknowledged(given) => ("v1.Acknowledged", serde_json::to_value(given)),
    };
    input_of(
        name,
        args.map_err(|error| format!("{name} does not write: {error}"))?,
    )
}

/// LiveStore's input of the event `name` with the arguments `args`, held to
/// their version as they stand: the read after it leaves out a property that
/// the version lacks, which a write would lose with nothing said.
fn input_of(name: &str, args: Value) -> Result<EventInput, String> {
    events::check(name, &args)
        .and_then(|()| Event::read(name, args))
        .and_then(|event| event.input())
        .map_err(|refused| format!("{name} is refused: {refused}"))
}

impl Store for DriveStore {
    fn place(&self) -> Place {
        Place {
            drive: self.drive.as_str().to_string(),
            store: self.id(),
        }
    }

    fn read(&self, repository: &str) -> Result<(Held, Version), String> {
        self.with_store(|store, _| held(store, repository))?
    }

    fn record(&self, repository: &str, read: Version, event: &Recorded) -> Result<(), WriteError> {
        if event.repository() != repository {
            return Err(WriteError::Failed(format!(
                "the event names the repository {}, not {repository}",
                event.repository()
            )));
        }
        let input = input(event).map_err(WriteError::Failed)?;
        self.with_store(|store, runtime| {
            if version(store, repository).map_err(WriteError::Failed)? != read {
                return Err(WriteError::Moved);
            }
            runtime
                .block_on(store.commit(vec![input]))
                .map_err(|error| WriteError::Failed(error.to_string()))?;
            self.wait_for_push(store, runtime);
            Ok(())
        })
        .map_err(WriteError::Failed)?
    }

    fn unread_versions(&self, identity: &str, lookup: &str) -> Result<UnreadVersions, String> {
        self.with_store(|store, _| unread_versions(store, identity, lookup))?
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::io;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::pin::Pin;
    use std::process::{Command, Stdio};
    use std::sync::Arc;

    use headwater_core::store::suite;
    use tempfile::TempDir;
    use tokio_util::sync::CancellationToken;
    use tokio_util::task::TaskTracker;
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore, Runs, StoreEnd, StoreRun};
    use weir_resident::children::{Children, Halt};

    use super::*;
    use crate::open::{local, HOST_TOML};

    /// The build a test's stores are filled by.
    fn built() -> Build {
        Build::new("0a1b2c3d", "a test")
    }

    /// A drive's store in a state folder of its own, which it outlives.
    struct Fresh {
        _dir: TempDir,
        store: DriveStore,
    }

    impl Fresh {
        fn new() -> Fresh {
            let dir = tempfile::tempdir().unwrap();
            Fresh {
                store: DriveStore::new(Some(dir.path().to_path_buf()), local(), built(), None),
                _dir: dir,
            }
        }
    }

    impl Store for Fresh {
        fn place(&self) -> Place {
            self.store.place()
        }
        fn read(&self, repository: &str) -> Result<(Held, Version), String> {
            self.store.read(repository)
        }
        fn record(
            &self,
            repository: &str,
            read: Version,
            event: &Recorded,
        ) -> Result<(), WriteError> {
            self.store.record(repository, read, event)
        }
        fn unread_versions(&self, identity: &str, lookup: &str) -> Result<UnreadVersions, String> {
            self.store.unread_versions(identity, lookup)
        }
    }

    /// An event that an older headwater wrote, given as it stands in a store
    /// today: the version that its failure names is read back from it.
    #[test]
    fn held_back_rows_of_an_event_there_today() {
        let event = serde_json::json!({
            "repository": "acme/web-app",
            "began": "2026-12-08T09:00:00Z",
            "commit": "32e2674f98df252875689f690f09a4d6694b289c",
            "uncommitted": false,
            "headwater": "9c1786a960ddfa50f30e8739c1130313336b0c18",
            "tiers": [],
            "dependencies": [{
                "identity": "pkg:github/acme/app", "labels": ["app"], "tier": "default",
                "pin": {"version": "0.97.2"}, "unread": null,
                "scanned": {"complete": false}, "advisories": [],
                "lookups": [{
                    "lookup": "timber", "asked_at": "2026-12-08T09:00:00Z", "pin": "0.97.2",
                    "notes_lookup": "timber",
                    "failed": "0.98.0 is not offered: timber could not say whether 0.97.5 holds a breaking change: the store did not answer. You can also read what changed and move the pin by hand"
                }]
            }]
        });
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_path_buf();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (tasks, stop) = (TaskTracker::new(), CancellationToken::new());
        let store = runtime
            .block_on(open::open(
                &state,
                &local(),
                built(),
                None,
                &tasks,
                stop.child_token(),
            ))
            .unwrap();
        let input = Event::read("v1.Scanned", event).unwrap().input().unwrap();
        runtime.block_on(store.commit(vec![input])).unwrap();
        runtime.block_on(store.shut()).unwrap();
        drop(store);

        let store = DriveStore::new(Some(state), local(), built(), None);
        let unread = store
            .unread_versions("pkg:github/acme/app", "timber")
            .unwrap();
        let run = UnreadRun {
            repository: "acme/web-app".into(),
            version: "0.97.5".into(),
            asked_at: "2026-12-08T09:00:00Z".into(),
        };
        assert_eq!(unread.runs, [run].into());
        assert!(unread.answers.is_empty());
    }

    /// A write is held to its version whole: a property that the version
    /// lacks refuses it by name, at the top and deeper, where a read of the
    /// same arguments leaves it out.
    #[test]
    fn c6_a_write_with_a_property_its_version_lacks_is_refused() {
        let scan = suite::run(
            "2026-12-08T10:00:00Z",
            &[("pkg:npm/lodash", "npm", Ok("4.17.21"))],
        );
        let Recorded::Scanned(findings) = &scan else {
            panic!("{scan:?}")
        };
        let whole = serde_json::to_value(findings).unwrap();
        assert!(input_of("v1.Scanned", whole.clone()).is_ok());
        for at in ["", "/dependencies/0"] {
            let mut more = whole.clone();
            more.pointer_mut(at).unwrap()["mood"] = Value::from("calm");
            assert!(Event::read("v1.Scanned", more.clone()).is_ok(), "{at}");
            let why = input_of("v1.Scanned", more).expect_err("it was taken");
            assert!(why.starts_with("v1.Scanned is refused: "), "{why}");
            assert!(why.contains("additionalProperties"), "{why}");
        }
    }

    #[test]
    fn b6_the_store_suite_holds_the_drive_store() {
        suite::suite(Fresh::new);
        let fresh = Fresh::new();
        assert_eq!(
            fresh.place(),
            Place {
                drive: "local".into(),
                store: "headwater_local".into()
            }
        );
    }

    /// The store held by another leader for longer than the wait: a read and
    /// a write each say another process holds `headwater_local`, and the
    /// write keeps nothing; once it is let go, both go through.
    #[test]
    fn c6_a_store_held_past_the_wait_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_path_buf();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (tasks, stop) = (TaskTracker::new(), CancellationToken::new());
        let holder = runtime
            .block_on(open::open(
                &state,
                &local(),
                built(),
                None,
                &tasks,
                stop.child_token(),
            ))
            .unwrap();
        let store = DriveStore::new(Some(state), local(), built(), None)
            .waiting(Duration::from_millis(500), PUSH_FOR);
        let started = Instant::now();
        let why = store.read(suite::REPOSITORY).unwrap_err();
        assert!(started.elapsed() >= Duration::from_millis(500));
        assert!(
            why.contains("another process holds headwater_local"),
            "{why}"
        );
        let dismissal = suite::acknowledged(
            "4.17.21",
            headwater_core::held::Word::Dismissed,
            "Ada",
            "2026-12-08T10:00:00Z",
        );
        match store.record(suite::REPOSITORY, Version(0), &dismissal) {
            Err(WriteError::Failed(why)) => {
                assert!(
                    why.contains("another process holds headwater_local"),
                    "{why}"
                )
            }
            other => panic!("the write answered {other:?}"),
        }
        runtime.block_on(holder.shut()).unwrap();
        drop(holder);
        let (held, version) = store.read(suite::REPOSITORY).unwrap();
        assert_eq!((held, version), (Held::default(), Version(0)));
        store
            .record(suite::REPOSITORY, Version(0), &dismissal)
            .unwrap();
        assert_eq!(store.read(suite::REPOSITORY).unwrap().1, Version(1));
    }

    /// The host's key store of a test: it keeps no key, so a sync token is
    /// never asked of the cloud.
    struct NoKey;

    impl KeyStore for NoKey {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Ok(())
        }
        fn read<'a>(
            &'a self,
            _: &'a KeyName,
            _: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
            Box::pin(async { Ok(None) })
        }
    }

    /// Attaches the drive `d1`, in the accounts folder `accounts`, to a
    /// cloud that answers no connection.
    fn attach_d1(accounts: &Path) {
        let account = accounts.join("acc-a");
        std::fs::create_dir_all(&account).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: "acc-a".into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: vec![weir_attach::Drive {
                id: "d1".into(),
                name: None,
                stores: vec![open::STORE.into()],
            }],
            tools: Default::default(),
        };
        weir_attach::write_attachment(&account.join(HOST_TOML), &attachment).unwrap();
    }

    /// A child call that runs the program `credentials` beside the state
    /// folder in place of the credential store's own, so no test reads a key
    /// of its host.
    struct StandIn(Children);

    impl Runs for StandIn {
        fn run<'a>(
            &'a self,
            run: StoreRun,
            halt: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>> {
            let state = self.0.folder().parent().unwrap();
            let run = StoreRun {
                program: state.with_file_name("credentials"),
                args: vec![],
                ..run
            };
            self.0.run(run, halt)
        }
    }

    /// Two writes, each on a runtime of its own, whose reads of the host's
    /// key hang: each read is over once its write gives its answer, with no
    /// process and no record of it left, and the second write starts one of
    /// its own.
    #[test]
    fn c6_a_hung_read_of_the_hosts_key_ends_with_its_write() {
        let dir = tempfile::tempdir().unwrap();
        let (accounts, state) = (dir.path().join("accounts"), dir.path().join("state"));
        attach_d1(&accounts);
        let (program, pids) = (dir.path().join("credentials"), dir.path().join("pids"));
        let script = format!(
            "#!/bin/sh\necho $$ >> '{}'\nexec sleep 300\n",
            pids.display()
        );
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let store = DriveStore::new(
            Some(state.clone()),
            DriveId::new("d1").unwrap(),
            built(),
            Some(Accounts::reading(&accounts, |children| {
                Arc::new(StandIn(children))
            })),
        )
        .waiting(weir_bounded::TRY_FOR, Duration::from_secs(2));
        let mut before = 0;
        for written in 0..2 {
            let scan = suite::run(
                &format!("2026-12-08T1{written}:00:00Z"),
                &[("pkg:npm/lodash", "npm", Ok("4.17.21"))],
            );
            store
                .record(suite::REPOSITORY, Version(written), &scan)
                .unwrap();
            let read = std::fs::read_to_string(&pids).expect("a read of the key began");
            let read: Vec<&str> = read.lines().collect();
            assert!(read.len() > before, "write {written} read no key: {read:?}");
            before = read.len();
            for pid in read {
                let runs = Command::new("/bin/kill")
                    .args(["-0", pid])
                    .stderr(Stdio::null())
                    .status();
                assert!(!runs.unwrap().success(), "{pid} still runs");
            }
            let records = std::fs::read_dir(state.join("children")).unwrap();
            assert_eq!(records.count(), 0);
        }
    }

    /// An account's `host.toml` names `d1` at a cloud that answers no
    /// connection: the write gives its answer once its wait for the push
    /// has run out, and the store on the host holds its event.
    #[test]
    fn c6_a_write_waits_at_most_thirty_seconds_for_its_push() {
        assert_eq!(PUSH_FOR, Duration::from_secs(30));
        let dir = tempfile::tempdir().unwrap();
        let accounts = dir.path().join("accounts");
        attach_d1(&accounts);
        let state = dir.path().join("state");
        let d1 = DriveId::new("d1").unwrap();
        let wait = Duration::from_secs(2);
        let synced = DriveStore::new(
            Some(state.clone()),
            d1.clone(),
            built(),
            Some(Accounts::with_keys(&accounts, Arc::new(NoKey))),
        )
        .waiting(weir_bounded::TRY_FOR, wait);
        let scan = suite::run(
            "2026-12-08T10:00:00Z",
            &[("pkg:npm/lodash", "npm", Ok("4.17.21"))],
        );
        let started = Instant::now();
        synced.record(suite::REPOSITORY, Version(0), &scan).unwrap();
        let took = started.elapsed();
        assert!(took >= wait, "the write gave its answer after {took:?}");
        assert!(took < wait + Duration::from_secs(20), "{took:?}");

        let on_host = DriveStore::new(Some(state), d1, built(), None);
        let (held, version) = on_host.read(suite::REPOSITORY).unwrap();
        assert_eq!(version, Version(1));
        let mut kept = Held::default();
        kept.apply(&scan);
        assert_eq!(held, kept);
        assert!(Path::new(&dir.path().join("state/stores/headwater_d1")).is_dir());
    }
}
