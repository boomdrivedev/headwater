//! The opening of headwater's store for a drive: the drive a command
//! names, and beside it the drive that timber is asked about; the store's folder in headwater's state, the account whose
//! `host.toml` names the drive, and the store's tables, opened through
//! weir-resident as every tool of the family opens its store
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//!
//! The tables keep, by repository, what the core's fold of the events
//! gives (`Held::apply`): each upsert keeps the later of two by time and,
//! of two at one time, the greater by content, so two events materialized
//! in either order leave one set of rows.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, LazyLock};

use headwater_core::held::{Acknowledgement, Findings, Found};
use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde_json::Value;
use tokio::sync::OnceCell;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{
    read_host_drives, CallLabels, DriveAsk, DriveError, HostKey, KeyError, KeyName, KeyStore, Runs,
};
use weir_resident::check::Spoken;
use weir_resident::children::{Children, Halt};
use weir_resident::store::{Folders, OpenError, OpenStore, Opening, STORES};

/// The build a store's tables are named by.
pub use weir_resident::store::Build;
/// A drive's id, as weir checks it: letters, digits, `-` and `_`.
pub use weir_resident::store::DriveId;
use weir_resident::sync::{Attached, AttachedTokens};
use weir_resident::tasks::Tasks;

use crate::events::{self, v1};
use crate::{MAKERS, SPEAKS};

/// The store's name: a drive's store is `headwater_<drive>`.
pub const STORE: &str = "headwater";

/// The drive whose store never syncs, and the one whose store a command
/// uses where it names none. It takes neither its repository's drive nor the
/// host's default drive yet, as
/// headwater-takes-the-named-drive-else-its-repositorys-else-the-default
/// asks.
pub const LOCAL: &str = "local";

/// The variable that names a command's drive where `--drive` does not.
pub const HEADWATER_DRIVE: &str = "HEADWATER_DRIVE";

/// The file of each account's folder that attaches the host to it, as
/// flume writes it.
pub const HOST_TOML: &str = "host.toml";

/// The first word of each call the host signs to the cloud, as flume's
/// attach names it.
const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call the host signs to the cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// The most children that run at one time. The read of the host's key is
/// the one child started here, and weir runs it beside this limit.
const ONE_READ: usize = 1;

/// The child call that a read of the host's key goes through, made from an
/// opening's children: the children themselves in every build of headwater,
/// and a stand-in for the credential store's program only where one of this
/// crate's unit tests gives one.
pub(crate) type ThroughChildren = fn(Children) -> Arc<dyn Runs>;

/// The drive a command names: `named`, its `--drive`, else `variable`,
/// `HEADWATER_DRIVE`, else `local`, each empty one passed over. A drive
/// that is no drive's id, letters, digits, `-` and `_`, is refused naming
/// it, before anything is read or asked.
pub fn drive(named: Option<&str>, variable: Option<&str>) -> Result<DriveId, String> {
    let drive = named
        .filter(|drive| !drive.is_empty())
        .or(variable.filter(|drive| !drive.is_empty()))
        .unwrap_or(LOCAL);
    DriveId::new(drive).map_err(|error| error.to_string())
}

/// The drive a command names with `named`, its `--drive`, else
/// `HEADWATER_DRIVE` as this process's environment sets it, else `local`
/// ([`drive`]).
pub fn command_drive(named: Option<&str>) -> Result<DriveId, String> {
    drive(named, std::env::var(HEADWATER_DRIVE).ok().as_deref())
}

/// The drive that timber is asked about, for a checkout of `repository`:
/// `named`, a command's `--drive` or its configuration's, else `variable`,
/// `HEADWATER_DRIVE`, else the drive that keeps the repository, else the
/// host's default drive, each as weir reads the `host.toml` files of
/// `folder`, flume's configuration folder; and `local` where the host's own
/// `host.toml` is not there, the drive that timber's commands take on such
/// a host. Every other reason why weir takes none is given in its words
/// (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml).
///
/// It is not the drive of the store, which [`drive`] gives.
pub fn timber_drive(
    folder: &Path,
    named: Option<&str>,
    variable: Option<&str>,
    repository: Option<&str>,
) -> Result<String, String> {
    let drives = read_host_drives(folder).map_err(|error| error.to_string())?;
    let ask = DriveAsk {
        named,
        variable,
        repository,
    };
    match drives.take_drive(&ask) {
        Ok(taken) => Ok(taken.id),
        Err(DriveError::NoDefault { there: false, .. }) => Ok(LOCAL.to_string()),
        Err(why) => Err(why.to_string()),
    }
}

/// The drive that timber is asked about by a command that names `named`
/// ([`timber_drive`]), with `HEADWATER_DRIVE` and flume's configuration
/// folder as this process's environment sets them.
pub fn command_timber_drive(
    named: Option<&str>,
    repository: Option<&str>,
) -> Result<String, String> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let folder = flume_folder(var("XDG_CONFIG_HOME").as_deref(), var("HOME").as_deref())
        .ok_or("neither XDG_CONFIG_HOME nor HOME is set, so the host's drives cannot be read")?;
    let variable = std::env::var(HEADWATER_DRIVE).ok();
    timber_drive(&folder, named, variable.as_deref(), repository)
}

/// The drive `local`.
pub fn local() -> DriveId {
    DriveId::new(LOCAL).expect("local is a drive")
}

/// The store's id, `headwater_<drive>`.
pub fn store_id(drive: &DriveId) -> String {
    format!("{STORE}_{}", drive.as_str())
}

/// The folder of the drive's store in headwater's state folder `state`:
/// `stores/headwater_<drive>/`.
pub fn folder(state: &Path, drive: &DriveId) -> PathBuf {
    state.join(STORES).join(store_id(drive))
}

/// headwater's state folder: `headwater/` under `xdg_state_home`, else
/// under `home`'s `.local/state`; none where neither is given.
pub fn state_folder(xdg_state_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    xdg_state_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".local").join("state")))
        .map(|state| state.join(STORE))
}

/// flume's configuration folder, which holds the host's own `host.toml`
/// and each account's: `flume/` under `xdg_config_home`, else under
/// `home`'s `.config`.
pub fn flume_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let config = xdg_config_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(config.join("flume"))
}

/// The accounts folder of flume's configuration, `accounts/` of
/// [`flume_folder`].
pub fn accounts_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    Some(flume_folder(xdg_config_home, home)?.join("accounts"))
}

/// headwater's store as the cloud speaks it, given beside its schema at
/// each opening, so weir checks each event of a commit as the cloud would
/// check its push: the events [`SPEAKS`] names, the generated check, and
/// [`MAKERS`] (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    Spoken {
        names: SPEAKS,
        check: events::check,
        makers: MAKERS,
    }
}

/// The host's credential store, reached at each ask for a sync token and
/// at no other time, so no opening, and no store with no backend, reads
/// it. A read runs the credential store's program through weir's child
/// call, as a child of this process recorded in headwater's state folder,
/// and ends at weir's limit or once the store shuts
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call,
/// no-wait-on-another-tool-holds-a-resident-past-its-bounds). It is of one
/// opening of the store, since its children live on the opening's runtime.
struct HostCredentials {
    state: PathBuf,
    /// The opening's tasks, whose stop ends each read.
    tasks: Tasks,
    through: ThroughChildren,
    children: OnceCell<Children>,
}

impl HostCredentials {
    /// The opening's children, owned at its first read of a key, once the
    /// opened store has made the state folder, and held for each later one.
    async fn children(&self) -> Result<Children, KeyError> {
        self.children
            .get_or_try_init(|| async { Children::own(&self.state, &self.tasks, ONE_READ).await })
            .await
            .cloned()
            .map_err(|error| KeyError::Store {
                run: "the read of the host's key".into(),
                why: format!("could not start a child: {error}"),
            })
    }
}

impl KeyStore for HostCredentials {
    /// Refused: headwater attaches no host, so it keeps no key.
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Err(KeyError::Store {
            run: "headwater".into(),
            why: "reads the host's key and keeps none".into(),
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(async move {
            let runs = (self.through)(self.children().await?);
            weir_attach::credential_store(runs, halt)
                .await?
                .read(name, halt)
                .await
        })
    }
}

/// What keeps the key of the accounts' host.
#[derive(Clone)]
enum Keys {
    /// The host's credential store, read through this child call.
    Host(ThroughChildren),
    /// A test's own.
    Given(Arc<dyn KeyStore + Send + Sync>),
}

/// Where the host's attachments lie, as sluice, flume, boom and timber find
/// them: flume's accounts folder, each account's `host.toml` in a folder of
/// its own (a-hosts-attachment-lies-in-flumes-configuration-folder), with
/// the store of the host's key.
#[derive(Clone)]
pub struct Accounts {
    folder: PathBuf,
    keys: Keys,
}

impl Accounts {
    /// The accounts of the folder `folder`, with the host's credential
    /// store.
    pub fn at(folder: &Path) -> Accounts {
        Accounts::reading(folder, |children| Arc::new(children))
    }

    /// The accounts as [`Accounts::at`] gives them, each read of the host's
    /// key going through `through`.
    pub(crate) fn reading(folder: &Path, through: ThroughChildren) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Keys::Host(through),
        }
    }

    /// The accounts of the folder `folder`, whose host's key `keys` keeps:
    /// a test's own, which reaches no credential store of the host.
    pub fn with_keys(folder: &Path, keys: Arc<dyn KeyStore + Send + Sync>) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Keys::Given(keys),
        }
    }

    /// The accounts folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The `host.toml` that names `drive`: the first of the accounts, in
    /// the order of their folders' ids, that reads and names it; none for
    /// the drive `local`, or where none names it.
    pub fn naming(&self, drive: &DriveId) -> Option<PathBuf> {
        if drive.as_str() == LOCAL {
            return None;
        }
        let mut folders: Vec<PathBuf> = std::fs::read_dir(&self.folder)
            .ok()?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        folders.sort();
        folders
            .into_iter()
            .map(|folder| folder.join(HOST_TOML))
            .find(|path| {
                matches!(weir_attach::read_attachment(path), Ok(Some(attachment))
                    if attachment.drives.iter().any(|named| named.id == drive.as_str()))
            })
    }

    /// The `host.toml` that names `drive`, through which weir syncs its
    /// store with its object while the file lists [`STORE`] among the
    /// drive's stores, and opens it with no backend while it does not;
    /// none where no `host.toml` names the drive, and the store has no
    /// backend. It is for one opening of the store: each read of the host's
    /// key is a child recorded in headwater's state folder `state`, which
    /// ends with `tasks`, the opening's.
    pub fn attached(&self, drive: &DriveId, state: &Path, tasks: &Tasks) -> Option<Attached> {
        let host_toml = self.naming(drive)?;
        let labels = CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
            .expect("the host's calls' labels are labels");
        let keys: Arc<dyn KeyStore + Send + Sync> = match &self.keys {
            Keys::Host(through) => Arc::new(HostCredentials {
                state: state.to_path_buf(),
                tasks: tasks.clone(),
                through: *through,
                children: OnceCell::new(),
            }),
            Keys::Given(keys) => keys.clone(),
        };
        let tokens = AttachedTokens::new(&host_toml, keys, labels);
        Some(Attached {
            host_toml,
            tokens: Arc::new(tokens),
        })
    }
}

/// Each repository with the count of its events: the version a read of
/// its held state gives (48).
pub static REPOSITORIES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("repositories")
        .column(Column::text("repository").primary_key())
        .column(Column::integer("events"))
});

/// Each identity's newest scan of a repository, whether it was complete,
/// and when its last complete scan began.
pub static SCANS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("scans")
        .column(Column::text("repository").primary_key())
        .column(Column::text("identity").primary_key())
        .column(Column::text("newest_began"))
        .column(Column::boolean("newest_complete"))
        .column(Column::text("last_complete").nullable())
});

/// Each release lookup's later answer of an identity of a repository: when
/// it was asked, the pin it was asked at, its notes lookup, its releases,
/// and its content, by which of two at one time the greater is kept.
pub static ANSWERS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("answers")
        .column(Column::text("repository").primary_key())
        .column(Column::text("identity").primary_key())
        .column(Column::text("lookup").primary_key())
        .column(Column::text("asked_at"))
        .column(Column::text("pin").nullable())
        .column(Column::text("notes_lookup").nullable())
        .column(Column::json("releases"))
        .column(Column::text("content"))
});

/// Each release lookup's later failure of an identity of a repository:
/// when it was asked, why, and its content.
pub static FAILURES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("failures")
        .column(Column::text("repository").primary_key())
        .column(Column::text("identity").primary_key())
        .column(Column::text("lookup").primary_key())
        .column(Column::text("asked_at"))
        .column(Column::text("reason"))
        .column(Column::text("content"))
});

/// Each version that a run could not read whether it holds a breaking
/// change, by the lookup that failed and when it was asked. A row is only
/// ever added, so the table is the same in whatever order the events come.
pub static UNREAD_VERSIONS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("unread_versions")
        .column(Column::text("repository").primary_key())
        .column(Column::text("identity").primary_key())
        .column(Column::text("lookup").primary_key())
        .column(Column::text("version").primary_key())
        .column(Column::text("asked_at").primary_key())
});

/// Each dependency of a repository as its newest scan read it, for a
/// reader of the store: its labels, tier, pin, why it is unread, and its
/// advisories, with when that scan began and its content.
pub static DEPENDENCIES: LazyLock<Table> = LazyLock::new(|| {
    Table::new("dependencies")
        .column(Column::text("repository").primary_key())
        .column(Column::text("identity").primary_key())
        .column(Column::text("began"))
        .column(Column::json("labels"))
        .column(Column::text("tier").nullable())
        .column(Column::json("pin"))
        .column(Column::text("unread").nullable())
        .column(Column::json("advisories"))
        .column(Column::text("content"))
});

/// Every acknowledgement, as given, by the sequence of its event.
pub static ACKNOWLEDGEMENTS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("acknowledgements")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("repository"))
        .column(Column::text("identity"))
        .column(Column::text("version"))
        .column(Column::text("word"))
        .column(Column::text("by"))
        .column(Column::text("at"))
});

/// The core's findings of a `Scanned` event, read from its arguments.
pub fn findings(event: &v1::Scanned) -> Result<Findings, String> {
    serde_json::to_value(event)
        .and_then(serde_json::from_value)
        .map_err(|error| format!("v1.Scanned does not read as findings: {error}"))
}

/// The core's acknowledgement of an `Acknowledged` event.
pub fn acknowledgement(event: &v1::Acknowledged) -> Result<Acknowledgement, String> {
    serde_json::to_value(event)
        .and_then(serde_json::from_value)
        .map_err(|error| format!("v1.Acknowledged does not read as an acknowledgement: {error}"))
}

fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}

fn optional(value: Option<&str>) -> SqlValue {
    value.map_or(SqlValue::Null, text)
}

fn json(value: &impl serde::Serialize) -> Result<SqlValue, MaterializeError> {
    serde_json::to_string(value)
        .map(SqlValue::Text)
        .map_err(|error| MaterializeError::Other(error.to_string()))
}

/// The statement that counts one more event of `repository`.
fn counted(repository: &str) -> SqlStatement {
    SqlStatement::new(
        "INSERT INTO repositories (repository, events) VALUES (?, 1) \
         ON CONFLICT (repository) DO UPDATE SET events = repositories.events + 1",
        [text(repository)],
    )
}

/// The statement that keeps `found`'s row of the repository's dependencies
/// where its scan began later, or at one time with greater content.
fn dependency(findings: &Findings, found: &Found) -> Result<SqlStatement, MaterializeError> {
    let content = serde_json::to_string(&(
        &found.labels,
        &found.tier,
        &found.pin,
        &found.unread,
        &found.advisories,
    ))
    .map_err(|error| MaterializeError::Other(error.to_string()))?;
    Ok(SqlStatement::new(
        "INSERT INTO dependencies \
         (repository, identity, began, labels, tier, pin, unread, advisories, content) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
         ON CONFLICT (repository, identity) DO UPDATE SET \
         began = excluded.began, labels = excluded.labels, tier = excluded.tier, \
         pin = excluded.pin, unread = excluded.unread, advisories = excluded.advisories, \
         content = excluded.content \
         WHERE excluded.began > dependencies.began \
         OR (excluded.began = dependencies.began AND excluded.content > dependencies.content)",
        [
            text(&findings.repository),
            text(&found.identity),
            text(&findings.began),
            json(&found.labels)?,
            optional(found.tier.as_deref()),
            json(&found.pin)?,
            optional(found.unread.as_deref()),
            json(&found.advisories)?,
            text(&content),
        ],
    ))
}

/// The statement that folds a scan begun at `began`, complete or not, into
/// the identity's scans: the newest where it began later, complete only
/// where both of one time were, and the last complete where it is complete
/// and began later.
fn scanned(repository: &str, identity: &str, began: &str, complete: bool) -> SqlStatement {
    SqlStatement::new(
        "INSERT INTO scans (repository, identity, newest_began, newest_complete, last_complete) \
         VALUES (?, ?, ?, ?, ?) \
         ON CONFLICT (repository, identity) DO UPDATE SET \
         newest_complete = CASE \
           WHEN excluded.newest_began > scans.newest_began THEN excluded.newest_complete \
           WHEN excluded.newest_began = scans.newest_began \
             THEN (excluded.newest_complete AND scans.newest_complete) \
           ELSE scans.newest_complete END, \
         newest_began = CASE \
           WHEN excluded.newest_began > scans.newest_began THEN excluded.newest_began \
           ELSE scans.newest_began END, \
         last_complete = CASE \
           WHEN excluded.last_complete IS NULL THEN scans.last_complete \
           WHEN scans.last_complete IS NULL OR excluded.last_complete > scans.last_complete \
             THEN excluded.last_complete \
           ELSE scans.last_complete END",
        [
            text(repository),
            text(identity),
            text(began),
            SqlValue::Integer(i64::from(complete)),
            if complete {
                text(began)
            } else {
                SqlValue::Null
            },
        ],
    )
}

/// Every statement a `Scanned` event materializes: its repository counted,
/// each dependency's row, and of each dependency it scanned, its scans and
/// each release lookup's answer or failure, each kept where it is later,
/// or of one time where its content is greater, as the core's fold keeps
/// them, and each version that the failure says could not be read.
fn scan_rows(findings: &Findings) -> Result<Vec<SqlStatement>, MaterializeError> {
    let repository = &findings.repository;
    let mut statements = vec![counted(repository)];
    for found in &findings.dependencies {
        statements.push(dependency(findings, found)?);
        let Some(scan) = &found.scanned else {
            continue;
        };
        statements.push(scanned(
            repository,
            &found.identity,
            &findings.began,
            scan.complete,
        ));
        for asked in &found.lookups {
            if let Some(answer) = asked.answer() {
                statements.push(SqlStatement::new(
                    "INSERT INTO answers \
                     (repository, identity, lookup, asked_at, pin, notes_lookup, releases, content) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
                     ON CONFLICT (repository, identity, lookup) DO UPDATE SET \
                     asked_at = excluded.asked_at, pin = excluded.pin, \
                     notes_lookup = excluded.notes_lookup, releases = excluded.releases, \
                     content = excluded.content \
                     WHERE excluded.asked_at > answers.asked_at \
                     OR (excluded.asked_at = answers.asked_at AND excluded.content > answers.content)",
                    [
                        text(repository),
                        text(&found.identity),
                        text(&asked.lookup),
                        text(&answer.asked_at),
                        optional(answer.pin.as_deref()),
                        optional(answer.notes_lookup.as_deref()),
                        json(&asked.releases.clone().unwrap_or_default())?,
                        text(&answer.content()),
                    ],
                ));
            }
            if let Some(failure) = asked.failure() {
                statements.push(SqlStatement::new(
                    "INSERT INTO failures \
                     (repository, identity, lookup, asked_at, reason, content) \
                     VALUES (?, ?, ?, ?, ?, ?) \
                     ON CONFLICT (repository, identity, lookup) DO UPDATE SET \
                     asked_at = excluded.asked_at, reason = excluded.reason, \
                     content = excluded.content \
                     WHERE excluded.asked_at > failures.asked_at \
                     OR (excluded.asked_at = failures.asked_at AND excluded.content > failures.content)",
                    [
                        text(repository),
                        text(&found.identity),
                        text(&asked.lookup),
                        text(&failure.asked_at),
                        text(&failure.reason),
                        text(&failure.content()),
                    ],
                ));
            }
            for version in asked.versions_not_read() {
                statements.push(SqlStatement::new(
                    "INSERT OR IGNORE INTO unread_versions \
                     (repository, identity, lookup, version, asked_at) \
                     VALUES (?, ?, ?, ?, ?)",
                    [
                        text(repository),
                        text(&found.identity),
                        text(&asked.lookup),
                        text(&version),
                        text(&asked.asked_at),
                    ],
                ));
            }
        }
    }
    Ok(statements)
}

/// The store's LiveStore schema: its seven tables, and the materializer of
/// each event. A `Scanned` event folds its findings into the repository's
/// rows; an `Acknowledged` event is a row of its own by its sequence, so an
/// event read again leaves one row and every acknowledgement stays a row
/// (24, 60).
pub fn schema() -> SchemaBuilder {
    Schema::builder()
        .table(REPOSITORIES.clone())
        .table(SCANS.clone())
        .table(ANSWERS.clone())
        .table(FAILURES.clone())
        .table(UNREAD_VERSIONS.clone())
        .table(DEPENDENCIES.clone())
        .table(ACKNOWLEDGEMENTS.clone())
        .materialize::<v1::Scanned, _>(|e, _| {
            let findings = findings(&e).map_err(MaterializeError::Other)?;
            scan_rows(&findings)
        })
        .materialize::<v1::Acknowledged, _>(|e, context| {
            let given = acknowledgement(&e).map_err(MaterializeError::Other)?;
            Ok(vec![
                counted(&given.repository),
                SqlStatement::new(
                    "INSERT OR REPLACE INTO acknowledgements \
                     (seq, repository, identity, version, word, by, at) \
                     VALUES (?, ?, ?, ?, ?, ?, ?)",
                    [
                        SqlValue::Integer(context.event.seq_num.global),
                        text(&given.repository),
                        text(&given.identity),
                        text(&given.version),
                        text(given.word.as_str()),
                        text(&given.by),
                        text(&given.at),
                    ],
                ),
            ])
        })
}

/// The folders weir looks for a store in: headwater's state folder `state`
/// as both its data folder and its state folder, so the store of every
/// drive, synced or not, lies in `stores/headwater_<drive>/` of `state`.
/// headwater keeps no store in its data folder yet, as
/// a-history-that-only-its-host-holds-lives-in-the-data-folder asks of a
/// store with no backend.
fn folders(state: &Path) -> Folders {
    Folders {
        data: state.to_path_buf(),
        state: state.to_path_buf(),
    }
}

/// Opens the drive's store, `stores/headwater_<drive>/` of `state`, through
/// weir-resident on the current runtime, with [`spoken`] and [`schema`],
/// attached through `attached` where a `host.toml` names the drive and
/// lists its store, and with no backend otherwise. A store whose tables
/// another build than `build` filled has them built again from its events
/// (every-copy-of-a-stores-tables-names-the-build-that-filled-them). Its
/// end runs on `tasks`, when `stop` is cancelled or the store is shut.
pub async fn open(
    state: &Path,
    drive: &DriveId,
    build: Build,
    attached: Option<Attached>,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(
        &folders(state),
        STORE,
        drive.as_str(),
        schema(),
        spoken(),
        build,
    );
    opening.attached = attached;
    weir_resident::store::open(opening, tasks, stop).await
}

/// A column's JSON value as the store answers it: its text read back, or
/// the value itself.
pub fn json_of(column: &Value) -> Value {
    match column {
        Value::String(text) => serde_json::from_str(text).unwrap_or_else(|_| column.clone()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use livestore_schema::EventInput;
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::sync::Backend;

    use super::*;
    use crate::events::Event;

    /// The example `n` of the event `event`'s schema file.
    fn example(event: &str, n: usize) -> Value {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../schema/v1/{event}.schema.json"));
        let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        file["examples"][n].clone()
    }

    /// LiveStore's input of the example `n` of `event`.
    fn input(event: &str, n: usize) -> EventInput {
        Event::read(&format!("v1.{event}"), example(event, n))
            .unwrap()
            .input()
            .unwrap()
    }

    async fn opened(kit: &Kit, drive: &DriveId, attached: Option<Attached>) -> OpenStore {
        open(
            kit.state(),
            drive,
            Build::new("0a1b2c3d", "a test"),
            attached,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    fn rows(store: &OpenStore, table: &str) -> Vec<Value> {
        store
            .leader()
            .expect("the store is open")
            .query(&format!("select * from \"{table}\""))
            .unwrap()
            .into_iter()
            .map(Value::Object)
            .collect()
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host to the cloud at an origin that refuses every connection for
    /// `drives`, each listing headwater's store.
    fn attach(accounts: &Path, account: &str, drives: &[&str]) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: drives
                .iter()
                .map(|id| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: None,
                    stores: vec![STORE.into()],
                })
                .collect(),
            tools: Default::default(),
        };
        weir_attach::write_attachment(&folder.join(HOST_TOML), &attachment).unwrap();
    }

    #[test]
    fn c6_no_drive_named_is_local() {
        assert_eq!(drive(None, None).unwrap().as_str(), LOCAL);
        assert_eq!(drive(Some(""), Some("")).unwrap().as_str(), LOCAL);
        assert_eq!(drive(None, Some("d2")).unwrap().as_str(), "d2");
        assert_eq!(drive(Some("d1"), Some("d2")).unwrap().as_str(), "d1");
        assert_eq!(store_id(&local()), "headwater_local");
        assert_eq!(
            folder(Path::new("/state/headwater"), &local()),
            Path::new("/state/headwater/stores/headwater_local")
        );
        assert_eq!(
            state_folder(Some(Path::new("/xdg/state")), Some(Path::new("/home/ada"))),
            Some(PathBuf::from("/xdg/state/headwater"))
        );
        assert_eq!(
            state_folder(Some(Path::new("")), Some(Path::new("/home/ada"))),
            Some(PathBuf::from("/home/ada/.local/state/headwater"))
        );
        assert_eq!(state_folder(None, None), None);
    }

    #[test]
    fn c6_a_drive_of_no_drives_form_is_refused() {
        for named in ["a b", "d/1", "über"] {
            let said = drive(Some(named), None).expect_err(named);
            assert!(said.contains(named), "{said}");
            let said = drive(None, Some(named)).expect_err(named);
            assert!(said.contains(named), "{said}");
        }
    }

    /// flume's configuration folder of a host whose drives `d1` and `d2`
    /// each keep the repositories given, its default drive `d3`.
    fn drives_of(d1: &str, d2: &str) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        let text = format!(
            "format = \"weir-host-drives/1\"\ndefault_drive = \"d3\"\n\n\
             [[drives]]\nid = \"d1\"\nrepositories = [{d1}]\n\n\
             [[drives]]\nid = \"d2\"\nname = \"second\"\nrepositories = [{d2}]\n\n\
             [[drives]]\nid = \"d3\"\n"
        );
        std::fs::write(folder.path().join(HOST_TOML), text).unwrap();
        folder
    }

    #[test]
    fn judged_version_drive_named_first() {
        let host = drives_of("\"acme/web\"", "");
        let take = |named, variable| timber_drive(host.path(), named, variable, Some("acme/web"));
        assert_eq!(take(Some("d2"), Some("d3")).as_deref(), Ok("d2"));
        assert_eq!(take(None, Some("d3")).as_deref(), Ok("d3"));
        assert_eq!(take(Some(""), Some("second")).as_deref(), Ok("d2"));
        // One that no `host.toml` lists is taken as it is named.
        assert_eq!(take(Some("d9"), None).as_deref(), Ok("d9"));
        let why = take(Some("a b"), None).unwrap_err();
        assert!(why.contains("`a b`"), "{why}");
    }

    #[test]
    fn judged_version_drive_of_the_repository() {
        let host = drives_of("\"acme/web\"", "\"acme/infra\"");
        let take = |repository| timber_drive(host.path(), None, None, repository);
        assert_eq!(take(Some("acme/web")).as_deref(), Ok("d1"));
        assert_eq!(take(Some("acme/infra")).as_deref(), Ok("d2"));
        assert_eq!(take(Some("acme/other")).as_deref(), Ok("d3"));
        assert_eq!(take(None).as_deref(), Ok("d3"));
    }

    /// A host with no `host.toml` of its own takes `local`; one whose own
    /// file names no default drive takes none, and says what to write.
    #[test]
    fn judged_version_drive_local_with_no_host_toml() {
        let host = tempfile::tempdir().unwrap();
        let take = || timber_drive(host.path(), None, None, Some("acme/web"));
        assert_eq!(take().as_deref(), Ok(LOCAL));
        std::fs::write(
            host.path().join(HOST_TOML),
            "format = \"weir-host-drives/1\"\n",
        )
        .unwrap();
        let why = take().unwrap_err();
        assert!(why.contains("default_drive"), "{why}");
    }

    #[test]
    fn judged_version_drive_two_keep_the_repository() {
        let host = drives_of("\"acme/web\"", "\"acme/web\"");
        let why = timber_drive(host.path(), None, None, Some("acme/web")).unwrap_err();
        for word in ["`acme/web`", "`d1` and `d2`"] {
            assert!(why.contains(word), "{why}");
        }
        assert_eq!(
            timber_drive(host.path(), Some("d1"), None, Some("acme/web")).as_deref(),
            Ok("d1")
        );
    }

    #[test]
    fn c6_a_store_opened_again_keeps_its_events() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            assert_eq!(store.id(), "headwater_local");
            assert_eq!(store.folder(), kit.state().join("stores/headwater_local"));
            store
                .commit(vec![input("Scanned", 0), input("Acknowledged", 0)])
                .await
                .unwrap();
            store.shut().await.unwrap();
            drop(store);

            let again = opened(&kit, &local(), None).await;
            let repositories = rows(&again, "repositories");
            assert_eq!(repositories.len(), 1, "{repositories:?}");
            assert_eq!(repositories[0]["repository"], "boomdrivedev/headwater");
            assert_eq!(repositories[0]["events"], 2);
            let answers = rows(&again, "answers");
            assert_eq!(answers.len(), 1, "{answers:?}");
            assert_eq!(answers[0]["lookup"], "npm");
            assert_eq!(answers[0]["pin"], "4.17.20");
            assert_eq!(json_of(&answers[0]["releases"])[1]["level"], "patch");
            let failures = rows(&again, "failures");
            assert_eq!(failures.len(), 1, "{failures:?}");
            assert_eq!(failures[0]["reason"], "HTTP 502");
            let scans = rows(&again, "scans");
            assert_eq!(scans.len(), 1, "only lodash was scanned: {scans:?}");
            assert_eq!(scans[0]["newest_began"], "2026-12-10T09:00:00Z");
            assert_eq!(rows(&again, "dependencies").len(), 2);
            let acknowledgements = rows(&again, "acknowledgements");
            assert_eq!(acknowledgements.len(), 1, "{acknowledgements:?}");
            assert_eq!(acknowledgements[0]["word"], "dismissed");
            assert_eq!(acknowledgements[0]["seq"], 2);
        });
    }

    #[test]
    fn c6_the_drive_local_has_no_backend() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            attach(accounts.folder(), "acc-a", &[LOCAL, "d1"]);
            assert_eq!(accounts.naming(&local()), None);
            let store = opened(
                &kit,
                &local(),
                accounts.attached(&local(), kit.state(), kit.tasks()),
            )
            .await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    #[test]
    fn c6_the_first_account_that_names_the_drive_attaches_it() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            let (d1, d2) = (DriveId::new("d1").unwrap(), DriveId::new("d2").unwrap());
            assert_eq!(accounts.naming(&d1), None, "no account is attached yet");
            attach(accounts.folder(), "acc-c", &["d1", "d2"]);
            attach(accounts.folder(), "acc-b", &["d2"]);
            attach(accounts.folder(), "acc-a", &["d3"]);
            std::fs::create_dir_all(accounts.folder().join("acc-0")).unwrap();
            std::fs::write(
                accounts.folder().join("acc-0").join(HOST_TOML),
                "not toml [",
            )
            .unwrap();
            assert_eq!(
                accounts.naming(&d1),
                Some(accounts.folder().join("acc-c").join(HOST_TOML))
            );
            assert_eq!(
                accounts.naming(&d2),
                Some(accounts.folder().join("acc-b").join(HOST_TOML))
            );
            let d4 = DriveId::new("d4").unwrap();
            assert_eq!(accounts.naming(&d4), None);
            let attached = accounts
                .attached(&d2, kit.state(), kit.tasks())
                .expect("acc-b attaches d2");
            assert_eq!(
                attached.host_toml,
                accounts.folder().join("acc-b").join(HOST_TOML)
            );
            let none = opened(&kit, &d4, accounts.attached(&d4, kit.state(), kit.tasks())).await;
            assert_eq!(none.health(), SyncHealth::NoBackend);
            let synced = opened(&kit, &d2, accounts.attached(&d2, kit.state(), kit.tasks())).await;
            match synced.backend() {
                Backend::Cloud { origin, .. } => {
                    assert_eq!(origin.to_string(), "http://127.0.0.1:9");
                }
                other => panic!("d2's store has the backend {other:?}"),
            }
        });
    }

    /// A `host.toml` finds its drive whether the drive lists stores or
    /// none, and its store syncs only where it is listed: on a host that
    /// lists it nowhere, the store opens in the state folder with no
    /// backend and takes a commit.
    #[test]
    fn c6_a_drive_is_found_with_stores_and_with_none() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            let account = accounts.folder().join("acc-a");
            std::fs::create_dir_all(&account).unwrap();
            let host_toml = account.join(HOST_TOML);
            std::fs::write(
                &host_toml,
                r#"format = "weir-attachment/1"
host_id = "hst-21fe31dfa154a261626bf854046fd227"
account_id = "acc-a"
cloud_origin = "http://127.0.0.1:9"

[[drives]]
id = "listed"
name = "atlas"
stores = ["flume", "headwater"]

[[drives]]
id = "others"
stores = ["flume"]

[[drives]]
id = "empty"
stores = []

[[drives]]
id = "keyless"
"#,
            )
            .unwrap();
            for (id, syncs) in [
                ("listed", true),
                ("others", false),
                ("empty", false),
                ("keyless", false),
            ] {
                let drive = DriveId::new(id).unwrap();
                assert_eq!(accounts.naming(&drive), Some(host_toml.clone()), "{id}");
                let store = opened(
                    &kit,
                    &drive,
                    accounts.attached(&drive, kit.state(), kit.tasks()),
                )
                .await;
                assert_eq!(store.folder(), folder(kit.state(), &drive), "{id}");
                if syncs {
                    assert!(matches!(store.backend(), Backend::Cloud { .. }), "{id}");
                    continue;
                }
                assert!(matches!(store.backend(), Backend::None), "{id}");
                store.commit(vec![input("Scanned", 0)]).await.unwrap();
                assert_eq!(store.health(), SyncHealth::NoBackend, "{id}");
                assert_eq!(rows(&store, "repositories").len(), 1, "{id}");
            }
        });
    }

    #[test]
    fn c6_an_event_its_check_refuses_is_refused_whole() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let mut forgotten = example("Acknowledged", 0);
            forgotten["word"] = Value::from("forgotten");
            let bad = EventInput::raw("v1.Acknowledged", forgotten);
            let answer = store.commit(vec![input("Scanned", 0), bad]).await;
            let words = answer.expect_err("the commit was taken").to_string();
            assert!(words.contains("v1.Acknowledged"), "{words}");
            assert!(words.contains("headwater_local"), "{words}");
            for table in [
                "repositories",
                "answers",
                "dependencies",
                "acknowledgements",
            ] {
                assert_eq!(rows(&store, table), Vec::<Value>::new(), "{table}");
            }
        });
    }
}
