// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! The OS credential store boundary. New account writes have no SQL or file
//! fallback: their service retains refused credentials only in session memory.
//! Historical row adapters below are compiled only for legacy regression tests.
//!
//! This module is the only way the crate reaches the store.

#[cfg(test)]
use std::cell::Cell;
#[cfg(any(target_os = "macos", test))]
use std::collections::HashMap;
use std::path::Path;
#[cfg(any(target_os = "macos", test))]
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(test)]
use super::Handle;

/// How much one entry holds, in the unit the platform's cap counts.
///
/// The Windows credential store caps a blob at 2560 bytes and keeps passwords as
/// UTF-16, so an entry holds at most 1280 code units. The Secret Service on Linux
/// answers "password is too long" above 8192 bytes and stores a shortened value
/// instead of refusing, so a secret it is given must stay well under that. macOS
/// has no cap worth naming; it is held to the Linux one, which is measured.
const MOST: usize = if cfg!(windows) { 1280 } else { 8192 };

/// What every key the launcher stores starts with.
const PREFIX: &str = "axolotl-account";

/// The name this run's entries are stored under, once the data directory it
/// belongs to is known.
static NAMESPACE: OnceLock<String> = OnceLock::new();

/// What the store answered about one key.
pub(crate) enum Stored {
    /// The secret the key names.
    Value(String),
    /// The store answered and holds nothing under the key.
    Missing,
    /// No store answered, so nothing was read.
    Unavailable,
}

/// Whether this host has no credential store the launcher can use.
///
/// One store answers the whole process, so one answer is kept. A test build
/// reaches a store through a substitute of its own, which is why the verdict is
/// per thread there: a test that brings one must not decide for the test running
/// beside it.
#[cfg(not(test))]
static NO_STORE: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
thread_local! {
    static NO_STORE: Cell<bool> = const { Cell::new(false) };
}

/// Whether the run has already said that this host has no credential store.
static REPORTED: AtomicBool = AtomicBool::new(false);

#[cfg(not(test))]
fn no_store() -> bool {
    NO_STORE.load(Ordering::Relaxed)
}

#[cfg(test)]
fn no_store() -> bool {
    NO_STORE.with(Cell::get)
}

#[cfg(not(test))]
fn note_no_store() {
    NO_STORE.store(true, Ordering::Relaxed);
}

#[cfg(test)]
fn note_no_store() {
    NO_STORE.with(|flag| flag.set(true));
}

/// Whether the launcher has no credential store to work with.
pub(crate) fn unavailable() -> bool {
    no_store()
}

/// Names this run's entries after the data directory they belong to.
///
/// A run told to use another data directory — a development build pointed at a
/// directory of its own — shares nothing with the one the identifier alone
/// names, so the two cannot read each other's accounts.
///
/// Called once at startup, before the first secret is read or written. Until it
/// is, and in a test build, the identifier alone answers.
pub(crate) fn identify(directory: &Path) {
    let _ = NAMESPACE.set(namespace_of(directory));
}

/// The store name one data directory's secrets are kept under.
///
/// The digest is what separates the two directories: the path itself is not in
/// the name, which every process on the host can list.
fn namespace_of(directory: &Path) -> String {
    format!("{}-{:016x}", base_identifier(), fingerprint(directory))
}

/// The name a release resolves to.
fn base_identifier() -> String {
    crate::brand::app_data_dir_identifier(crate::brand::BUNDLE_IDENTIFIER)
}

/// A short, stable digest of one path.
///
/// FNV-1a, spelled out: the standard hasher is free to change between Rust
/// releases, and a name that changed with the compiler would strand every secret
/// the previous build stored.
fn fingerprint(directory: &Path) -> u64 {
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in directory.to_string_lossy().bytes() {
        digest ^= u64::from(byte);
        digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
    }
    digest
}

/// The key one row's secret is stored under.
pub(crate) fn key(parts: &[&str]) -> String {
    let mut key = String::from(PREFIX);
    for part in parts {
        key.push(':');
        key.push_str(part);
    }
    key
}

/// Reads an entry whose caller has no database fallback. A missing or locked
/// system store must remain an error rather than looking like a signed-out user.
pub(crate) fn read_entry(key: &str) -> crate::Result<Option<String>> {
    if unavailable() {
        return Err(unreadable());
    }
    backend().get(key).map_err(|_| unreadable())
}

/// Writes or removes an entry that must stay entirely in the system store.
/// Callers with long records split them before reaching this boundary.
pub(crate) fn write_entry(key: &str, value: Option<&str>) -> crate::Result<()> {
    if unavailable() {
        return Err(unreadable());
    }
    match value {
        Some(value) if size(value) <= MOST => backend().set(key, value),
        Some(_) => {
            return Err(crate::ErrorKind::InputError(
                "The credential exceeds the system store entry limit"
                    .to_string(),
            )
            .into());
        }
        None => backend().delete(key),
    }
    .map_err(|_| unreadable())
}

/// Capture the caller's backend before entering an owned file worker. Tests
/// inject per-thread backends; production keeps the same OS backend for life.
#[derive(Clone, Copy)]
pub(crate) struct Access {
    backend: &'static dyn Backend,
    unavailable: bool,
}

pub(crate) fn access() -> Access {
    Access {
        backend: backend(),
        unavailable: unavailable(),
    }
}

impl Access {
    pub(crate) fn read(self, key: &str) -> crate::Result<Option<String>> {
        if self.unavailable {
            return Err(unreadable());
        }
        self.backend.get(key).map_err(|_| unreadable())
    }

    pub(crate) fn write(
        self,
        key: &str,
        value: Option<&str>,
    ) -> crate::Result<()> {
        if self.unavailable {
            return Err(unreadable());
        }
        match value {
            Some(value) if size(value) <= MOST => self.backend.set(key, value),
            Some(_) => {
                return Err(crate::ErrorKind::InputError(
                    "The credential exceeds the system store entry limit"
                        .into(),
                )
                .into());
            }
            None => self.backend.delete(key),
        }
        .map_err(|_| unreadable())
    }
}

/// Stores one secret, and says whether the store holds it now.
pub(crate) async fn keep(key: String, value: &str) -> bool {
    if unavailable() {
        return false;
    }

    if size(value) >= MOST {
        tracing::warn!(
            %key,
            bytes = value.len(),
            "A secret is longer than one credential store entry holds, so it stays in the database"
        );
        return false;
    }

    match backend().set(&key, value) {
        Ok(()) => true,
        Err(refusal) => {
            report(&key, refusal);
            false
        }
    }
}

/// How much of one entry `value` spends.
#[cfg(windows)]
fn size(value: &str) -> usize {
    value.encode_utf16().count()
}

#[cfg(not(windows))]
fn size(value: &str) -> usize {
    value.len()
}

/// The secret one key names, when the store still has it.
pub(crate) async fn take(key: String) -> Stored {
    if unavailable() {
        return Stored::Unavailable;
    }

    match backend().get(&key) {
        Ok(Some(value)) => Stored::Value(value),
        Ok(None) => Stored::Missing,
        Err(refusal) => {
            report(&key, refusal);
            Stored::Unavailable
        }
    }
}

/// Drops whatever one key names, which a row that no longer has the secret needs.
///
/// The value the entry held comes back with it, so a caller whose own statement
/// then fails can put it back. `Err` means the entry is still there.
pub(crate) async fn forget(key: String) -> crate::Result<Option<String>> {
    if unavailable() {
        return Ok(None);
    }

    let held = match backend().get(&key) {
        Ok(held) => held,
        Err(refusal) => {
            report(&key, refusal);
            return Err(refused_error(&key));
        }
    };

    match backend().delete(&key) {
        Ok(()) => Ok(held),
        Err(refusal) => {
            report(&key, refusal);
            Err(refused_error(&key))
        }
    }
}

/// The secret one mark says the store holds.
///
/// An empty answer — the store holds nothing under the key — reads as an empty
/// secret, which asks for a new sign-in rather than failing. A store that does
/// not answer at all is an error: an emptied secret reads as a signed-out
/// account, and the export that hides secrets would have nothing left to hide.
pub(crate) async fn resolve(key: String) -> crate::Result<String> {
    match take(key).await {
        Stored::Value(value) => Ok(value),
        Stored::Missing => Ok(String::new()),
        Stored::Unavailable => Err(unreadable()),
    }
}

/// The failure a mark that names the store answers with when the store does not.
pub(crate) fn unreadable() -> crate::Error {
    crate::ErrorKind::OtherError(
        "The credential store is not answering; the account cannot be read right now"
            .to_string(),
    )
    .into()
}

/// The failure a secret the store will not drop answers with.
fn refused_error(key: &str) -> crate::Error {
    crate::ErrorKind::OtherError(format!(
        "The credential store would not drop the secret of {key}; nothing was removed, so it can be removed again"
    ))
    .into()
}

/// The store as one delete found it: what each dropped key held, so a row that
/// then fails to go away leaves the store the way it was.
///
/// Only a drop is undone. A secret a write has just stored is not put back: a row
/// states that the store holds its secret, not which secret, so a row left as it
/// was beside a newer secret is a row that still reads — while a restored older
/// token is one the sign-in that replaced it may already have spent.
#[derive(Default)]
pub(crate) struct Undo(Vec<(String, Option<String>)>);

impl Undo {
    /// Drops one entry, because nothing will name it afterwards, and keeps what
    /// it held.
    ///
    /// `required` is set for an entry the row's mark says the store holds: a
    /// store that will not drop it then fails the caller's write, so a row is
    /// never deleted out from under a secret that stays in the store.
    pub(crate) async fn drop(
        &mut self,
        key: &str,
        required: bool,
    ) -> crate::Result<()> {
        if required && unavailable() {
            return Err(refused_error(key));
        }

        match forget(key.to_string()).await {
            Ok(held) => {
                self.0.push((key.to_string(), held));
                Ok(())
            }
            Err(error) if required => Err(error),
            Err(error) => {
                tracing::warn!(
                    %key,
                    %error,
                    "The credential store would not drop an entry the row no longer names"
                );
                Ok(())
            }
        }
    }

    /// Puts the store back the way it was, undoing the latest change first.
    pub(crate) async fn restore(self) {
        for (key, held) in self.0.into_iter().rev() {
            let back = match held {
                Some(value) => keep(key.clone(), &value).await,
                None => forget(key.clone()).await.is_ok(),
            };
            if !back {
                tracing::error!(
                    %key,
                    "The credential store would not take a secret back after a write that failed"
                );
            }
        }
    }
}

/// Moves the secrets the account rows still carry into the store, and clears each
/// column once its secret is there.
///
/// Called at startup. It is idempotent — a row that was moved has nothing left in
/// its columns — and every step writes the store before the row, so an
/// interruption leaves a secret in both places rather than in neither.
#[cfg(test)]
pub(crate) async fn externalize(handle: &Handle) -> crate::Result<()> {
    let mut connection = handle.connection().await?;

    super::minecraft_users::externalize(&mut connection).await?;
    super::modrinth_users::externalize(&mut connection).await?;
    super::minecraft_device_tokens::externalize(&mut connection).await?;

    Ok(())
}

/// A system credential store.
///
/// The launcher reaches no other one: the backend here is the platform's own, and
/// only a test build substitutes another.
pub(crate) trait Backend: Send + Sync {
    fn set(&self, key: &str, value: &str) -> Result<(), Refused>;

    /// The value under `key`, or nothing when the store holds none.
    fn get(&self, key: &str) -> Result<Option<String>, Refused>;

    fn delete(&self, key: &str) -> Result<(), Refused>;
}

/// Why a store would not take part, in the words the platform gave.
///
/// `permanent` marks the answer a host without a credential store gives: only that
/// one is worth remembering, because a store that is merely busy or that dislikes
/// one key answers differently the next time.
pub(crate) struct Refused {
    reason: String,
    permanent: bool,
}

/// The platform's credential store.
#[cfg(not(test))]
struct System;

#[cfg(not(test))]
impl Backend for System {
    fn set(&self, key: &str, value: &str) -> Result<(), Refused> {
        entry(key)?.set_password(value).map_err(refused)
    }

    fn get(&self, key: &str) -> Result<Option<String>, Refused> {
        match entry(key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(refused(error)),
        }
    }

    fn delete(&self, key: &str) -> Result<(), Refused> {
        match entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(refused(error)),
        }
    }
}

/// A store that is asked for each secret once per run.
///
/// Release builds carry no stable code signature, so the macOS keychain treats
/// every update as a new application and asks for the login password on each
/// read of each item until the user picks "Always Allow". Account refreshes read
/// the same items again and again, which turns one prompt into a stream of them.
///
/// The lock only ever covers one map operation and is never held across the
/// store, whose answer can wait on the user. Only a value is remembered: a
/// missing entry costs no prompt, and a refusal has to be able to change.
#[cfg(any(target_os = "macos", test))]
struct Remembering<B> {
    store: B,
    known: Mutex<HashMap<String, String>>,
}

#[cfg(any(target_os = "macos", test))]
impl<B> Remembering<B> {
    fn new(store: B) -> Self {
        Self {
            store,
            known: Mutex::new(HashMap::new()),
        }
    }

    fn known(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.known.lock().unwrap_or_else(|error| error.into_inner())
    }
}

#[cfg(any(target_os = "macos", test))]
impl<B: Backend> Backend for Remembering<B> {
    fn set(&self, key: &str, value: &str) -> Result<(), Refused> {
        self.store.set(key, value)?;
        self.known().insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<String>, Refused> {
        if let Some(value) = self.known().get(key) {
            return Ok(Some(value.clone()));
        }
        let Some(value) = self.store.get(key)? else {
            return Ok(None);
        };
        // A write that landed during the read is newer than what was read.
        Ok(Some(
            self.known().entry(key.to_string()).or_insert(value).clone(),
        ))
    }

    fn delete(&self, key: &str) -> Result<(), Refused> {
        self.store.delete(key)?;
        self.known().remove(key);
        Ok(())
    }
}

#[cfg(not(test))]
fn entry(key: &str) -> Result<keyring::Entry, Refused> {
    // The data directory the run keeps its rows in is part of the name, so two
    // directories started from one build keep their secrets apart.
    keyring::Entry::new(&namespace(), key).map_err(refused)
}

/// The name this run's entries are stored under.
#[cfg(not(test))]
fn namespace() -> String {
    NAMESPACE.get().cloned().unwrap_or_else(base_identifier)
}

#[cfg(not(test))]
fn refused(error: keyring::Error) -> Refused {
    Refused {
        // A host with no credential store says so this way; a store that is
        // locked, busy or unhappy with one key says something else, and asking
        // again later is worth the call.
        permanent: matches!(error, keyring::Error::NoStorageAccess(_)),
        reason: error.to_string(),
    }
}

/// Reports a refusal once: a host without a credential store refuses every
/// secret, and the run needs to say so once rather than once per token.
fn report(key: &str, Refused { reason, permanent }: Refused) {
    if permanent {
        note_no_store();
    }
    if !REPORTED.swap(true, Ordering::Relaxed) {
        tracing::warn!(
            %key,
            %reason,
            "The system credential store is unavailable; new account credentials remain session-only"
        );
    }
}

#[cfg(test)]
fn backend() -> &'static dyn Backend {
    testing::backend()
}

#[cfg(all(not(test), target_os = "macos"))]
fn backend() -> &'static dyn Backend {
    static KEYCHAIN: std::sync::LazyLock<Remembering<System>> =
        std::sync::LazyLock::new(|| Remembering::new(System));
    &*KEYCHAIN
}

#[cfg(all(not(test), not(target_os = "macos")))]
fn backend() -> &'static dyn Backend {
    &System
}

/// The stores a test may put in place of the platform's own.
///
/// A test build reaches no real credential store: without a substitute every call
/// is refused, which is also what a host without one answers. The substitute is
/// per-thread, so a test that puts one in place leaves the tests running beside it
/// on that default.
#[cfg(test)]
pub(crate) mod testing {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::{Backend, NO_STORE, Refused};

    /// A store that holds its secrets in memory.
    #[derive(Default)]
    pub(crate) struct Memory {
        values: Mutex<HashMap<String, String>>,
        refuses_deletes: AtomicBool,
        refuses_reads: AtomicBool,
    }

    impl Memory {
        /// The secret under one key, for a test that has to look behind a read.
        pub(crate) fn value(&self, key: &str) -> Option<String> {
            self.lock().get(key).cloned()
        }

        /// Writes a secret the way another build would have left it.
        pub(crate) fn put(&self, key: &str, value: &str) {
            self.lock().insert(key.to_string(), value.to_string());
        }

        /// Every key the store holds, so a test can see what a move left behind.
        pub(crate) fn keys(&self) -> Vec<String> {
            self.lock().keys().cloned().collect()
        }

        /// Refuses to drop an entry, the way a keyring asking for money or for a
        /// screen that is not there does.
        pub(crate) fn refuse_deletes(&self) {
            self.refuses_deletes.store(true, Ordering::Relaxed);
        }

        pub(crate) fn refuse_reads(&self, refuse: bool) {
            self.refuses_reads.store(refuse, Ordering::Relaxed);
        }

        fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
            self.values
                .lock()
                .unwrap_or_else(|error| error.into_inner())
        }
    }

    impl Backend for Memory {
        fn set(&self, key: &str, value: &str) -> Result<(), Refused> {
            self.put(key, value);
            Ok(())
        }

        fn get(&self, key: &str) -> Result<Option<String>, Refused> {
            if self.refuses_reads.load(Ordering::Relaxed) {
                return Err(Refused {
                    reason: "credential store is locked".into(),
                    permanent: false,
                });
            }
            Ok(self.value(key))
        }

        fn delete(&self, key: &str) -> Result<(), Refused> {
            if self.refuses_deletes.load(Ordering::Relaxed) {
                // A store that is locked, not one that is missing: the next
                // call is worth making.
                return Err(Refused {
                    reason: "the keyring is locked".to_string(),
                    permanent: false,
                });
            }
            self.lock().remove(key);
            Ok(())
        }
    }

    /// A store that refuses every call, the way a host without one does.
    pub(crate) struct Refusing;

    impl Backend for Refusing {
        fn set(&self, _: &str, _: &str) -> Result<(), Refused> {
            Err(Refused {
                reason: "no credential store".to_string(),
                permanent: true,
            })
        }

        fn get(&self, _: &str) -> Result<Option<String>, Refused> {
            Err(Refused {
                reason: "no credential store".to_string(),
                permanent: true,
            })
        }

        fn delete(&self, _: &str) -> Result<(), Refused> {
            Err(Refused {
                reason: "no credential store".to_string(),
                permanent: true,
            })
        }
    }

    static REFUSING: Refusing = Refusing;

    thread_local! {
        /// The substitute this thread put in place, if any.
        static SUBSTITUTE: RefCell<Option<&'static (dyn Backend)>> =
            const { RefCell::new(None) };
    }

    pub(super) fn backend() -> &'static dyn Backend {
        SUBSTITUTE
            .with_borrow(|substitute| *substitute)
            .unwrap_or(&REFUSING)
    }

    /// A substitute in place on this thread for as long as the guard lives.
    pub(crate) struct Injection {
        memory: Option<&'static Memory>,
    }

    impl Injection {
        /// The store this injection put in place; no store means the host has
        /// none, which is what a test build starts from.
        pub(crate) fn store(&self) -> Option<&'static Memory> {
            self.memory
        }
    }

    /// Leaves this thread without a credential store.
    pub(crate) fn without_store() -> Injection {
        install(None);
        Injection { memory: None }
    }

    /// Puts a store that answers in place, which the test then reads back.
    pub(crate) fn with_store() -> Injection {
        let memory: &'static Memory = Box::leak(Box::new(Memory::default()));
        install(Some(memory));
        Injection {
            memory: Some(memory),
        }
    }

    /// The verdict on the store starts over with every substitute: the refusal a
    /// previous test in this thread saw must not silence this one.
    fn install(memory: Option<&'static Memory>) {
        NO_STORE.with(|flag| flag.set(false));
        let substitute: Option<&'static dyn Backend> = match memory {
            Some(memory) => Some(memory),
            None => None,
        };
        SUBSTITUTE.with_borrow_mut(|slot| *slot = substitute);
    }

    impl Drop for Injection {
        fn drop(&mut self) {
            install(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::testing::Memory;
    use super::{Backend, Refused, Remembering, base_identifier, namespace_of};

    /// A store that counts how often it is really asked for a value.
    #[derive(Default)]
    struct Counting {
        store: Memory,
        reads: AtomicUsize,
        refuses_reads: AtomicBool,
    }

    impl Backend for Counting {
        fn set(&self, key: &str, value: &str) -> Result<(), Refused> {
            self.store.set(key, value)
        }

        fn get(&self, key: &str) -> Result<Option<String>, Refused> {
            self.reads.fetch_add(1, Ordering::Relaxed);
            if self.refuses_reads.load(Ordering::Relaxed) {
                return Err(Refused {
                    reason: "the user cancelled the prompt".to_string(),
                    permanent: false,
                });
            }
            self.store.get(key)
        }

        fn delete(&self, key: &str) -> Result<(), Refused> {
            self.store.delete(key)
        }
    }

    fn remembering() -> Remembering<Counting> {
        Remembering::new(Counting::default())
    }

    fn reads(remembering: &Remembering<Counting>) -> usize {
        remembering.store.reads.load(Ordering::Relaxed)
    }

    fn read(remembering: &Remembering<Counting>, key: &str) -> Option<String> {
        remembering.get(key).ok().flatten()
    }

    #[test]
    fn a_secret_is_only_asked_for_once() {
        let store = remembering();
        store.store.store.put("token", "secret");

        assert_eq!(read(&store, "token").as_deref(), Some("secret"));
        assert_eq!(read(&store, "token").as_deref(), Some("secret"));
        assert_eq!(reads(&store), 1);
    }

    #[test]
    fn a_written_secret_replaces_the_remembered_one() {
        let store = remembering();
        store.store.store.put("token", "old");
        read(&store, "token");

        store.set("token", "new").map_err(|_| ()).unwrap();

        assert_eq!(read(&store, "token").as_deref(), Some("new"));
        assert_eq!(store.store.store.value("token").as_deref(), Some("new"));
        assert_eq!(reads(&store), 1);
    }

    #[test]
    fn a_deleted_secret_is_not_remembered() {
        let store = remembering();
        store.store.store.put("token", "secret");
        read(&store, "token");

        store.delete("token").map_err(|_| ()).unwrap();

        assert_eq!(read(&store, "token"), None);
        assert_eq!(reads(&store), 2);
    }

    #[test]
    fn a_delete_the_store_refuses_keeps_the_secret() {
        let store = remembering();
        store.store.store.put("token", "secret");
        read(&store, "token");
        store.store.store.refuse_deletes();

        assert!(store.delete("token").is_err());

        assert_eq!(read(&store, "token").as_deref(), Some("secret"));
    }

    #[test]
    fn a_refused_read_can_be_answered_later() {
        let store = remembering();
        store.store.store.put("token", "secret");
        store.store.refuses_reads.store(true, Ordering::Relaxed);
        assert!(store.get("token").is_err());

        store.store.refuses_reads.store(false, Ordering::Relaxed);

        assert_eq!(read(&store, "token").as_deref(), Some("secret"));
    }

    #[test]
    fn a_missing_entry_is_looked_up_again() {
        let store = remembering();
        assert_eq!(read(&store, "token"), None);

        store.store.store.put("token", "from another writer");

        assert_eq!(
            read(&store, "token").as_deref(),
            Some("from another writer")
        );
    }

    /// Two data directories never share the entries that hold their secrets, and
    /// neither puts its own path into the name.
    #[test]
    fn a_data_directory_names_its_own_entries() {
        let release = Path::new("/home/player/.local/share/axolotl");
        let branch = Path::new("/home/player/.local/share/axolotl-branch");

        assert_eq!(namespace_of(release), namespace_of(release));
        assert_ne!(namespace_of(release), namespace_of(branch));
        assert!(
            namespace_of(release).starts_with(&base_identifier()),
            "the identifier stays in front, so the service is recognisable"
        );
        for directory in [release, branch] {
            let name = namespace_of(directory);
            assert!(
                !name.contains("player") && !name.contains('/'),
                "the name says nothing about where the directory is: {name}"
            );
        }
    }
}
