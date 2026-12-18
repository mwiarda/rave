//! Web Push: notifications that reach a browser or installed app while Rav is
//! not open.
//!
//! - VAPID (RFC 8292): the server signs each push with its own P-256 key, kept
//!   in `data_dir/vapid.key` and generated on first start. Browsers subscribe
//!   with the public half (`GET /api/push/key`).
//! - Message encryption (RFC 8291, `aes128gcm`): the payload is encrypted for
//!   the subscribing browser, so the push service (Google, Mozilla, Apple)
//!   only carries ciphertext.
//! - Subscriptions are kept in each user's database (`push_subscriptions`);
//!   which users have any is kept in memory, read once at startup. A
//!   subscription the push service reports gone (404/410) is dropped.
//!   Subscriptions from before (`data_dir/<user_hash>/push.json`) are moved
//!   into the database at startup; the file is deleted once they are stored.
//!
//! - Devices running the Android app get the same payloads through the push
//!   relay (see `crate::native_push`), encrypted the same way for the app's
//!   own key pair and padded to a fixed size; they are stored next to the
//!   subscriptions (`native_push_devices`) and count as push devices.
//!
//! Pushes are sent for new mail in INBOX (after filtering) and for new mail in
//! the other folders picked under Notifications, when notifications are on.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use base64::Engine;
use hkdf::Hkdf;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::Generate;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::{PublicKey, SecretKey};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2_10::Sha256;
use tokio::sync::Mutex;

use crate::db;
use crate::realtime::events::MailEvent;

/// More new messages than this in one sync of a folder is a first load or a
/// bulk move, not mail to be told about.
const MAX_PUSH_COUNT: u32 = 20;

pub struct WebPush {
    store: PushStore,
    vapid: SigningKey,
    /// Uncompressed public key, base64url: the browser's `applicationServerKey`.
    public_key_b64: String,
    subject: String,
    client: reqwest::Client,
    /// The push relay for app devices (NATIVE_PUSH_RELAY), when set.
    native: Option<crate::native_push::Relay>,
    db_pool_manager: Arc<db::pool::DbPoolManager>,
    /// When a push last reached at least one device of each user (Unix
    /// seconds, since the server started).
    last_sent: std::sync::Mutex<std::collections::HashMap<String, i64>>,
    /// Badge-only pushes to app devices, per user.
    badges: std::sync::Mutex<std::collections::HashMap<String, crate::native_push::BadgeState>>,
}

static GLOBAL: OnceLock<Arc<WebPush>> = OnceLock::new();

/// Set up Web Push at startup (moves subscriptions from old `push.json`
/// files into the users' databases first).
pub async fn init(
    data_dir: &str,
    subject: String,
    native_relay: Option<String>,
    db_pool_manager: Arc<db::pool::DbPoolManager>,
) -> Result<(), String> {
    let secret = crate::link_proxy::load_or_create_key_file(data_dir, "vapid.key")?;
    let secret = SecretKey::from_slice(&secret).map_err(|_| "vapid.key is not a valid P-256 key".to_string())?;
    let client = crate::net_guard::guarded_client()
        .timeout(Duration::from_secs(15))
        .https_only(true)
        .build()
        .map_err(|e| format!("Web Push HTTP client: {e}"))?;
    let native = match native_relay {
        Some(url) => {
            let relay = crate::native_push::Relay::new(&url, crate::native_push::TIMEOUT)?;
            tracing::info!(relay = %url, "Native push: on");
            Some(relay)
        }
        None => None,
    };
    let store = PushStore::new(data_dir, Arc::clone(&db_pool_manager));
    store.load_all().await;
    let _ = GLOBAL.set(Arc::new(WebPush::with_parts(store, secret, subject, client, native, db_pool_manager)));
    Ok(())
}

pub fn global() -> Option<&'static Arc<WebPush>> {
    GLOBAL.get()
}

/// A browser's push subscription, as `PushSubscription.toJSON()` gives it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Subscription {
    pub endpoint: String,
    pub keys: SubscriptionKeys,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubscriptionKeys {
    pub p256dh: String,
    pub auth: String,
}

/// What the service worker (or the app) gets (encrypted) and shows.
#[derive(Debug, Clone, Default, Serialize)]
struct Payload {
    title: String,
    body: String,
    /// One notification per folder: a newer one replaces the older.
    tag: String,
    /// The view to open on click, e.g. `#/mail/INBOX/123`.
    hash: String,
    /// Large and status-bar icons, when not the mail ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    badge: Option<String>,
    /// "reminder" for calendar reminders: the service worker words the body
    /// from `start` in the device's time zone.
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<String>,
    /// The unread count (as `/api/badge` counts it) for the app's icon
    /// badge: on mail pushes and `badge` pushes.
    #[serde(skip_serializing_if = "Option::is_none")]
    unread: Option<u32>,
    /// How many new mails this push announces (mail pushes): the service
    /// worker and the app add it up while the notification is showing ("3 new
    /// emails"), apart from `unread`, which counts all unread for the badge.
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
    /// Browsers show it without a sound (the user's notification sound is
    /// off). Never sent to the app: it follows the phone's channel settings.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    silent: bool,
    /// The sender's picture (`crate::push_images`, a signed path on this
    /// server, about 96 px), when pictures in notifications are on.
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar: Option<String>,
    /// A chat picture's thumbnail (signed path, about 320 px), when pictures
    /// are on and the message could be previewed.
    #[serde(skip_serializing_if = "Option::is_none")]
    image: Option<String>,
    /// Chat: who wrote, as the app's conversation shows them.
    #[serde(skip_serializing_if = "Option::is_none")]
    sender: Option<String>,
    /// Chat: a short key for the sender (see [`short_key`]), so the app tells
    /// two people of the same name apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    sender_key: Option<String>,
    /// Chat: the room's name (the conversation's title in a group).
    #[serde(skip_serializing_if = "Option::is_none")]
    room: Option<String>,
    /// Chat: a short key for the room ([`short_key`]); badge pushes list
    /// the keys of rooms still unread in `rooms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    room_key: Option<String>,
    /// Chat: a group conversation (not one person).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    group: bool,
    /// Badge pushes: the keys of the chat rooms that still count as unread,
    /// so the app can remove the notifications of rooms read elsewhere.
    /// Left out when not known (or too many to list): nothing is removed.
    #[serde(skip_serializing_if = "Option::is_none")]
    rooms: Option<Vec<String>>,
}

/// Where subscriptions are kept: each user's database, plus the set of users
/// with at least one (read once at startup, kept up to date on every change),
/// so finding who to push to does not open every database.
struct PushStore {
    data_dir: PathBuf,
    db: Arc<db::pool::DbPoolManager>,
    subscribed: std::sync::Mutex<HashSet<String>>,
    /// Serialises changes, so the set follows the databases.
    write_lock: Mutex<()>,
}

const LEGACY_FILE: &str = "push.json";

impl PushStore {
    fn new(data_dir: &str, db: Arc<db::pool::DbPoolManager>) -> Self {
        Self {
            data_dir: PathBuf::from(data_dir),
            db,
            subscribed: std::sync::Mutex::new(HashSet::new()),
            write_lock: Mutex::new(()),
        }
    }

    /// Move old subscription files into the databases and note which users
    /// have subscriptions.
    async fn load_all(&self) {
        let data_dir = self.data_dir.to_string_lossy().into_owned();
        for user in db::pool::users_with_db(&data_dir) {
            if let Err(e) = self.migrate_file(&user).await {
                tracing::warn!(error = %e, "Web Push: could not move push.json into the database, kept");
            }
            match db::pool::with_user_db(&self.db, &user, db::push::count_subscriptions).await {
                Ok(0) => {}
                Ok(_) => {
                    self.subscribed.lock().unwrap().insert(user);
                }
                Err(e) => tracing::warn!(error = %e, "Web Push: could not read subscriptions"),
            }
        }
        tracing::info!(users = self.subscribed.lock().unwrap().len(), "Web Push: subscriptions loaded");
    }

    /// Store the subscriptions of `data_dir/<user>/push.json` and delete the
    /// file once they are committed. A crash before the commit leaves the
    /// file for the next start; one after it stores the same rows again.
    async fn migrate_file(&self, user_hash: &str) -> Result<(), String> {
        let path = self.data_dir.join(user_hash).join(LEGACY_FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("read {LEGACY_FILE}: {e}")),
        };
        let subs: Vec<Subscription> = serde_json::from_str(&text).map_err(|e| format!("parse {LEGACY_FILE}: {e}"))?;
        let count = subs.len();
        db::pool::with_user_db(&self.db, user_hash, move |conn| {
            db::push::durable_transaction(conn, |c| subs.iter().try_for_each(|s| db::push::upsert_subscription(c, &s.to_row())))
        })
        .await?;
        std::fs::remove_file(&path).map_err(|e| format!("delete {LEGACY_FILE}: {e}"))?;
        tracing::info!(subscriptions = count, "Web Push: push.json moved into the database");
        Ok(())
    }

    fn users(&self) -> Vec<String> {
        let mut users: Vec<String> = self.subscribed.lock().unwrap().iter().cloned().collect();
        users.sort();
        users
    }

    fn has(&self, user_hash: &str) -> bool {
        self.subscribed.lock().unwrap().contains(user_hash)
    }

    /// The user's subscriptions and app devices (none when the database
    /// cannot be read).
    async fn list(&self, user_hash: &str) -> Devices {
        if !self.has(user_hash) {
            return Devices::default();
        }
        let read = |c: &rusqlite::Connection| Ok((db::push::list_subscriptions(c)?, db::push::list_native(c)?));
        match db::pool::with_user_db(&self.db, user_hash, read).await {
            Ok((web, native)) => Devices { web: web.into_iter().map(Subscription::from_row).collect(), native },
            Err(e) => {
                tracing::warn!(error = %e, "Web Push: could not read subscriptions");
                Devices::default()
            }
        }
    }

    /// Add or refresh an app device; returns how many older devices were
    /// dropped to stay within the cap.
    async fn add_native(&self, user_hash: &str, device: db::push::NativeDeviceRow) -> Result<usize, String> {
        let _guard = self.write_lock.lock().await;
        let now = chrono::Utc::now().timestamp();
        let evicted = db::pool::with_user_db(&self.db, user_hash, move |c| db::push::upsert_native(c, &device, now))
            .await
            .map_err(|e| format!("push store: {e}"))?;
        self.subscribed.lock().unwrap().insert(user_hash.to_string());
        Ok(evicted)
    }

    /// The relay said an app device's ref is no good: note it, and drop the
    /// device once that has lasted [`crate::native_push::GONE_GRACE_SECS`].
    /// Returns whether it was dropped.
    async fn native_gone(&self, user_hash: &str, device_id: &str, push_ref: &str, now: i64) -> Result<bool, String> {
        let since = {
            let _guard = self.write_lock.lock().await;
            let (id, r) = (device_id.to_string(), push_ref.to_string());
            db::pool::with_user_db(&self.db, user_hash, move |c| db::push::mark_native_gone(c, &id, &r, now))
                .await
                .map_err(|e| format!("push store: {e}"))?
        };
        match since {
            Some(since) if now - since >= crate::native_push::GONE_GRACE_SECS => {
                self.remove_native(user_hash, device_id, Some(push_ref)).await?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// A push reached an app device that was marked gone: not gone after all.
    async fn native_back(&self, user_hash: &str, device_id: &str) -> Result<(), String> {
        let _guard = self.write_lock.lock().await;
        let id = device_id.to_string();
        db::pool::with_user_db(&self.db, user_hash, move |c| db::push::clear_native_gone(c, &id))
            .await
            .map_err(|e| format!("push store: {e}"))
    }

    /// Remove an app device (only while it has `push_ref`, when given).
    async fn remove_native(&self, user_hash: &str, device_id: &str, push_ref: Option<&str>) -> Result<(), String> {
        let _guard = self.write_lock.lock().await;
        if !self.has(user_hash) {
            return Ok(());
        }
        let (device_id, push_ref) = (device_id.to_string(), push_ref.map(str::to_string));
        let left = db::pool::with_user_db(&self.db, user_hash, move |c| match &push_ref {
            Some(r) => db::push::delete_native_ref(c, &device_id, r),
            None => db::push::delete_native(c, &device_id),
        })
        .await
        .map_err(|e| format!("push store: {e}"))?;
        if left == 0 {
            self.subscribed.lock().unwrap().remove(user_hash);
        }
        Ok(())
    }

    async fn add(&self, user_hash: &str, sub: Subscription) -> Result<(), String> {
        let _guard = self.write_lock.lock().await;
        let row = sub.to_row();
        db::pool::with_user_db(&self.db, user_hash, move |c| db::push::upsert_subscription(c, &row))
            .await
            .map_err(|e| format!("push store: {e}"))?;
        self.subscribed.lock().unwrap().insert(user_hash.to_string());
        Ok(())
    }

    async fn remove(&self, user_hash: &str, endpoint: &str) -> Result<(), String> {
        let _guard = self.write_lock.lock().await;
        if !self.has(user_hash) {
            return Ok(());
        }
        let endpoint = endpoint.to_string();
        let left = db::pool::with_user_db(&self.db, user_hash, move |c| db::push::delete_subscription(c, &endpoint))
            .await
            .map_err(|e| format!("push store: {e}"))?;
        if left == 0 {
            self.subscribed.lock().unwrap().remove(user_hash);
        }
        Ok(())
    }

    async fn remove_all(&self, user_hash: &str) {
        let _guard = self.write_lock.lock().await;
        if !self.has(user_hash) {
            return;
        }
        match db::pool::with_user_db(&self.db, user_hash, db::push::delete_all_subscriptions).await {
            Ok(()) => {
                self.subscribed.lock().unwrap().remove(user_hash);
            }
            Err(e) => tracing::warn!(error = %e, "Web Push: could not remove subscriptions"),
        }
    }
}

/// Where a user's pushes go: browsers, and devices running the app.
#[derive(Debug, Default)]
struct Devices {
    web: Vec<Subscription>,
    native: Vec<db::push::NativeDeviceRow>,
}

impl Devices {
    fn is_empty(&self) -> bool {
        self.web.is_empty() && self.native.is_empty()
    }

    fn len(&self) -> usize {
        self.web.len() + self.native.len()
    }
}

/// Why an app device was not registered.
#[derive(Debug, PartialEq)]
pub enum RegisterError {
    /// The relay says the ref is no good (`invalid_ref`, `unknown_ref`).
    Ref(&'static str),
    Other(String),
}

impl From<String> for RegisterError {
    fn from(e: String) -> Self {
        RegisterError::Other(e)
    }
}

impl std::fmt::Display for RegisterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // The code as a whole word: the app looks for it.
            RegisterError::Ref(code) => write!(f, "{code}: the push relay does not accept this push_ref; register a new token"),
            RegisterError::Other(e) => f.write_str(e),
        }
    }
}

/// What came of one push to one device.
enum Outcome {
    Sent,
    NativeSent,
    WebGone(String),
    NativeGone(String, String),
    /// Sent to an app device that was marked gone.
    NativeBack(String),
    Failed,
}

impl Subscription {
    fn to_row(&self) -> db::push::PushSubscriptionRow {
        db::push::PushSubscriptionRow {
            endpoint: self.endpoint.clone(),
            p256dh: self.keys.p256dh.clone(),
            auth: self.keys.auth.clone(),
        }
    }

    fn from_row(row: db::push::PushSubscriptionRow) -> Self {
        Subscription { endpoint: row.endpoint, keys: SubscriptionKeys { p256dh: row.p256dh, auth: row.auth } }
    }
}

impl WebPush {
    fn with_parts(
        store: PushStore,
        secret: SecretKey,
        subject: String,
        client: reqwest::Client,
        native: Option<crate::native_push::Relay>,
        db_pool_manager: Arc<db::pool::DbPoolManager>,
    ) -> Self {
        let public = secret.public_key().to_sec1_point(false);
        WebPush {
            store,
            vapid: SigningKey::from(secret),
            public_key_b64: B64.encode(public.as_bytes()),
            subject,
            client,
            native,
            db_pool_manager,
            last_sent: std::sync::Mutex::new(std::collections::HashMap::new()),
            badges: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Whether app devices can get push (NATIVE_PUSH_RELAY is set).
    pub fn native_enabled(&self) -> bool {
        self.native.is_some()
    }

    /// Add or refresh a device running the app (the same `device_id`
    /// replaces its ref, keys and name; the same ref under another id
    /// replaces that row; beyond 10 devices the one registered longest ago is
    /// dropped). The relay is asked first whether the ref works: when it
    /// answers `invalid_ref`/`unknown_ref` the registration is refused with
    /// that code in the message ([`RegisterError::Ref`]), so the app
    /// registers a fresh token.
    pub async fn register_native(&self, user_hash: &str, device: db::push::NativeDeviceRow) -> Result<(), RegisterError> {
        crate::native_push::validate(&device)?;
        decode_key(&device.auth, 16)?;
        PublicKey::from_sec1_bytes(&decode_key(&device.p256dh, 65)?).map_err(|_| "p256dh is not a P-256 point".to_string())?;
        if let Some(relay) = &self.native {
            match relay.check(&device.push_ref).await {
                crate::native_push::CheckResult::Ok => {}
                crate::native_push::CheckResult::Gone(code) => return Err(RegisterError::Ref(code)),
                crate::native_push::CheckResult::Unknown(e) => {
                    tracing::warn!(error = %e, "Native push: the relay could not check a new device's ref; registering it anyway");
                }
            }
        }
        let evicted = self.store.add_native(user_hash, device).await.map_err(RegisterError::Other)?;
        if evicted > 0 {
            tracing::info!(evicted, "Native push: device limit reached, the device registered longest ago was dropped");
        }
        Ok(())
    }

    /// Stop push to a device running the app.
    pub async fn unregister_native(&self, user_hash: &str, device_id: &str) -> Result<(), String> {
        self.store.remove_native(user_hash, device_id, None).await
    }

    /// Users with at least one push subscription.
    pub fn subscribed_users(&self) -> Vec<String> {
        self.store.users()
    }

    /// Whether the user has at least one push subscription.
    pub fn has_subscriptions(&self, user_hash: &str) -> bool {
        self.store.has(user_hash)
    }

    /// When a push last reached one of the user's devices, if known.
    pub fn last_sent(&self, user_hash: &str) -> Option<i64> {
        self.last_sent.lock().unwrap().get(user_hash).copied()
    }

    pub fn public_key(&self) -> &str {
        &self.public_key_b64
    }

    /// Add or refresh a subscription (the same endpoint replaces the old keys).
    pub async fn subscribe(&self, user_hash: &str, sub: Subscription) -> Result<(), String> {
        if !sub.endpoint.starts_with("https://") {
            return Err("push endpoint must be https".into());
        }
        decode_key(&sub.keys.p256dh, 65)?;
        decode_key(&sub.keys.auth, 16)?;
        self.store.add(user_hash, sub).await
    }

    pub async fn unsubscribe(&self, user_hash: &str, endpoint: &str) -> Result<(), String> {
        self.store.remove(user_hash, endpoint).await
    }

    /// Remove every subscription of the user (the last session signed out).
    pub async fn unsubscribe_all(&self, user_hash: &str) {
        self.badges.lock().unwrap().remove(user_hash);
        self.store.remove_all(user_hash).await
    }

    /// Decide whether an event is mail to tell the user about, and if so push
    /// it to all their subscriptions in the background.
    pub fn on_event(self: &Arc<Self>, user_hash: &str, event: &MailEvent) {
        // A room read here or on another device: the app's badge follows,
        // and its notification for the room goes (the badge push lists the
        // rooms still unread).
        #[cfg(feature = "matrix")]
        if let MailEvent::ChatRoomUpdate { room } = event {
            if room_read(room) {
                self.schedule_badge(user_hash);
            }
            return;
        }
        // A bridge login step, a reaction or typing changes no count.
        #[cfg(feature = "matrix")]
        if matches!(event, MailEvent::ChatBridgeLogin { .. } | MailEvent::ChatTimelineChange { .. } | MailEvent::ChatTimelineFresh { .. } | MailEvent::ChatTyping { .. }) {
            return;
        }
        // A board's notice is pushed on its own (push_task).
        if matches!(event, MailEvent::TaskNotify { .. }) {
            return;
        }
        // Anything that may change the unread count: the app's badge follows.
        if !matches!(event, MailEvent::OutboxStateChanged { .. } | MailEvent::JobProgress { .. } | MailEvent::FilesChanged { .. } | MailEvent::NotebookChanged { .. }) {
            self.schedule_badge(user_hash);
        }
        let (folder, count, sender, subject, uid, email) = match event {
            MailEvent::NewMail { folder, count, latest_sender, latest_subject, latest_from_name, latest_uid } => (
                folder.clone(),
                *count,
                latest_from_name.clone().or_else(|| latest_sender.clone()),
                latest_subject.clone(),
                *latest_uid,
                latest_sender.clone(),
            ),
            // INBOX is announced by NewMail, after filtering.
            MailEvent::FolderStateChanged { folder, count, latest_sender, latest_subject, latest_uid } if folder != "INBOX" => {
                (folder.clone(), *count, latest_sender.clone(), latest_subject.clone(), *latest_uid, latest_sender.clone())
            }
            _ => return,
        };
        if count == 0 || count > MAX_PUSH_COUNT || crate::folder_kind::is_excluded(user_hash, &folder) {
            return;
        }
        let this = Arc::clone(self);
        let user_hash = user_hash.to_string();
        tokio::spawn(async move {
            if let Err(e) = this.notify(&user_hash, MailNews { folder, count, sender, subject, uid, email }).await {
                tracing::warn!(error = %e, "Web Push failed");
            }
        });
    }

    async fn notify(&self, user_hash: &str, news: MailNews) -> Result<(), String> {
        let MailNews { folder, count, sender, subject, uid, email } = news;
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let prefs = db::pool::with_user_db(&self.db_pool_manager, user_hash, |conn| {
            db::notification_preferences::get_preferences(conn)
        })
        .await
        .map_err(|e| format!("DB error: {e}"))?;
        if !prefs.enabled || !prefs.folders.contains(&folder) {
            return Ok(());
        }

        let mut payload = build_payload(&folder, count, sender.as_deref(), subject.as_deref(), uid);
        payload.unread = self.unread(user_hash).await;
        payload.silent = !prefs.sound;
        if prefs.pictures && let Some(email) = email.as_deref().and_then(crate::avatars::normalize_email) {
            payload.avatar = self.mail_avatar(user_hash, email).await;
        }
        self.deliver(user_hash, &subs, &payload).await
    }

    /// The signed path of a mail sender's picture, when sender images are on
    /// (server and user) and the cache already has one or the delivery
    /// lookup finds one in time (new mail's senders are looked up as it
    /// syncs, so it usually is cached by now).
    async fn mail_avatar(&self, user_hash: &str, email: String) -> Option<String> {
        let service = crate::avatars::global()?;
        let list = db::pool::with_user_db(&self.db_pool_manager, user_hash, db::display_preferences::sender_images).await.ok()?;
        let sources = crate::avatars::Sources::from_list(&list);
        if !sources.any() {
            return None;
        }
        let answer = tokio::time::timeout(MAIL_AVATAR_WAIT, service.lookup(user_hash, &email, sources, crate::avatars::When::Delivery)).await.ok()?;
        match answer {
            crate::avatars::Answer::Image { .. } => crate::push_images::sign(user_hash, &crate::push_images::Target::MailAvatar { email }),
            _ => None,
        }
    }

    /// The app badge's count: unread mail, and with chat unread chat
    /// messages too (one number, as the web app's tab title and app badge).
    async fn unread(&self, user_hash: &str) -> Option<u32> {
        crate::unread_badge::unread(&self.db_pool_manager, user_hash)
            .await
            .inspect_err(|e| tracing::debug!(error = %e, "Push: could not count unread mail"))
            .ok()
            .map(crate::unread_badge::Unread::total)
    }

    /// The unread count may have changed: unless one is already waiting,
    /// schedule a badge-only push to the user's app devices (see
    /// [`crate::native_push::BadgeState`] for when it goes).
    fn schedule_badge(self: &Arc<Self>, user_hash: &str) {
        if self.native.is_none() || !self.store.has(user_hash) {
            return;
        }
        let at = {
            let mut badges = self.badges.lock().unwrap();
            let state = badges.entry(user_hash.to_string()).or_default();
            if state.pending {
                return;
            }
            state.pending = true;
            state.due(std::time::Instant::now())
        };
        let this = Arc::clone(self);
        let user_hash = user_hash.to_string();
        tokio::spawn(async move {
            tokio::time::sleep_until(tokio::time::Instant::from_std(at)).await;
            if let Err(e) = this.push_badge(&user_hash).await {
                tracing::warn!(error = %e, "Badge push failed");
            }
        });
    }

    /// Send the current unread count to the user's app devices (never to
    /// browsers: they count for themselves), if it is not what they last got.
    async fn push_badge(self: &Arc<Self>, user_hash: &str) -> Result<(), String> {
        if let Some(state) = self.badges.lock().unwrap().get_mut(user_hash) {
            // Changes from now on schedule another one.
            state.pending = false;
        }
        let devices = Devices { web: Vec::new(), native: self.store.list(user_hash).await.native };
        if devices.native.is_empty() {
            return Ok(());
        }
        let enabled = db::pool::with_user_db(&self.db_pool_manager, user_hash, |conn| {
            db::notification_preferences::get_preferences(conn).map(|p| p.enabled)
        })
        .await
        .unwrap_or(true);
        if !enabled {
            return Ok(());
        }
        let Some((n, rooms)) = self.unread_and_rooms(user_hash).await else { return Ok(()) };
        {
            let mut badges = self.badges.lock().unwrap();
            let state = badges.entry(user_hash.to_string()).or_default();
            if !state.wanted(n) {
                return Ok(());
            }
            let now = std::time::Instant::now();
            if state.too_soon(now) {
                drop(badges);
                self.schedule_badge(user_hash);
                return Ok(());
            }
            state.attempted(now);
        }
        self.deliver(user_hash, &devices, &badge_payload(n, rooms)).await
    }

    /// [`Self::unread`], and the keys of the chat rooms that count in it
    /// (None without chat, or when there are too many to list).
    async fn unread_and_rooms(&self, user_hash: &str) -> Option<(u32, Option<Vec<String>>)> {
        let (unread, rooms) = crate::unread_badge::unread_with_rooms(&self.db_pool_manager, user_hash)
            .await
            .inspect_err(|e| tracing::debug!(error = %e, "Push: could not count unread mail"))
            .ok()?;
        let keys = rooms.filter(|r| r.len() <= MAX_BADGE_ROOMS).map(|r| r.iter().map(|id| short_key(id)).collect());
        Some((unread.total(), keys))
    }

    /// Whether the user's notifications are on and make a sound. Unreadable
    /// preferences count as on, with sound (a database hiccup should not
    /// silence anything).
    async fn enabled_and_sound(&self, user_hash: &str) -> (bool, bool) {
        db::pool::with_user_db(&self.db_pool_manager, user_hash, |conn| {
            db::notification_preferences::get_preferences(conn).map(|p| (p.enabled, p.sound))
        })
        .await
        .unwrap_or((true, true))
    }

    /// Push a calendar reminder to all of a user's subscriptions (when
    /// notifications are on).
    pub async fn push_reminder(&self, user_hash: &str, r: &crate::calendar::reminders::DueReminder) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        self.deliver(user_hash, &subs, &reminder_payload(r, sound)).await
    }

    /// The reminders over the per-minute cap
    /// ([`crate::calendar::reminders::MAX_PUSHES_PER_TICK`]) as one push:
    /// "And N more reminders", opening the calendar.
    pub async fn push_more_reminders(&self, user_hash: &str, more: usize, now: i64) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        self.deliver(user_hash, &subs, &more_reminders_payload(more, now, sound)).await
    }

    /// A snoozed conversation is back (when notifications are on): "Snoozed:
    /// <subject>", opening the message where it now is.
    pub async fn push_snoozed(&self, user_hash: &str, group_id: &str, folder: &str, uid: Option<u32>, subject: &str) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        let mut payload = snoozed_payload(group_id, folder, uid, subject);
        payload.unread = self.unread(user_hash).await;
        payload.silent = !sound;
        self.deliver(user_hash, &subs, &payload).await
    }

    /// A sent message without a reply is back (follow-up reminder, when
    /// notifications are on): "No reply: <subject>", opening it in the inbox.
    pub async fn push_follow_up(&self, user_hash: &str, id: &str, uid: Option<u32>, subject: &str, days: i64) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        let mut payload = follow_up_payload(id, uid, subject, days);
        payload.unread = self.unread(user_hash).await;
        payload.silent = !sound;
        self.deliver(user_hash, &subs, &payload).await
    }

    /// A chat message the user's push rules say to notify about (feature
    /// `matrix`): "<sender> in <room>", a short preview of the text when it
    /// was decrypted, one notification per room, kind `chat`; with pictures
    /// on, the sender's avatar and a picture's thumbnail ([`chat_payload`]).
    /// Not when notifications, chat notifications or those of the room's
    /// network (`None`: a Matrix room not bridged) or of all its network
    /// `logins` are off. (A room that is off or snoozed never gets here.)
    #[cfg(feature = "matrix")]
    pub async fn push_chat(&self, user_hash: &str, msg: &ChatPush<'_>, source: ChatSource<'_>) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            tracing::debug!("Chat push: no devices");
            return Ok(());
        }
        let prefs = db::pool::with_user_db(&self.db_pool_manager, user_hash, db::notification_preferences::get_preferences)
            .await
            .map_err(|e| format!("DB error: {e}"))?;
        if !prefs.chat_notifies(source.network, source.logins) {
            tracing::debug!(network = source.network.unwrap_or("matrix"), "Chat push: off in the settings");
            return Ok(());
        }
        let sign = |t: &crate::push_images::Target| crate::push_images::sign(user_hash, t);
        let mut payload = chat_payload(msg, prefs.pictures, &sign);
        payload.unread = self.unread(user_hash).await;
        payload.silent = !prefs.sound;
        self.deliver(user_hash, &subs, &payload).await
    }

    /// Something on a shared board that concerns the user (an assignment, a
    /// comment on their card, a mention): kind `task`, one notification per
    /// card, opening it. Not when notifications are off.
    #[cfg_attr(not(feature = "matrix"), allow(dead_code))]
    pub async fn push_task(&self, user_hash: &str, list_id: i64, task_id: &str, title: &str, body: &str) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        let payload = Payload {
            title: clip_chars(title, 120),
            body: clip_chars(body, 200),
            tag: format!("rav-task-{task_id}"),
            hash: format!("#/tasks/{list_id}/{}", urlencoding_component(task_id)),
            icon: None,
            badge: None,
            kind: Some("task".to_string()),
            start: None,
            location: None,
            unread: None,
            count: None,
            silent: !sound,
            ..Default::default()
        };
        self.deliver(user_hash, &subs, &payload).await
    }

    /// A bundle of changes on a shared board (`crate::tasks::digest`): opens
    /// the board.
    #[cfg_attr(not(feature = "matrix"), allow(dead_code))]
    pub async fn push_board(&self, user_hash: &str, list_id: i64, title: &str, body: &str) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        let payload = Payload {
            title: clip_chars(title, 120),
            body: clip_chars(body, 200),
            tag: format!("rav-board-{list_id}"),
            hash: format!("#/tasks/{list_id}"),
            icon: None,
            badge: None,
            kind: Some("task".to_string()),
            start: None,
            location: None,
            unread: None,
            count: None,
            silent: !sound,
            ..Default::default()
        };
        self.deliver(user_hash, &subs, &payload).await
    }

    /// A notice about the user's own settings (when notifications are on),
    /// e.g. a webhook turned off after repeated failures; `hash` is the page
    /// it opens.
    pub async fn push_notice(&self, user_hash: &str, tag: &str, title: &str, body: &str, hash: &str) -> Result<(), String> {
        let subs = self.store.list(user_hash).await;
        if subs.is_empty() {
            return Ok(());
        }
        let (enabled, sound) = self.enabled_and_sound(user_hash).await;
        if !enabled {
            return Ok(());
        }
        let payload = Payload {
            title: clip_chars(title, 120),
            body: clip_chars(body, 200),
            tag: tag.to_string(),
            hash: hash.to_string(),
            icon: None,
            badge: None,
            kind: Some("notice".to_string()),
            start: None,
            location: None,
            unread: None,
            count: None,
            silent: !sound,
            ..Default::default()
        };
        self.deliver(user_hash, &subs, &payload).await
    }

    /// A test notification to all of the user's devices (Settings → Notifications),
    /// stamped with the send time so delivery delay can be measured.
    pub async fn push_test(&self, user_hash: &str) -> Result<usize, String> {
        let subs = self.store.list(user_hash).await;
        let (_, sound) = self.enabled_and_sound(user_hash).await;
        let sent = chrono::Utc::now();
        let payload = Payload {
            title: "Rave test notification".to_string(),
            body: format!("Sent {} UTC", sent.format("%H:%M:%S")),
            tag: "rav-test".to_string(),
            hash: "#/settings/notifications".to_string(),
            icon: None,
            badge: None,
            kind: Some("test".to_string()),
            start: None,
            location: None,
            unread: None,
            count: None,
            silent: !sound,
            ..Default::default()
        };
        self.deliver(user_hash, &subs, &payload).await?;
        tracing::info!(devices = subs.len(), sent = %sent.to_rfc3339(), "Test push sent");
        Ok(subs.len())
    }

    /// Push to every device at once (one slow push service or relay does not
    /// hold up the others), then drop the ones reported gone.
    async fn deliver(&self, user_hash: &str, devices: &Devices, payload: &Payload) -> Result<(), String> {
        let body = fit_web(payload).map_err(|e| e.to_string())?;
        let native_plain = match &self.native {
            Some(_) if !devices.native.is_empty() => fit_native(payload).ok_or("push payload does not fit")?,
            _ => Vec::new(),
        };
        let mut sends: Vec<std::pin::Pin<Box<dyn std::future::Future<Output = Outcome> + Send + '_>>> = Vec::new();
        for sub in &devices.web {
            let body = &body;
            sends.push(Box::pin(async move {
                match self.send(sub, body).await {
                    Ok(()) => Outcome::Sent,
                    Err(SendError::Gone) => Outcome::WebGone(sub.endpoint.clone()),
                    Err(SendError::Other(e)) => {
                        tracing::warn!(error = %e, "Web Push to one subscription failed");
                        Outcome::Failed
                    }
                }
            }));
        }
        if let Some(relay) = &self.native
            && !devices.native.is_empty()
        {
            let kind = crate::native_push::kind_for(payload.kind.as_deref());
            for device in &devices.native {
                let plain = &native_plain;
                sends.push(Box::pin(async move { self.send_native(relay, device, kind, plain).await }));
            }
        }
        let mut sent = false;
        let mut native_sent = false;
        for outcome in futures::future::join_all(sends).await {
            match outcome {
                Outcome::Sent => sent = true,
                Outcome::NativeSent => {
                    sent = true;
                    native_sent = true;
                }
                Outcome::WebGone(endpoint) => {
                    tracing::info!("Dropping expired push subscription");
                    self.unsubscribe(user_hash, &endpoint).await?;
                }
                Outcome::NativeGone(device_id, push_ref) => {
                    let now = chrono::Utc::now().timestamp();
                    if self.store.native_gone(user_hash, &device_id, &push_ref, now).await? {
                        tracing::info!("Dropping app push device the relay has not known for a day");
                    }
                }
                Outcome::NativeBack(device_id) => {
                    sent = true;
                    native_sent = true;
                    self.store.native_back(user_hash, &device_id).await?;
                }
                Outcome::Failed => {}
            }
        }
        if sent {
            let now = chrono::Utc::now().timestamp();
            self.last_sent.lock().unwrap().insert(user_hash.to_string(), now);
        }
        // The app devices now show this count: no badge push for it.
        if native_sent && let Some(n) = payload.unread {
            self.badges.lock().unwrap().entry(user_hash.to_string()).or_default().delivered(n);
        }
        Ok(())
    }

    /// Encrypt for one app device and hand it to the relay.
    async fn send_native(
        &self,
        relay: &crate::native_push::Relay,
        device: &db::push::NativeDeviceRow,
        kind: &str,
        plain: &[u8],
    ) -> Outcome {
        use crate::native_push::WakeError;
        let sealed = decode_key(&device.p256dh, 65)
            .and_then(|ua| Ok((ua, decode_key(&device.auth, 16)?)))
            .and_then(|(ua, auth)| encrypt_padded(&ua, &auth, plain, crate::native_push::RECORD_LEN));
        let data = match sealed {
            Ok(c) => B64.encode(c),
            Err(e) => {
                tracing::warn!(error = %e, "Native push: could not encrypt for one device");
                return Outcome::Failed;
            }
        };
        match relay.wake(device, kind, &data).await {
            Ok(()) if device.gone_since.is_some() => Outcome::NativeBack(device.device_id.clone()),
            Ok(()) => Outcome::NativeSent,
            Err(WakeError::Gone(code)) => {
                tracing::debug!(code, "Native push: device gone (dropped after a day of this)");
                Outcome::NativeGone(device.device_id.clone(), device.push_ref.clone())
            }
            Err(WakeError::RateLimited(wait)) => {
                tracing::warn!(retry_after_secs = wait.as_secs(), "Native push: relay rate limit, waiting");
                Outcome::Failed
            }
            Err(WakeError::Waiting) => {
                tracing::debug!("Native push: skipped, relay asked to wait");
                Outcome::Failed
            }
            Err(WakeError::Other(e)) => {
                tracing::warn!(error = %e, "Native push to one device failed");
                Outcome::Failed
            }
        }
    }

    async fn send(&self, sub: &Subscription, payload: &[u8]) -> Result<(), SendError> {
        let ua_public = decode_key(&sub.keys.p256dh, 65).map_err(SendError::Other)?;
        let auth = decode_key(&sub.keys.auth, 16).map_err(SendError::Other)?;
        let body = encrypt(&ua_public, &auth, payload).map_err(SendError::Other)?;
        let jwt = self.vapid_jwt(&sub.endpoint).map_err(SendError::Other)?;
        let resp = self
            .client
            .post(&sub.endpoint)
            .header("TTL", "86400")
            .header("Urgency", "high")
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .header("Authorization", format!("vapid t={jwt}, k={}", self.public_key_b64))
            .body(body)
            .send()
            .await
            .map_err(|e| SendError::Other(format!("push request: {e}")))?;
        let status = resp.status().as_u16();
        match status {
            200..=299 => Ok(()),
            404 | 410 => Err(SendError::Gone),
            _ => Err(SendError::Other(format!(
                "push service answered {status}: {}",
                resp.text().await.unwrap_or_default().chars().take(200).collect::<String>()
            ))),
        }
    }

    /// A VAPID JWT for the push service that `endpoint` belongs to.
    fn vapid_jwt(&self, endpoint: &str) -> Result<String, String> {
        let url = reqwest::Url::parse(endpoint).map_err(|e| format!("push endpoint: {e}"))?;
        let aud = url.origin().ascii_serialization();
        let exp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs()
            + 12 * 3600;
        let header = B64.encode(br#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = B64.encode(serde_json::json!({ "aud": aud, "exp": exp, "sub": self.subject }).to_string());
        let signing_input = format!("{header}.{claims}");
        let sig: Signature = self.vapid.sign(signing_input.as_bytes());
        Ok(format!("{signing_input}.{}", B64.encode(sig.to_bytes())))
    }
}

enum SendError {
    /// The subscription no longer exists.
    Gone,
    Other(String),
}

/// New mail to push ([`WebPush::on_event`]): the folder, how many, and the
/// latest one's sender (name, else address), subject, UID and address.
struct MailNews {
    folder: String,
    count: u32,
    sender: Option<String>,
    subject: Option<String>,
    uid: Option<u32>,
    email: Option<String>,
}

/// A chat message to push ([`WebPush::push_chat`]).
#[cfg(feature = "matrix")]
#[derive(Debug, Default)]
pub struct ChatPush<'a> {
    pub room_id: &'a str,
    pub room: &'a str,
    /// The sender's name and Matrix id.
    pub sender: &'a str,
    pub sender_id: &'a str,
    /// The text to preview: None when the message could not be decrypted
    /// (then nothing of it is shown, pictures included).
    pub body: Option<&'a str>,
    /// A group conversation, not one person.
    pub group: bool,
    /// The sender's avatar: their account (`main`, `external`) and `mxc://`.
    pub avatar: Option<(&'a str, String)>,
    /// The message's event id, when it is a picture or video with a
    /// thumbnail to show.
    pub picture: Option<&'a str>,
}

/// Where a chat message comes from, for the per-network and per-login
/// notification settings: the room's network (`None`: a Matrix room not
/// bridged) and the user's network logins it is in.
#[cfg(feature = "matrix")]
pub struct ChatSource<'a> {
    pub network: Option<&'a str>,
    pub logins: &'a [String],
}

/// Longest sender or room name in a chat notification's title: names come
/// from the network and could otherwise push the payload past the push
/// services' size limit (and the notification would be dropped).
#[cfg(feature = "matrix")]
const CHAT_NAME_CHARS: usize = 60;

/// A chat push's payload. With `pictures` on, the sender's avatar and, for
/// a picture that could be previewed (`body` known: decrypted, in an
/// encrypted room too), its thumbnail, as paths `sign` makes; with them off,
/// or for a message that could not be read, no picture at all.
#[cfg(feature = "matrix")]
fn chat_payload(msg: &ChatPush<'_>, pictures: bool, sign: &dyn Fn(&crate::push_images::Target) -> Option<String>) -> Payload {
    use crate::push_images::Target;
    let body = clip_chars(msg.body.filter(|b| !b.trim().is_empty()).unwrap_or("New message"), CHAT_PREVIEW_CHARS);
    let avatar = msg
        .avatar
        .as_ref()
        .filter(|_| pictures)
        .and_then(|(account, mxc)| sign(&Target::ChatAvatar { account: account.to_string(), mxc: mxc.clone() }));
    let image = msg
        .picture
        .filter(|_| pictures && msg.body.is_some())
        .and_then(|event| sign(&Target::ChatThumb { room: msg.room_id.to_string(), event: event.to_string() }));
    Payload {
        title: chat_title(msg.sender, msg.room),
        body,
        tag: format!("rav-chat-{}", msg.room_id),
        hash: format!("#/chat/{}", urlencoding_component(msg.room_id)),
        kind: Some("chat".to_string()),
        avatar,
        image,
        sender: Some(clip_chars(msg.sender, CHAT_NAME_CHARS)),
        sender_key: Some(short_key(msg.sender_id)),
        room: Some(clip_chars(msg.room, CHAT_NAME_CHARS)),
        room_key: Some(short_key(msg.room_id)),
        group: msg.group,
        ..Default::default()
    }
}

/// A room summary (`ChatRoomUpdate`) with nothing unread: read here or on
/// another device.
#[cfg(feature = "matrix")]
fn room_read(summary: &serde_json::Value) -> bool {
    let zero = |k: &str| summary[k].as_u64() == Some(0);
    zero("unread") && zero("notifications") && summary["marked_unread"].as_bool() != Some(true)
}

/// A short, stable key for a room or person (10 hex characters of SHA-256):
/// how the app matches a chat notification to the badge push's `rooms`.
fn short_key(id: &str) -> String {
    use sha2_10::Digest;
    Sha256::digest(id.as_bytes())[..5].iter().map(|b| format!("{b:02x}")).collect()
}

/// "<sender> in <room>", each name clipped.
#[cfg(feature = "matrix")]
fn chat_title(sender: &str, room: &str) -> String {
    let (sender, room) = (clip_chars(sender, CHAT_NAME_CHARS), clip_chars(room, CHAT_NAME_CHARS));
    if sender == room { sender } else { format!("{sender} in {room}") }
}

#[cfg(test)]
fn is_junk_or_trash(folder: &str) -> bool {
    crate::folder_kind::is_junk_or_trash_name(folder)
}

fn build_payload(folder: &str, count: u32, sender: Option<&str>, subject: Option<&str>, uid: Option<u32>) -> Payload {
    let folder_label = match folder {
        "INBOX" => "Inbox".to_string(),
        f => crate::imap_utf7::decode(f),
    };
    let subject = subject.filter(|s| !s.is_empty()).unwrap_or("(no subject)");
    let enc_folder = urlencoding_component(folder);
    // Sender and subject go in the title: on Linux, Chrome puts the site's
    // address in front of the body text, which leaves little room there.
    let (title, body, hash) = if count > 1 {
        let latest = match sender {
            Some(s) => format!("{s} – {subject}"),
            None => subject.to_string(),
        };
        (format!("{count} new emails in {folder_label}"), latest, format!("#/mail/{enc_folder}"))
    } else {
        let title = match sender {
            Some(s) => format!("{s} – {subject}"),
            None => subject.to_string(),
        };
        let hash = match uid {
            Some(uid) => format!("#/mail/{enc_folder}/{uid}"),
            None => format!("#/mail/{enc_folder}"),
        };
        (title, folder_label, hash)
    };
    Payload {
        title,
        body,
        tag: format!("rav-{folder}"),
        hash,
        icon: None,
        badge: None,
        kind: None,
        start: None,
        location: None,
        unread: None,
        count: Some(count),
        silent: false,
        ..Default::default()
    }
}

/// A count-only push for the app's icon badge: shows nothing. `rooms`: the
/// keys of the chat rooms still unread ([`short_key`]), when known.
fn badge_payload(unread: u32, rooms: Option<Vec<String>>) -> Payload {
    Payload {
        title: String::new(),
        body: String::new(),
        tag: "rav-badge".to_string(),
        hash: "#/mail/INBOX".to_string(),
        icon: None,
        badge: None,
        kind: Some("badge".to_string()),
        start: None,
        location: None,
        unread: Some(unread),
        count: None,
        silent: false,
        rooms,
        ..Default::default()
    }
}

/// Most chat rooms a badge push lists (11 bytes each in the payload); with
/// more, it lists none and the app removes nothing.
const MAX_BADGE_ROOMS: usize = 100;

/// How long a mail push waits for the sender's picture to be found.
const MAIL_AVATAR_WAIT: Duration = Duration::from_secs(2);

/// Longest chat message preview in a push.
#[cfg(feature = "matrix")]
const CHAT_PREVIEW_CHARS: usize = 120;

/// Longest title and location in a reminder: a long SUMMARY would not fit the
/// 4 KB a push service accepts.
const REMINDER_TEXT_CHARS: usize = 200;

fn clip_chars(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// A calendar reminder: the event's title, "In 10 min", its start and place.
/// The tag names the occurrence, so a repeated push replaces the notification.
fn reminder_payload(r: &crate::calendar::reminders::DueReminder, sound: bool) -> Payload {
    Payload {
        title: clip_chars(&r.title, REMINDER_TEXT_CHARS),
        body: if r.minutes_before == 0 { "Now".to_string() } else { format!("In {} min", r.minutes_before) },
        tag: format!("rav-cal-{}-{}-{}", r.id, r.start, r.minutes_before),
        // A task's reminder opens the task (`task:<list>:<task>`), an event's the calendar.
        hash: match r.id.strip_prefix("task:").and_then(|t| t.split_once(':')) {
            Some((list, task)) => format!("#/tasks/{list}/{task}"),
            None => "#/calendar".to_string(),
        },
        icon: Some("/icon-calendar-192.png".to_string()),
        badge: Some("/icon-badge-calendar.png".to_string()),
        kind: Some("reminder".to_string()),
        start: Some(r.start.clone()),
        location: Some(clip_chars(&r.location, REMINDER_TEXT_CHARS)).filter(|l| !l.is_empty()),
        unread: None,
        count: None,
        silent: !sound,
        ..Default::default()
    }
}

fn more_reminders_payload(more: usize, now: i64, sound: bool) -> Payload {
    Payload {
        title: if more == 1 { "And 1 more reminder".to_string() } else { format!("And {more} more reminders") },
        body: "Open the calendar and tasks to see them".to_string(),
        tag: format!("rav-cal-more-{now}"),
        hash: "#/calendar".to_string(),
        icon: Some("/icon-calendar-192.png".to_string()),
        badge: Some("/icon-badge-calendar.png".to_string()),
        kind: Some("reminder".to_string()),
        start: None,
        location: None,
        unread: None,
        count: None,
        silent: !sound,
        ..Default::default()
    }
}

fn snoozed_payload(group_id: &str, folder: &str, uid: Option<u32>, subject: &str) -> Payload {
    let folder_label = match folder {
        "INBOX" => "Inbox".to_string(),
        f => crate::imap_utf7::decode(f),
    };
    let subject = if subject.is_empty() { "(no subject)" } else { subject };
    let enc_folder = urlencoding_component(folder);
    let hash = match uid {
        Some(uid) => format!("#/mail/{enc_folder}/{uid}"),
        None => format!("#/mail/{enc_folder}"),
    };
    Payload {
        title: format!("Snoozed: {subject}"),
        body: format!("Back in {folder_label}"),
        tag: format!("rav-snooze-{group_id}"),
        hash,
        icon: None,
        badge: None,
        kind: None,
        start: None,
        location: None,
        unread: None,
        count: None,
        silent: false,
        ..Default::default()
    }
}

fn follow_up_payload(id: &str, uid: Option<u32>, subject: &str, days: i64) -> Payload {
    let subject = if subject.is_empty() { "(no subject)" } else { subject };
    let body = if days == 1 { "No reply in 1 day; back in Inbox".to_string() } else { format!("No reply in {days} days; back in Inbox") };
    Payload {
        title: format!("No reply: {subject}"),
        body,
        tag: format!("rav-follow-up-{id}"),
        hash: match uid {
            Some(uid) => format!("#/mail/INBOX/{uid}"),
            None => "#/mail/INBOX".to_string(),
        },
        icon: None,
        badge: None,
        kind: None,
        start: None,
        location: None,
        unread: None,
        count: None,
        silent: false,
        ..Default::default()
    }
}

/// The most JSON bytes of a Web Push payload that keeps its pictures. Push
/// services take 4096 bytes of encrypted body (about 3990 of JSON after the
/// header, tag and delimiter); the pictures' paths go first, so a push with
/// long ids still arrives.
const WEB_MAX_WITH_PICTURES: usize = 3800;

/// The payload as JSON for a browser: the thumbnail's path left out when it
/// is over [`WEB_MAX_WITH_PICTURES`], then the avatar's.
fn fit_web(payload: &Payload) -> serde_json::Result<Vec<u8>> {
    let mut json = serde_json::to_vec(payload)?;
    if json.len() <= WEB_MAX_WITH_PICTURES || (payload.image.is_none() && payload.avatar.is_none()) {
        return Ok(json);
    }
    let mut p = payload.clone();
    let shed: [fn(&mut Payload); 2] = [|p| p.image = None, |p| p.avatar = None];
    for strip in shed {
        strip(&mut p);
        json = serde_json::to_vec(&p)?;
        if json.len() <= WEB_MAX_WITH_PICTURES {
            break;
        }
    }
    Ok(json)
}

/// The payload as JSON of at most [`crate::native_push::MAX_PLAINTEXT`]
/// bytes for an app device. A payload that is too long loses text from the
/// end of its body (the snippet: sender and subject of the latest of several,
/// or the folder), then the location, then the title, each cut on a character
/// boundary and marked with "…". None if even that does not fit.
fn fit_native(payload: &Payload) -> Option<Vec<u8>> {
    let max = crate::native_push::MAX_PLAINTEXT;
    let mut p = payload.clone();
    // The app's sound follows the phone's notification channels.
    p.silent = false;
    // Pictures go first: the text matters more.
    let shed: [fn(&mut Payload); 2] = [|p| p.image = None, |p| p.avatar = None];
    for strip in shed {
        if serde_json::to_vec(&p).ok()?.len() <= max {
            break;
        }
        strip(&mut p);
    }
    for field in 0..3 {
        loop {
            let json = serde_json::to_vec(&p).ok()?;
            if json.len() <= max {
                return Some(json);
            }
            let over = json.len() - max;
            let text = match field {
                0 => &mut p.body,
                1 => match p.location.as_mut() {
                    Some(l) => l,
                    None => break,
                },
                _ => &mut p.title,
            };
            let kept = text.trim_end_matches('…');
            if kept.is_empty() {
                break;
            }
            // At least `over` bytes plus room for the "…" (3 bytes); JSON
            // escapes can make a character longer, so loop until it fits.
            let mut cut = kept.len().saturating_sub(over + 3);
            while !kept.is_char_boundary(cut) {
                cut -= 1;
            }
            *text = if cut == 0 { String::new() } else { format!("{}…", &kept[..cut]) };
        }
    }
    let json = serde_json::to_vec(&p).ok()?;
    (json.len() <= max).then_some(json)
}

/// `encodeURIComponent` for a folder name in the URL hash.
fn urlencoding_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn decode_key(b64: &str, len: usize) -> Result<Vec<u8>, String> {
    let bytes = B64
        .decode(b64.trim_end_matches('='))
        .map_err(|_| "push key is not base64url".to_string())?;
    if bytes.len() != len {
        return Err(format!("push key must be {len} bytes"));
    }
    Ok(bytes)
}

/// Encrypt a payload for one subscription (RFC 8291, one `aes128gcm` record).
fn encrypt(ua_public: &[u8], auth_secret: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    encrypt_padded(ua_public, auth_secret, plaintext, 0)
}

/// [`encrypt`], with the record padded with zeros after the delimiter to
/// `record_len` bytes (RFC 8188 padding; 0 or less than needed: none), so
/// every push has the same size.
fn encrypt_padded(ua_public: &[u8], auth_secret: &[u8], plaintext: &[u8], record_len: usize) -> Result<Vec<u8>, String> {
    let mut salt = [0u8; 16];
    rand::rng().fill_bytes(&mut salt);
    let as_secret = SecretKey::generate();
    encrypt_with(ua_public, auth_secret, plaintext, &as_secret, &salt, record_len)
}

fn encrypt_with(
    ua_public: &[u8],
    auth_secret: &[u8],
    plaintext: &[u8],
    as_secret: &SecretKey,
    salt: &[u8; 16],
    record_len: usize,
) -> Result<Vec<u8>, String> {
    let ua_key = PublicKey::from_sec1_bytes(ua_public).map_err(|_| "invalid browser push key".to_string())?;
    let as_public = as_secret.public_key().to_sec1_point(false);
    let shared = p256::ecdh::diffie_hellman(as_secret.to_nonzero_scalar(), ua_key.as_affine());

    // IKM = HKDF(auth_secret, ecdh_secret, "WebPush: info\0" || ua_public || as_public)
    let mut key_info = b"WebPush: info\0".to_vec();
    key_info.extend_from_slice(ua_public);
    key_info.extend_from_slice(as_public.as_bytes());
    let mut ikm = [0u8; 32];
    Hkdf::<Sha256>::new(Some(auth_secret), shared.raw_secret_bytes())
        .expand(&key_info, &mut ikm)
        .map_err(|_| "hkdf".to_string())?;

    let prk = Hkdf::<Sha256>::new(Some(salt), &ikm);
    let mut cek = [0u8; 16];
    let mut nonce = [0u8; 12];
    prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek).map_err(|_| "hkdf".to_string())?;
    prk.expand(b"Content-Encoding: nonce\0", &mut nonce).map_err(|_| "hkdf".to_string())?;

    // A single, last record: the payload followed by the 0x02 delimiter.
    let mut record = plaintext.to_vec();
    record.push(2);
    if record.len() < record_len {
        record.resize(record_len, 0);
    }
    let cipher = Aes128Gcm::new_from_slice(&cek).map_err(|_| "aes key".to_string())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), record.as_slice())
        .map_err(|_| "aes-gcm".to_string())?;

    let mut out = Vec::with_capacity(16 + 4 + 1 + 65 + ciphertext.len());
    out.extend_from_slice(salt);
    out.extend_from_slice(&4096u32.to_be_bytes());
    out.push(as_public.as_bytes().len() as u8);
    out.extend_from_slice(as_public.as_bytes());
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "matrix")]
    #[test]
    fn chat_titles_are_clipped() {
        assert_eq!(chat_title("Anna", "Family"), "Anna in Family");
        assert_eq!(chat_title("Anna", "Anna"), "Anna");
        let long = "x".repeat(5000);
        let t = chat_title(&long, &long);
        assert!(t.chars().count() <= CHAT_NAME_CHARS + 1, "{}", t.len());
    }

    fn b64(s: &str) -> Vec<u8> {
        B64.decode(s).unwrap()
    }

    /// The worked example in RFC 8291, appendix A.
    #[test]
    fn encrypts_the_rfc_8291_example() {
        let plaintext = b"When I grow up, I want to be a watermelon";
        let as_private = b64("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw");
        let ua_public = b64("BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4");
        let auth = b64("BTBZMqHH6r4Tts7J_aSIgg");
        let salt: [u8; 16] = b64("DGv6ra1nlYgDCS1FRnbzlw").try_into().unwrap();
        let expected = b64(
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN",
        );
        let secret = SecretKey::from_slice(&as_private).unwrap();
        let out = encrypt_with(&ua_public, &auth, plaintext, &secret, &salt, 0).unwrap();
        assert_eq!(B64.encode(&out), B64.encode(&expected));
    }

    /// RFC 8291 decryption, as the app does it: returns the payload with
    /// the padding removed.
    fn decrypt(ua_secret: &SecretKey, auth: &[u8], body: &[u8]) -> Vec<u8> {
        let (salt, rest) = body.split_at(16);
        assert_eq!(&rest[..4], &4096u32.to_be_bytes());
        assert_eq!(rest[4], 65);
        let (as_public, ct) = rest[5..].split_at(65);
        let ua_public = ua_secret.public_key().to_sec1_point(false);
        let shared = p256::ecdh::diffie_hellman(ua_secret.to_nonzero_scalar(), PublicKey::from_sec1_bytes(as_public).unwrap().as_affine());
        let mut info = b"WebPush: info\0".to_vec();
        info.extend_from_slice(ua_public.as_bytes());
        info.extend_from_slice(as_public);
        let mut ikm = [0u8; 32];
        Hkdf::<Sha256>::new(Some(auth), shared.raw_secret_bytes()).expand(&info, &mut ikm).unwrap();
        let prk = Hkdf::<Sha256>::new(Some(salt), &ikm);
        let (mut cek, mut nonce) = ([0u8; 16], [0u8; 12]);
        prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek).unwrap();
        prk.expand(b"Content-Encoding: nonce\0", &mut nonce).unwrap();
        let mut record = Aes128Gcm::new_from_slice(&cek).unwrap().decrypt(Nonce::from_slice(&nonce), ct).unwrap();
        while record.last() == Some(&0) {
            record.pop();
        }
        assert_eq!(record.pop(), Some(2), "delimiter of the last record");
        record
    }

    fn test_keys() -> (SecretKey, String, [u8; 16], String) {
        let secret = SecretKey::generate();
        let public = B64.encode(secret.public_key().to_sec1_point(false).as_bytes());
        let mut auth = [0u8; 16];
        rand::rng().fill_bytes(&mut auth);
        let auth_b64 = B64.encode(auth);
        (secret, public, auth, auth_b64)
    }

    #[test]
    fn padded_pushes_decrypt_and_all_have_the_same_size() {
        let (secret, public, auth, _) = test_keys();
        let ua = B64.decode(&public).unwrap();
        let rl = crate::native_push::RECORD_LEN;
        let short = encrypt_padded(&ua, &auth, b"{\"title\":\"Hi\"}", rl).unwrap();
        let long = encrypt_padded(&ua, &auth, &[b'x'; 2000], rl).unwrap();
        assert_eq!(short.len(), long.len());
        assert_eq!(B64.encode(&short).len(), crate::native_push::MAX_DATA_CHARS);
        assert_eq!(decrypt(&secret, &auth, &short), b"{\"title\":\"Hi\"}");
        assert_eq!(decrypt(&secret, &auth, &long), vec![b'x'; 2000]);
        // Unpadded (Web Push) still decrypts the same way.
        assert_eq!(decrypt(&secret, &auth, &encrypt(&ua, &auth, b"abc").unwrap()), b"abc");
    }

    #[test]
    fn long_payloads_are_cut_to_fit_the_app_limit() {
        let max = crate::native_push::MAX_PLAINTEXT;
        let small = build_payload("INBOX", 1, Some("Ann"), Some("Hello"), Some(1));
        assert_eq!(fit_native(&small).unwrap(), serde_json::to_vec(&small).unwrap());
        // Several new: the body (latest sender and subject) goes first.
        let p = build_payload("INBOX", 3, Some("Ann"), Some(&"ä\"".repeat(2000)), Some(1));
        let json = fit_native(&p).unwrap();
        assert!(json.len() <= max, "{}", json.len());
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert_eq!(v["title"], "3 new emails in Inbox");
        assert!(v["body"].as_str().unwrap().starts_with("Ann – ä\"ä\"") && v["body"].as_str().unwrap().ends_with('…'));
        assert_eq!(v["hash"], "#/mail/INBOX");
        // One new: the subject is in the title; the folder (body) goes, then the title is cut.
        let p = build_payload("INBOX", 1, Some("Ann"), Some(&"€".repeat(3000)), Some(7));
        let v: serde_json::Value = serde_json::from_slice(&fit_native(&p).unwrap()).unwrap();
        assert_eq!(v["body"], "");
        assert!(v["title"].as_str().unwrap().ends_with("€…"));
        assert_eq!(v["hash"], "#/mail/INBOX/7");
    }

    #[test]
    fn pictures_are_dropped_before_text_when_the_payload_is_too_long() {
        let max = crate::native_push::MAX_PLAINTEXT;
        let mut p = build_payload("INBOX", 1, Some("Ann"), Some(&"x".repeat(1900)), Some(1));
        p.avatar = Some(format!("/api/push/img/{}", "a".repeat(300)));
        p.image = Some(format!("/api/push/img/{}", "t".repeat(300)));
        let v: serde_json::Value = serde_json::from_slice(&fit_native(&p).unwrap()).unwrap();
        assert!(v.get("image").is_none() && v.get("avatar").is_none());
        assert!(v["title"].as_str().unwrap().len() > 1000, "the text is kept");
        // Short text: pictures stay.
        let mut p = build_payload("INBOX", 1, Some("Ann"), Some("Hi"), Some(1));
        p.avatar = Some("/api/push/img/x".into());
        let json = fit_native(&p).unwrap();
        assert!(json.len() <= max);
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&json).unwrap()["avatar"], "/api/push/img/x");
    }

    #[test]
    fn web_pushes_drop_pictures_before_they_get_too_long() {
        let mut p = build_payload("INBOX", 1, Some("Ann"), Some(&"x".repeat(3000)), Some(1));
        p.avatar = Some(format!("/api/push/img/{}", "a".repeat(400)));
        p.image = Some(format!("/api/push/img/{}", "t".repeat(400)));
        let v: serde_json::Value = serde_json::from_slice(&fit_web(&p).unwrap()).unwrap();
        assert!(v.get("image").is_none(), "the thumbnail goes first");
        assert!(v["avatar"].is_string(), "the avatar fits without it");
        p.body = "y".repeat(500);
        let json = fit_web(&p).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert!(v.get("image").is_none() && v.get("avatar").is_none());
        assert!(v["title"].as_str().unwrap().len() >= 3000, "the text is kept");
        // Short: as it is.
        let mut p = build_payload("INBOX", 1, Some("Ann"), Some("Hi"), Some(1));
        p.avatar = Some("/api/push/img/x".into());
        p.image = Some("/api/push/img/y".into());
        assert_eq!(fit_web(&p).unwrap(), serde_json::to_vec(&p).unwrap());
    }

    #[test]
    fn badge_pushes_list_unread_rooms_by_short_key() {
        let key = short_key("!room:example.org");
        assert_eq!(key.len(), 10);
        assert_eq!(key, short_key("!room:example.org"));
        assert_ne!(key, short_key("!other:example.org"));
        let b = serde_json::to_value(badge_payload(3, Some(vec![key.clone()]))).unwrap();
        assert_eq!(b["rooms"], serde_json::json!([key]));
        assert!(serde_json::to_value(badge_payload(3, None)).unwrap().get("rooms").is_none(), "unknown: not listed");
        // The most rooms a badge lists still fit the app's limit.
        let many: Vec<String> = (0..MAX_BADGE_ROOMS).map(|i| short_key(&i.to_string())).collect();
        assert!(fit_native(&badge_payload(u32::MAX, Some(many.clone()))).is_some_and(|j| j.len() <= crate::native_push::MAX_PLAINTEXT));
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&fit_native(&badge_payload(1, Some(many))).unwrap()).unwrap()["rooms"].as_array().unwrap().len(), MAX_BADGE_ROOMS);
    }

    #[cfg(feature = "matrix")]
    fn chat_msg<'a>(body: Option<&'a str>, picture: Option<&'a str>) -> ChatPush<'a> {
        ChatPush {
            room_id: "!fam:example.org",
            room: "Family",
            sender: "Anna",
            sender_id: "@anna:example.org",
            body,
            group: true,
            avatar: Some(("main", "mxc://example.org/anna".to_string())),
            picture,
        }
    }

    #[cfg(feature = "matrix")]
    fn test_sign(t: &crate::push_images::Target) -> Option<String> {
        // A real token, tagged with its kind so the tests can tell them apart.
        let sealer = crate::secret_box::SecretBox::derive(b"test key", "push-img", false);
        crate::push_images::sign_with(&sealer, "user", t, 1_800_000_000).map(|p| format!("{p}{}", t.kind()))
    }

    #[cfg(feature = "matrix")]
    #[test]
    fn chat_payloads_carry_the_conversation_and_pictures() {
        let p = serde_json::to_value(chat_payload(&chat_msg(Some("Look!"), Some("$pic:example.org")), true, &test_sign)).unwrap();
        assert_eq!(p["kind"], "chat");
        assert_eq!(p["tag"], "rav-chat-!fam:example.org");
        assert_eq!((p["sender"].as_str(), p["room"].as_str(), p["group"].as_bool()), (Some("Anna"), Some("Family"), Some(true)));
        assert_eq!(p["room_key"], short_key("!fam:example.org"));
        assert_eq!(p["sender_key"], short_key("@anna:example.org"));
        assert!(p["avatar"].as_str().unwrap().starts_with("/api/push/img/") && p["avatar"].as_str().unwrap().ends_with('a'));
        assert!(p["image"].as_str().unwrap().ends_with('t'));
        assert!(p.get("count").is_none() && p.get("unread").is_none());
        // One person: no `group`.
        let mut m = chat_msg(Some("Hi"), None);
        m.group = false;
        let p = serde_json::to_value(chat_payload(&m, true, &test_sign)).unwrap();
        assert!(p.get("group").is_none() && p.get("image").is_none());
    }

    #[cfg(feature = "matrix")]
    #[test]
    fn no_pictures_when_they_are_off_or_the_message_could_not_be_read() {
        // Pictures off: none at all.
        let p = serde_json::to_value(chat_payload(&chat_msg(Some("Look!"), Some("$pic:example.org")), false, &test_sign)).unwrap();
        assert!(p.get("avatar").is_none() && p.get("image").is_none());
        // Not decrypted (no preview): no thumbnail, and the text says nothing.
        let p = serde_json::to_value(chat_payload(&chat_msg(None, Some("$pic:example.org")), true, &test_sign)).unwrap();
        assert!(p.get("image").is_none());
        assert_eq!(p["body"], "New message");
        // No signing key (not set up): no pictures, the push still goes.
        let p = serde_json::to_value(chat_payload(&chat_msg(Some("x"), Some("$pic:example.org")), true, &|_| None)).unwrap();
        assert!(p.get("avatar").is_none() && p.get("image").is_none());
    }

    #[cfg(feature = "matrix")]
    #[test]
    fn a_room_with_nothing_unread_counts_as_read() {
        assert!(room_read(&serde_json::json!({"unread": 0, "notifications": 0})));
        assert!(!room_read(&serde_json::json!({"unread": 2, "notifications": 0})));
        assert!(!room_read(&serde_json::json!({"unread": 0, "notifications": 0, "marked_unread": true})));
        assert!(!room_read(&serde_json::json!({"name": "x"})));
    }

    /// A relay: `gone-…` refs are unknown, `slow-…` answer after 2 s, others
    /// are taken and recorded. Its check route rejects `stale-…` refs.
    async fn fake_relay() -> (String, Arc<std::sync::Mutex<Vec<serde_json::Value>>>) {
        use axum::response::IntoResponse;
        type Seen = Arc<std::sync::Mutex<Vec<serde_json::Value>>>;
        let seen: Seen = Arc::default();
        async fn wake(axum::extract::State(seen): axum::extract::State<Seen>, axum::Json(b): axum::Json<serde_json::Value>) -> axum::response::Response {
            let r = b["push_ref"].as_str().unwrap_or_default().to_string();
            if r.starts_with("gone-") {
                return (axum::http::StatusCode::NOT_FOUND, axum::Json(serde_json::json!({"error": "unknown_ref"}))).into_response();
            }
            if r.starts_with("slow-") {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            seen.lock().unwrap().push(b);
            axum::Json(serde_json::json!({})).into_response()
        }
        async fn check(axum::Json(b): axum::Json<serde_json::Value>) -> axum::response::Response {
            if b["push_ref"].as_str().unwrap_or_default().starts_with("stale-") {
                return (axum::http::StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({"error": "invalid_ref"}))).into_response();
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        let app = axum::Router::new()
            .route("/v1/push/wake", axum::routing::post(wake))
            .route("/v1/push/check", axum::routing::post(check))
            .with_state(Arc::clone(&seen));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (format!("http://{addr}"), seen)
    }

    fn native_device(id: &str, push_ref: &str, p256dh: &str, auth: &str) -> db::push::NativeDeviceRow {
        db::push::NativeDeviceRow {
            device_id: id.into(),
            push_ref: push_ref.into(),
            p256dh: p256dh.into(),
            auth: auth.into(),
            name: "Phone".into(),
            platform: "android".into(),
            created_at: 0,
            gone_since: None,
        }
    }

    #[tokio::test]
    async fn app_devices_get_the_encrypted_payload_and_gone_ones_are_dropped() {
        let (_tmp, dir, pool) = setup();
        let (url, seen) = fake_relay().await;
        let relay = crate::native_push::Relay::new(&url, Duration::from_millis(300)).unwrap();
        let store = PushStore::new(&dir, Arc::clone(&pool));
        let vapid = SecretKey::generate();
        let push = WebPush::with_parts(store, vapid, String::new(), reqwest::Client::new(), Some(relay), pool);
        assert!(push.native_enabled());

        let (secret, public, auth, auth_b64) = test_keys();
        let ok = native_device("dev-ok-0001", "okref-0123456789abcdef", &public, &auth_b64);
        push.register_native(USER, ok.clone()).await.unwrap();
        push.register_native(USER, native_device("dev-gone-001", "gone-0123456789abcdef", &public, &auth_b64)).await.unwrap();
        push.register_native(USER, native_device("dev-slow-001", "slow-0123456789abcdef", &public, &auth_b64)).await.unwrap();
        // Bad keys are refused.
        assert!(push.register_native(USER, native_device("dev-bad-0001", "okref-0123456789abcdef", "AAAA", &auth_b64)).await.is_err());
        // A ref the relay rejects is refused with its code, as a whole word.
        let refused = push.register_native(USER, native_device("dev-stale-01", "stale-0123456789abcdef", &public, &auth_b64)).await;
        assert_eq!(refused, Err(RegisterError::Ref("invalid_ref")));
        assert!(refused.unwrap_err().to_string().starts_with("invalid_ref: "));
        assert!(push.has_subscriptions(USER));

        let started = std::time::Instant::now();
        let payload = build_payload("INBOX", 1, Some("Ann"), Some("Lunch?"), Some(5));
        push.deliver(USER, &push.store.list(USER).await, &payload).await.unwrap();
        assert!(started.elapsed() < Duration::from_secs(1), "a slow relay answer does not hold up the rest");

        let bodies = seen.lock().unwrap().clone();
        assert_eq!(bodies.len(), 1);
        assert_eq!(bodies[0]["v"], 1);
        assert_eq!(bodies[0]["kind"], "mail");
        assert_eq!(bodies[0]["push_ref"], "okref-0123456789abcdef");
        let data = B64.decode(bodies[0]["data"].as_str().unwrap()).unwrap();
        assert_eq!(decrypt(&secret, &auth, &data), serde_json::to_vec(&payload).unwrap());
        assert!(push.last_sent(USER).is_some());

        // One unknown_ref does not drop a device: it is marked, and kept.
        let devices = push.store.list(USER).await.native;
        let ids: Vec<&str> = devices.iter().map(|d| d.device_id.as_str()).collect();
        assert_eq!(ids, vec!["dev-ok-0001", "dev-gone-001", "dev-slow-001"], "unknown_ref kept for now, timeout kept");
        let first_gone = devices[1].gone_since.expect("marked gone");
        assert!(devices[0].gone_since.is_none() && devices[2].gone_since.is_none());
        // Still gone within the day: kept, and the first time stays.
        push.deliver(USER, &push.store.list(USER).await, &payload).await.unwrap();
        assert_eq!(push.store.list(USER).await.native[1].gone_since, Some(first_gone));
        // Gone for a day: dropped on the next unknown_ref.
        let db = Arc::clone(&push.store.db);
        db::pool::with_user_db(&db, USER, move |c| {
            c.execute("UPDATE native_push_devices SET gone_since = ?1 WHERE device_id = 'dev-gone-001'", [first_gone - crate::native_push::GONE_GRACE_SECS])
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
        .await
        .unwrap();
        push.deliver(USER, &push.store.list(USER).await, &payload).await.unwrap();
        let left: Vec<String> = push.store.list(USER).await.native.into_iter().map(|d| d.device_id).collect();
        assert_eq!(left, vec!["dev-ok-0001".to_string(), "dev-slow-001".to_string()], "unknown_ref for a day dropped, timeout kept");

        // A device marked gone that is reached again is not gone any more.
        db::pool::with_user_db(&db, USER, |c| db::push::mark_native_gone(c, "dev-ok-0001", "okref-0123456789abcdef", 1).map(|_| ()))
            .await
            .unwrap();
        push.deliver(USER, &push.store.list(USER).await, &payload).await.unwrap();
        assert_eq!(push.store.list(USER).await.native[0].gone_since, None);

        // The same device registering again replaces its ref; removing it leaves no push devices.
        push.register_native(USER, native_device("dev-ok-0001", "okref-new-0123456789", &public, &auth_b64)).await.unwrap();
        assert_eq!(push.store.list(USER).await.native[0].push_ref, "okref-new-0123456789");
        push.unregister_native(USER, "dev-ok-0001").await.unwrap();
        push.unregister_native(USER, "dev-slow-001").await.unwrap();
        assert!(!push.has_subscriptions(USER));
    }

    #[test]
    fn unread_is_in_the_payload_only_when_known() {
        let mut p = build_payload("INBOX", 1, Some("Ann"), Some("Hi"), Some(1));
        assert!(serde_json::to_value(&p).unwrap().get("unread").is_none());
        p.unread = Some(7);
        assert_eq!(serde_json::to_value(&p).unwrap()["unread"], 7);
        let b = serde_json::to_value(badge_payload(0, None)).unwrap();
        assert_eq!((b["kind"].as_str(), b["unread"].as_u64()), (Some("badge"), Some(0)));
        assert_eq!(crate::native_push::kind_for(Some("badge")), "badge");
    }

    /// Badge pushes go to app devices only, carry the count, and are not sent
    /// again for a count the devices already have.
    #[tokio::test]
    async fn badge_pushes_reach_app_devices_only() {
        let (_tmp, dir, pool) = setup();
        let (url, seen) = fake_relay().await;
        // A "push service" for the browser that records any request.
        let browser_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let hits = Arc::clone(&browser_hits);
        let app = axum::Router::new().fallback(move || {
            hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            async { axum::http::StatusCode::CREATED }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let browser = format!("http://{}/push/abc", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let relay = crate::native_push::Relay::new(&url, Duration::from_secs(5)).unwrap();
        let store = PushStore::new(&dir, Arc::clone(&pool));
        let vapid = SecretKey::generate();
        let push = Arc::new(WebPush::with_parts(store, vapid, String::new(), reqwest::Client::new(), Some(relay), Arc::clone(&pool)));
        let (secret, public, auth, auth_b64) = test_keys();
        let (_, bpublic, _, bauth) = test_keys();
        push.store.add(USER, Subscription { endpoint: browser, keys: SubscriptionKeys { p256dh: bpublic, auth: bauth } }).await.unwrap();
        push.register_native(USER, native_device("dev-ok-0001", "okref-0123456789abcdef", &public, &auth_b64)).await.unwrap();
        db::pool::with_user_db(&pool, USER, |c| {
            db::folders::upsert_folder(
                c,
                db::folders::UpsertFolderParams {
                    name: "INBOX",
                    delimiter: Some("/"),
                    parent: None,
                    flags_csv: "",
                    is_subscribed: true,
                    total_count: 10,
                    unread_count: 4,
                    uid_validity: 1,
                    highest_modseq: 0,
                },
            )
        })
        .await
        .unwrap();

        push.push_badge(USER).await.unwrap();
        let bodies = seen.lock().unwrap().clone();
        assert_eq!(bodies.len(), 1);
        assert_eq!(bodies[0]["kind"], "badge");
        let data = B64.decode(bodies[0]["data"].as_str().unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&decrypt(&secret, &auth, &data)).unwrap();
        assert_eq!((v["kind"].as_str(), v["unread"].as_u64()), (Some("badge"), Some(4)));
        assert_eq!(browser_hits.load(std::sync::atomic::Ordering::SeqCst), 0, "browsers get no badge pushes");

        // The same count again: nothing sent (the limits would not allow it yet either).
        push.push_badge(USER).await.unwrap();
        assert_eq!(seen.lock().unwrap().len(), 1);

        // A mail push carries the count, to browsers and apps alike, and counts as delivered.
        let mut mail = build_payload("INBOX", 1, Some("Ann"), Some("Hi"), Some(9));
        mail.unread = Some(5);
        push.deliver(USER, &push.store.list(USER).await, &mail).await.unwrap();
        assert_eq!(browser_hits.load(std::sync::atomic::Ordering::SeqCst), 1);
        let bodies = seen.lock().unwrap().clone();
        assert_eq!(bodies.len(), 2);
        let data = B64.decode(bodies[1]["data"].as_str().unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&decrypt(&secret, &auth, &data)).unwrap();
        assert_eq!((v["kind"].as_str(), v["unread"].as_u64()), (None, Some(5)));
        assert!(!push.badges.lock().unwrap()[USER].wanted(5));
    }

    #[test]
    fn silent_is_in_the_payload_only_when_set_and_never_for_the_app() {
        let mut p = build_payload("INBOX", 1, Some("Ann"), Some("Hi"), Some(1));
        assert!(serde_json::to_value(&p).unwrap().get("silent").is_none());
        p.silent = true;
        assert_eq!(serde_json::to_value(&p).unwrap()["silent"], true);
        let app: serde_json::Value = serde_json::from_slice(&fit_native(&p).unwrap()).unwrap();
        assert!(app.get("silent").is_none(), "the app follows the phone's channel settings");
    }

    /// With the notification sound off, browsers get `silent: true` and the
    /// app does not; with it on, neither does.
    #[tokio::test]
    async fn sound_off_makes_browser_pushes_silent() {
        let (_tmp, dir, pool) = setup();
        let (url, seen) = fake_relay().await;
        type Bodies = Arc<std::sync::Mutex<Vec<Vec<u8>>>>;
        let browser_bodies: Bodies = Arc::default();
        let got = Arc::clone(&browser_bodies);
        let app = axum::Router::new().fallback(move |body: axum::body::Bytes| {
            got.lock().unwrap().push(body.to_vec());
            async { axum::http::StatusCode::CREATED }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let browser = format!("http://{}/push/abc", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let relay = crate::native_push::Relay::new(&url, Duration::from_secs(5)).unwrap();
        let store = PushStore::new(&dir, Arc::clone(&pool));
        let vapid = SecretKey::generate();
        let push = WebPush::with_parts(store, vapid, String::new(), reqwest::Client::new(), Some(relay), Arc::clone(&pool));
        let (secret, public, auth, auth_b64) = test_keys();
        let (bsecret, bpublic, bauth, bauth_b64) = test_keys();
        push.store.add(USER, Subscription { endpoint: browser, keys: SubscriptionKeys { p256dh: bpublic, auth: bauth_b64 } }).await.unwrap();
        push.register_native(USER, native_device("dev-ok-0001", "okref-0123456789abcdef", &public, &auth_b64)).await.unwrap();

        let set_sound = |sound: bool| {
            db::pool::with_user_db(&pool, USER, move |c| {
                db::notification_preferences::update_preferences(
                    c,
                    &db::notification_preferences::UpdateNotificationPreferences { enabled: Some(true), sound: Some(sound), folders: None, ..Default::default() },
                )
                .map(|_| ())
            })
        };
        let last_browser = || -> serde_json::Value {
            let b = browser_bodies.lock().unwrap().last().cloned().unwrap();
            serde_json::from_slice(&decrypt(&bsecret, &bauth, &b)).unwrap()
        };
        let last_app = || -> serde_json::Value {
            let b = seen.lock().unwrap().last().cloned().unwrap();
            let data = B64.decode(b["data"].as_str().unwrap()).unwrap();
            serde_json::from_slice(&decrypt(&secret, &auth, &data)).unwrap()
        };

        set_sound(false).await.unwrap();
        push.notify(USER, MailNews { folder: "INBOX".into(), count: 1, sender: Some("Ann".into()), subject: Some("Hi".into()), uid: Some(3), email: None }).await.unwrap();
        assert_eq!(last_browser()["silent"], true);
        assert!(last_app().get("silent").is_none());
        push.push_test(USER).await.unwrap();
        assert_eq!(last_browser()["silent"], true);

        set_sound(true).await.unwrap();
        push.notify(USER, MailNews { folder: "INBOX".into(), count: 1, sender: Some("Ann".into()), subject: Some("Hi".into()), uid: Some(4), email: None }).await.unwrap();
        assert!(last_browser().get("silent").is_none());
        assert!(last_app().get("silent").is_none());
        assert_eq!(browser_bodies.lock().unwrap().len(), 3);
    }

    #[test]
    fn calendar_and_test_pushes_wake_with_their_kind() {
        assert_eq!(crate::native_push::kind_for(Some("reminder")), "calendar");
        assert_eq!(crate::native_push::kind_for(snoozed_payload("g", "INBOX", None, "s").kind.as_deref()), "mail");
    }

    #[test]
    fn reminder_payloads_are_clipped_and_tagged_per_occurrence() {
        let r = crate::calendar::reminders::DueReminder {
            id: "ev-1".into(),
            ical_uid: None,
            title: "Å".repeat(10_000),
            start: "2026-12-03T09:00:00Z".into(),
            location: "x".repeat(10_000),
            meeting_url: None,
            minutes_before: 10,
        };
        let p = reminder_payload(&r, true);
        assert_eq!(p.title.chars().count(), REMINDER_TEXT_CHARS + 1);
        assert_eq!(p.location.as_ref().unwrap().chars().count(), REMINDER_TEXT_CHARS + 1);
        assert_eq!(p.tag, "rav-cal-ev-1-2026-12-03T09:00:00Z-10");
        assert_eq!(p.body, "In 10 min");
        assert!(serde_json::to_vec(&p).unwrap().len() < 3000, "fits a push message");
    }

    #[test]
    fn reminders_over_the_cap_are_summed_up_in_one_push() {
        let p = more_reminders_payload(2980, 1_800_000_000, true);
        assert_eq!(p.title, "And 2980 more reminders");
        assert_eq!(more_reminders_payload(1, 0, true).title, "And 1 more reminder");
        assert_eq!((p.kind.as_deref(), p.start.as_deref(), p.hash.as_str()), (Some("reminder"), None, "#/calendar"));
        assert!(p.tag.starts_with("rav-cal-more-"));
        assert!(fit_native(&p).is_some());
    }

    #[test]
    fn snoozed_payload_names_the_subject_and_opens_the_message() {
        let p = snoozed_payload("g1", "INBOX", Some(12), "Lunch?");
        assert_eq!(p.title, "Snoozed: Lunch?");
        assert_eq!(p.body, "Back in Inbox");
        assert_eq!(p.hash, "#/mail/INBOX/12");
        assert_eq!(p.tag, "rav-snooze-g1");
    }

    #[test]
    fn follow_up_payload_says_why_the_message_is_back() {
        let p = follow_up_payload("f1", Some(7), "Offer", 3);
        assert_eq!(p.title, "No reply: Offer");
        assert_eq!(p.body, "No reply in 3 days; back in Inbox");
        assert_eq!(p.hash, "#/mail/INBOX/7");
        assert_eq!(p.tag, "rav-follow-up-f1");
        assert_eq!(follow_up_payload("f2", None, "", 1).body, "No reply in 1 day; back in Inbox");
    }

    #[test]
    fn spam_and_trash_never_notify() {
        assert!(is_junk_or_trash("Spam"));
        assert!(is_junk_or_trash("[Gmail]/Trash"));
        assert!(is_junk_or_trash("INBOX.Junk"));
        assert!(!is_junk_or_trash("INBOX"));
        assert!(!is_junk_or_trash("Nyhetsbrev"));
    }

    #[test]
    fn payload_names_sender_and_subject() {
        let p = build_payload("INBOX", 1, Some("Clas Ohlson"), Some("Jul"), Some(42));
        assert_eq!((p.title.as_str(), p.body.as_str(), p.hash.as_str()), ("Clas Ohlson – Jul", "Inbox", "#/mail/INBOX/42"));
        let p = build_payload("K&APY-p", 3, Some("A"), Some("S"), Some(1));
        assert_eq!(p.title, "3 new emails in Köp");
        assert_eq!(p.body, "A – S");
        assert_eq!(p.hash, "#/mail/K%26APY-p");
    }

    /// Mail pushes say how many new mails they announce (the notification
    /// adds them up), apart from the unread count for the badge.
    #[test]
    fn mail_pushes_carry_their_new_count() {
        let mut p = build_payload("INBOX", 3, Some("A"), Some("S"), Some(1));
        p.unread = Some(347);
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!((v["count"].as_u64(), v["unread"].as_u64()), (Some(3), Some(347)));
        let app: serde_json::Value = serde_json::from_slice(&fit_native(&p).unwrap()).unwrap();
        assert_eq!(app["count"], 3);
        assert!(serde_json::to_value(badge_payload(5, None)).unwrap().get("count").is_none());
        assert!(serde_json::to_value(follow_up_payload("x", Some(1), "S", 2)).unwrap().get("count").is_none());
    }

    const USER: &str = "ab12";

    fn sub(endpoint: &str, p256dh: &str) -> Subscription {
        Subscription { endpoint: endpoint.into(), keys: SubscriptionKeys { p256dh: p256dh.into(), auth: "auth".into() } }
    }

    /// A data directory with a provisioned user and a pool over it.
    fn setup() -> (tempfile::TempDir, String, Arc<db::pool::DbPoolManager>) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_str().unwrap().to_string();
        crate::auth::user_data::provision_user_data(&dir, USER).unwrap();
        let pool = Arc::new(db::pool::DbPoolManager::new(dir.clone(), 2, Duration::from_secs(600), 50));
        (tmp, dir, pool)
    }

    fn write_legacy(dir: &str, user: &str, subs: &[Subscription]) -> PathBuf {
        let path = PathBuf::from(dir).join(user).join(LEGACY_FILE);
        std::fs::write(&path, serde_json::to_string(subs).unwrap()).unwrap();
        path
    }

    #[tokio::test]
    async fn push_json_moves_into_the_database() {
        let (_tmp, dir, pool) = setup();
        let file = write_legacy(&dir, USER, &[sub("https://a", "k1"), sub("https://b", "k2")]);
        let store = PushStore::new(&dir, pool);
        store.load_all().await;
        assert!(!file.exists());
        assert_eq!(store.users(), vec![USER.to_string()]);
        assert_eq!(store.list(USER).await.web, vec![sub("https://a", "k1"), sub("https://b", "k2")]);
        // A second start finds nothing to move and the same subscriptions.
        let again = PushStore::new(&dir, Arc::clone(&store.db));
        again.load_all().await;
        assert_eq!(again.list(USER).await.len(), 2);
    }

    /// The rows were committed but the process died before deleting the file:
    /// the next start stores them again (no duplicates) and deletes it.
    #[tokio::test]
    async fn half_done_migration_is_finished_without_duplicates() {
        let (_tmp, dir, pool) = setup();
        let store = PushStore::new(&dir, Arc::clone(&pool));
        store.add(USER, sub("https://a", "k1")).await.unwrap();
        let file = write_legacy(&dir, USER, &[sub("https://a", "k1"), sub("https://b", "k2")]);
        let store = PushStore::new(&dir, pool);
        store.load_all().await;
        assert!(!file.exists());
        assert_eq!(store.list(USER).await.web, vec![sub("https://a", "k1"), sub("https://b", "k2")]);
    }

    #[tokio::test]
    async fn unreadable_push_json_is_kept() {
        let (_tmp, dir, pool) = setup();
        let file = PathBuf::from(&dir).join(USER).join(LEGACY_FILE);
        std::fs::write(&file, "{ not json").unwrap();
        // A user directory without a database is left alone.
        std::fs::create_dir_all(PathBuf::from(&dir).join("cd34")).unwrap();
        let orphan = write_legacy(&dir, "cd34", &[sub("https://c", "k")]);
        let store = PushStore::new(&dir, pool);
        store.load_all().await;
        assert!(file.exists());
        assert!(orphan.exists());
        assert!(store.users().is_empty());
    }

    #[tokio::test]
    async fn subscribed_users_follow_subscribe_and_unsubscribe() {
        let (_tmp, dir, pool) = setup();
        crate::auth::user_data::provision_user_data(&dir, "cd34").unwrap();
        let store = PushStore::new(&dir, pool);
        store.load_all().await;
        assert!(!store.has(USER));
        store.add(USER, sub("https://a", "k1")).await.unwrap();
        store.add(USER, sub("https://a", "k2")).await.unwrap();
        store.add(USER, sub("https://b", "k3")).await.unwrap();
        store.add("cd34", sub("https://c", "k4")).await.unwrap();
        assert_eq!(store.users(), vec![USER.to_string(), "cd34".to_string()]);
        assert_eq!(store.list(USER).await.web, vec![sub("https://a", "k2"), sub("https://b", "k3")]);
        store.remove(USER, "https://a").await.unwrap();
        assert!(store.has(USER));
        store.remove(USER, "https://b").await.unwrap();
        assert!(!store.has(USER));
        assert!(store.list(USER).await.is_empty());
        store.remove_all("cd34").await;
        assert!(store.users().is_empty());
        // The index read at startup matches the databases.
        store.add(USER, sub("https://a", "k1")).await.unwrap();
        let fresh = PushStore::new(&dir, Arc::clone(&store.db));
        fresh.load_all().await;
        assert_eq!(fresh.users(), vec![USER.to_string()]);
    }
}
