//! Passkeys as a second factor (mfa/second_factor.rs): enrolment in
//! Settings → Security, the sign-in step after the password, the lockout,
//! TOTP and passkeys side by side, an administrator's re-authentication and
//! reset. The authenticator is a software one (P-256, "none" attestation)
//! answering the server's real WebAuthn ceremonies.

use super::*;
use crate::routes::admin::AdminState;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use sha2::{Digest, Sha256};
use std::os::unix::fs::PermissionsExt;
use std::sync::Mutex;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

pub(super) const USER: &str = "erik@example.com";
pub(super) const OTHER: &str = "frida@example.com";
pub(super) const ADMIN: &str = "admin@example.com";
pub(super) const PASSWORD: &str = crate::test_support::FAKE_PASSWORD;
pub(super) const RP_ID: &str = "localhost";
pub(super) const ORIGIN: &str = "http://localhost:3100";

// ---------------------------------------------------------------------------
// A software authenticator
// ---------------------------------------------------------------------------

pub(super) struct SoftKey {
    key: SigningKey,
    pub(super) cred_id: Vec<u8>,
    counter: u32,
}

pub(super) fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// A CBOR head: major type and length (lengths below 65 536 suffice here).
fn cbor_head(major: u8, len: usize) -> Vec<u8> {
    let m = major << 5;
    match len {
        0..=23 => vec![m | len as u8],
        24..=255 => vec![m | 24, len as u8],
        _ => vec![m | 25, (len >> 8) as u8, len as u8],
    }
}

fn cbor_bytes(b: &[u8]) -> Vec<u8> {
    [cbor_head(2, b.len()), b.to_vec()].concat()
}

fn cbor_text(s: &str) -> Vec<u8> {
    [cbor_head(3, s.len()), s.as_bytes().to_vec()].concat()
}

impl SoftKey {
    pub(super) fn new() -> Self {
        let key = loop {
            if let Ok(k) = SigningKey::from_slice(&rand::random::<[u8; 32]>()) {
                break k;
            }
        };
        SoftKey { key, cred_id: rand::random::<[u8; 16]>().to_vec(), counter: 0 }
    }

    fn cose_key(&self) -> Vec<u8> {
        let point = self.key.verifying_key().to_sec1_point(false);
        // {1: 2 (EC2), 3: -7 (ES256), -1: 1 (P-256), -2: x, -3: y}
        [
            vec![0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21],
            cbor_bytes(point.x().unwrap()),
            vec![0x22],
            cbor_bytes(point.y().unwrap()),
        ]
        .concat()
    }

    fn client_data(kind: &str, options: &serde_json::Value) -> Vec<u8> {
        let challenge = options["publicKey"]["challenge"].as_str().expect("a challenge");
        serde_json::json!({ "type": kind, "challenge": challenge, "origin": ORIGIN, "crossOrigin": false })
            .to_string()
            .into_bytes()
    }

    /// `navigator.credentials.create()` for `options`.
    pub(super) fn create(&self, options: &serde_json::Value) -> serde_json::Value {
        let client_data = Self::client_data("webauthn.create", options);
        let mut auth_data = Sha256::digest(RP_ID.as_bytes()).to_vec();
        auth_data.push(0x45); // UP | UV | AT
        auth_data.extend_from_slice(&0u32.to_be_bytes());
        auth_data.extend_from_slice(&[0u8; 16]); // AAGUID
        auth_data.extend_from_slice(&(self.cred_id.len() as u16).to_be_bytes());
        auth_data.extend_from_slice(&self.cred_id);
        auth_data.extend_from_slice(&self.cose_key());
        let attestation = [
            vec![0xa3],
            cbor_text("fmt"),
            cbor_text("none"),
            cbor_text("attStmt"),
            vec![0xa0],
            cbor_text("authData"),
            cbor_bytes(&auth_data),
        ]
        .concat();
        serde_json::json!({
            "id": b64(&self.cred_id),
            "rawId": b64(&self.cred_id),
            "type": "public-key",
            "response": { "attestationObject": b64(&attestation), "clientDataJSON": b64(&client_data) },
            "clientExtensionResults": {}
        })
    }

    /// `navigator.credentials.get()` for `options`.
    pub(super) fn get(&mut self, options: &serde_json::Value) -> serde_json::Value {
        self.counter += 1;
        let client_data = Self::client_data("webauthn.get", options);
        let mut auth_data = Sha256::digest(RP_ID.as_bytes()).to_vec();
        auth_data.push(0x05); // UP | UV
        auth_data.extend_from_slice(&self.counter.to_be_bytes());
        let signed = [auth_data.clone(), Sha256::digest(&client_data).to_vec()].concat();
        let signature: Signature = self.key.sign(&signed);
        serde_json::json!({
            "id": b64(&self.cred_id),
            "rawId": b64(&self.cred_id),
            "type": "public-key",
            "response": {
                "authenticatorData": b64(&auth_data),
                "clientDataJSON": b64(&client_data),
                "signature": b64(signature.to_der().as_bytes()),
                "userHandle": null
            },
            "clientExtensionResults": {}
        })
    }
}

// ---------------------------------------------------------------------------
// The server
// ---------------------------------------------------------------------------

/// An IMAP server that accepts LOGIN with any of `passwords`.
pub(super) async fn fake_imap(passwords: Arc<Mutex<Vec<String>>>) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((sock, _)) = listener.accept().await {
            let passwords = passwords.clone();
            tokio::spawn(async move {
                let (r, mut w) = sock.into_split();
                let mut lines = tokio::io::BufReader::new(r).lines();
                let _ = w.write_all(b"* OK fake IMAP ready\r\n").await;
                while let Ok(Some(line)) = lines.next_line().await {
                    let mut parts = line.splitn(3, ' ');
                    let tag = parts.next().unwrap_or("*").to_string();
                    let reply = match parts.next().unwrap_or("").to_ascii_uppercase().as_str() {
                        "LOGIN" => {
                            let ok = passwords.lock().unwrap().iter().any(|p| line.ends_with(&format!("\"{p}\"")));
                            if ok { format!("{tag} OK done\r\n") } else { format!("{tag} NO [AUTHENTICATIONFAILED] no\r\n") }
                        }
                        "LOGOUT" => {
                            let _ = w.write_all(format!("* BYE\r\n{tag} OK\r\n").as_bytes()).await;
                            break;
                        }
                        _ => format!("{tag} OK\r\n"),
                    };
                    let _ = w.write_all(reply.as_bytes()).await;
                }
            });
        }
    });
    port
}

pub(super) type Auth = (String, String, String);

pub(super) struct Env {
    _dir: TempDir,
    _static: TempDir,
    pub(super) data: String,
    pub(super) services: AppServices,
    pub(super) app: Router,
    pub(super) imap_port: u16,
}

impl Env {
    pub(super) async fn new() -> Self {
        Self::with(|_| {}).await
    }

    /// As `new`, the configuration changed by `change` first.
    pub(super) async fn with(change: impl FnOnce(&mut AppConfig)) -> Self {
        let dir = TempDir::new().unwrap();
        let static_dir = setup_static_dir();
        let data = dir.path().join("data").to_string_lossy().into_owned();
        std::fs::create_dir_all(&data).unwrap();
        // Administration needs a user directory helper; reset-two-step does not call it.
        let helper = dir.path().join("user-directory.sh");
        std::fs::write(
            &helper,
            "#!/bin/sh\ncase \"$(cat)\" in *'\"op\":\"list\"'*) echo '{\"users\":[{\"username\":\"erik@example.com\"},{\"username\":\"frida@example.com\"},{\"username\":\"admin@example.com\"}]}' ;; esac\nexit 0\n",
        )
        .unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
        let imap_port = fake_imap(Arc::new(Mutex::new(vec![PASSWORD.to_string()]))).await;
        let mut config = (*test_config_with_imap(static_dir.path().to_str().unwrap(), &data)).clone();
        // The fake server is the configured one (host, port and TLS).
        config.imap_port = imap_port;
        config.tls_enabled = false;
        config.webauthn_rp_id = Some(RP_ID.to_string());
        config.webauthn_rp_origin = Some(ORIGIN.to_string());
        config.user_directory_command = Some(helper.to_string_lossy().into_owned());
        config.rave_admins = ADMIN.to_string();
        config.rave_admin_require_2fa = true;
        change(&mut config);
        let services = AppServices {
            config: Arc::new(config),
            store: test_store(),
            db_pool_manager: test_db_pool_manager(&data),
            search_engine: test_search_engine(&data),
            passkey_service: test_passkey_service_with_webauthn(),
            server_db: Arc::new(crate::db::server::ServerDb::open(&data).unwrap()),
            admin: Arc::new(AdminState::default()),
            ..test_services("/tmp")
        };
        for login in [USER, OTHER, ADMIN] {
            provision_user_db(&data, &crate::auth::user_data::hash_email(login));
        }
        let app = create_router(services.clone());
        Env { _dir: dir, _static: static_dir, data, services, app, imap_port }
    }

    /// A new router on the same services: the per-IP rate limits start over.
    pub(super) fn fresh(&mut self) {
        self.app = create_router(self.services.clone());
    }

    pub(super) fn db(&self, login: &str) -> rusqlite::Connection {
        test_open_db(&self.data, &crate::auth::user_data::hash_email(login))
    }

    /// A session that re-authenticated just now (enrolling and removing
    /// factors need that; see `plain_session`).
    pub(super) fn session(&self, login: &str) -> Auth {
        let auth = self.plain_session(login);
        self.services.admin.stamp_ago(&auth.1, Duration::from_secs(1));
        auth
    }

    /// A session signed in with the password, not re-authenticated since.
    pub(super) fn plain_session(&self, login: &str) -> Auth {
        let store = &self.services.store;
        let browser = store.create_browser();
        let endpoint = |host: &str, port| ServerEndpoint { host: host.to_string(), port, tls: false };
        let (token, account) = store.add_account_to_browser(
            &browser,
            login.to_string(),
            PASSWORD.to_string(),
            crate::auth::user_data::hash_email(login),
            endpoint("imap.example.com", self.imap_port),
            endpoint("smtp.example.com", 587),
        );
        (browser, account, token)
    }

    pub(super) async fn send(&self, method: &str, uri: &str, auth: Option<&Auth>, body: Option<serde_json::Value>) -> (StatusCode, serde_json::Value) {
        self.send_from("127.0.0.1", method, uri, auth, body).await
    }

    /// As `send`, the request coming from `ip` (the address the server sees).
    pub(super) async fn send_from(
        &self,
        ip: &str,
        method: &str,
        uri: &str,
        auth: Option<&Auth>,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        self.send_with(ip, &[], method, uri, auth, body).await
    }

    /// As `send_from`, with these headers too.
    pub(super) async fn send_with(
        &self,
        ip: &str,
        headers: &[(&str, &str)],
        method: &str,
        uri: &str,
        auth: Option<&Auth>,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(uri)
            .header("x-requested-with", "XMLHttpRequest")
            .header("content-type", "application/json");
        for (name, value) in headers {
            req = req.header(*name, *value);
        }
        if let Some(auth) = auth {
            for (name, value) in auth_headers(&auth.0, &auth.1, &auth.2) {
                req = req.header(name, value);
            }
        }
        let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
        let mut req = req.body(body).unwrap();
        let addr: std::net::IpAddr = ip.parse().unwrap();
        req.extensions_mut().insert(axum::extract::ConnectInfo(std::net::SocketAddr::new(addr, 40000)));
        let response = self.app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
    }

    pub(super) async fn login(&self, login: &str, password: &str, extra: serde_json::Value) -> (StatusCode, serde_json::Value) {
        let mut body = serde_json::json!({
            "email": login, "password": password,
            "imap_host": "imap.example.com", "imap_port": self.imap_port, "imap_tls": false,
        });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        self.send("POST", "/api/auth/login", None, Some(body)).await
    }

    /// As `login`, from `ip`.
    pub(super) async fn login_from(&self, ip: &str, login: &str, password: &str, extra: serde_json::Value) -> (StatusCode, serde_json::Value) {
        let mut body = serde_json::json!({
            "email": login, "password": password,
            "imap_host": "imap.example.com", "imap_port": self.imap_port, "imap_tls": false,
        });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        self.send_from(ip, "POST", "/api/auth/login", None, Some(body)).await
    }

    /// Enrol `key` as a second-factor passkey for the session's user.
    pub(super) async fn enrol(&self, auth: &Auth, key: &SoftKey, name: &str) -> (StatusCode, serde_json::Value) {
        let (status, begin) =
            self.send("POST", "/api/mfa/second-factor/register/begin", Some(auth), Some(serde_json::json!({ "name": name }))).await;
        assert_eq!(status, StatusCode::OK, "{begin}");
        let credential = key.create(&begin["options"]);
        self.send(
            "POST",
            "/api/mfa/second-factor/register/complete",
            Some(auth),
            Some(serde_json::json!({ "nonce": begin["nonce"], "credential": credential })),
        )
        .await
    }

    /// Sign in: the password, the challenge, the key's answer.
    pub(super) async fn sign_in_with(&self, login: &str, password: &str, key: &mut SoftKey) -> (StatusCode, serde_json::Value) {
        let (status, first) = self.login(login, PASSWORD, serde_json::json!({})).await;
        assert_eq!(status, StatusCode::OK, "{first}");
        assert_eq!(first["mfa_required"], true, "{first}");
        let challenge = &first["passkey"];
        let answer = key.get(&challenge["options"]);
        self.login(
            login,
            password,
            serde_json::json!({ "passkey_assertion": { "nonce": challenge["nonce"], "credential": answer } }),
        )
        .await
    }
}

pub(super) fn code(body: &serde_json::Value) -> &str {
    body["error"]["code"].as_str().unwrap_or("")
}

/// Failures counted against the test's source (requests come from 127.0.0.1).
pub(super) fn failed_count(conn: &rusqlite::Connection) -> i64 {
    conn.query_row("SELECT failed_count FROM mfa_lockout_sources WHERE source = '127.0.0.1'", [], |r| r.get(0))
        .unwrap_or(0)
}

/// Failures counted against the whole account (wrong codes after the right password).
pub(super) fn account_failures(conn: &rusqlite::Connection) -> i64 {
    conn.query_row("SELECT failed_count FROM mfa_lockout WHERE id = 1", [], |r| r.get(0)).unwrap()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_passkey_without_prf_is_enrolled_as_a_second_factor() {
    let env = Env::new().await;
    let erik = env.session(USER);
    let key = SoftKey::new();

    // The options suit any authenticator: no PRF, no security-key hint,
    // verification preferred.
    let (_, begin) =
        env.send("POST", "/api/mfa/second-factor/register/begin", Some(&erik), Some(serde_json::json!({ "name": "x" }))).await;
    let pk = &begin["options"]["publicKey"];
    assert!(pk.get("hints").is_none(), "{pk}");
    assert!(pk["extensions"].get("prf").is_none() && pk["extensions"].get("credentialProtectionPolicy").is_none(), "{pk}");
    assert_eq!(pk["authenticatorSelection"]["userVerification"], "preferred", "{pk}");

    let (status, body) = env.enrol(&erik, &key, "  Bitwarden  ").await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["name"], "Bitwarden");
    assert_eq!(body["id"], b64(&key.cred_id));

    let (_, list) = env.send("GET", "/api/mfa/second-factor/keys", Some(&erik), None).await;
    assert_eq!(list["keys"].as_array().unwrap().len(), 1);
    assert_eq!(list["keys"][0]["name"], "Bitwarden");
    assert!(list["keys"][0]["last_used_at"].is_null());
    // Kept apart from the passwordless passkeys.
    let (_, status_body) = env.send("GET", "/api/mfa/status", Some(&erik), None).await;
    assert_eq!((status_body["second_factor_count"].as_u64(), status_body["passkey_count"].as_u64()), (Some(1), Some(0)));
    let (_, pk_list) = env.send("GET", "/api/mfa/passkeys", Some(&erik), None).await;
    assert_eq!(pk_list["passkeys"], serde_json::json!([]));

    // The same authenticator again: refused.
    let (status, body) = env.enrol(&erik, &key, "Again").await;
    assert_eq!((status, code(&body)), (StatusCode::CONFLICT, "ALREADY_ENROLLED"));

    // A registration nonce works once, for the user who asked for it.
    let (_, begin) = env.send("POST", "/api/mfa/second-factor/register/begin", Some(&erik), Some(serde_json::json!({}))).await;
    let frida = env.session(OTHER);
    let other_key = SoftKey::new();
    let complete = serde_json::json!({ "nonce": begin["nonce"], "credential": other_key.create(&begin["options"]) });
    let (status, _) = env.send("POST", "/api/mfa/second-factor/register/complete", Some(&frida), Some(complete.clone())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "another user's ceremony");
    // Another user's attempt does not use it up (nobody can spoil it)...
    let (status, _) = env.send("POST", "/api/mfa/second-factor/register/complete", Some(&erik), Some(complete.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    // ...its own does.
    let (status, _) = env.send("POST", "/api/mfa/second-factor/register/complete", Some(&erik), Some(complete)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "used up");
    let other_id = b64(&other_key.cred_id);
    env.send("DELETE", &format!("/api/mfa/second-factor/keys/{other_id}"), Some(&erik), None).await;

    // Removed by id.
    let id = b64(&key.cred_id);
    let (status, _) = env.send("DELETE", &format!("/api/mfa/second-factor/keys/{id}"), Some(&erik), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = env.send("DELETE", &format!("/api/mfa/second-factor/keys/{id}"), Some(&erik), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn sign_in_asks_for_the_passkey_after_the_password() {
    let env = Env::new().await;
    let mut key = SoftKey::new();
    env.enrol(&env.session(USER), &key, "Phone").await;

    // Asked for before the password is checked, as the TOTP prompt is: a
    // wrong password gets the same answer.
    let (status, first) = env.login(USER, "wrong", serde_json::json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["mfa_type"], "passkey");
    assert_eq!(first["mfa_methods"], serde_json::json!(["passkey"]));
    let allowed = &first["passkey"]["options"]["publicKey"]["allowCredentials"];
    assert_eq!(allowed[0]["id"], b64(&key.cred_id), "{first}");
    assert_eq!(first["passkey"]["options"]["publicKey"]["userVerification"], "preferred");

    let (status, body) = env.sign_in_with(USER, PASSWORD, &mut key).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(body["account"]["id"].is_string());
    let conn = env.db(USER);
    let (counter_json, last_used): (String, Option<i64>) = conn
        .query_row("SELECT passkey_json, last_used_at FROM mfa_second_factor_keys", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert!(last_used.is_some());
    assert!(counter_json.contains("\"counter\":1"), "{counter_json}");
}

#[tokio::test]
async fn a_wrong_or_reused_answer_is_refused_and_counted() {
    let mut env = Env::new().await;
    let mut key = SoftKey::new();
    env.enrol(&env.session(USER), &key, "Phone").await;
    let conn = env.db(USER);

    // A key that is not enrolled.
    let (status, body) = env.sign_in_with(USER, PASSWORD, &mut SoftKey::new()).await;
    assert_eq!((status, code(&body)), (StatusCode::UNAUTHORIZED, "INVALID_CREDENTIALS"));
    assert_eq!(failed_count(&conn), 1);

    // The right key with the wrong password: the same answer.
    let (status, body) = env.sign_in_with(USER, "wrong", &mut key).await;
    assert_eq!((status, code(&body)), (StatusCode::UNAUTHORIZED, "INVALID_CREDENTIALS"));
    assert_eq!(failed_count(&conn), 2);
    assert_eq!(account_failures(&conn), 0, "neither is counted against the account");

    env.fresh();
    // A challenge is used once.
    let (_, first) = env.login(USER, PASSWORD, serde_json::json!({})).await;
    let answer = serde_json::json!({ "passkey_assertion": { "nonce": first["passkey"]["nonce"], "credential": key.get(&first["passkey"]["options"]) } });
    let (status, _) = env.login(USER, PASSWORD, answer.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(failed_count(&conn), 0, "reset by the success");
    let (status, _) = env.login(USER, PASSWORD, answer).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "replayed");
    assert_eq!(failed_count(&conn), 0, "an used-up challenge is not counted");

    // A challenge made for another account (Frida has a key too).
    env.fresh();
    let mut fridas = SoftKey::new();
    env.enrol(&env.session(OTHER), &fridas, "Hers").await;
    let (_, first) = env.login(OTHER, PASSWORD, serde_json::json!({})).await;
    let answer = fridas.get(&first["passkey"]["options"]);
    let (status, _) = env
        .login(USER, PASSWORD, serde_json::json!({ "passkey_assertion": { "nonce": first["passkey"]["nonce"], "credential": answer } }))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(failed_count(&conn), 0, "nor one made for another account");

    // A key removed after the challenge was made (another one is left, so
    // two-step verification is still on).
    env.fresh();
    env.enrol(&env.session(USER), &SoftKey::new(), "Spare").await;
    let (_, first) = env.login(USER, PASSWORD, serde_json::json!({})).await;
    let answer = key.get(&first["passkey"]["options"]);
    crate::db::mfa::delete_second_factor_key(&conn, &b64(&key.cred_id)).unwrap();
    let (status, _) = env
        .login(USER, PASSWORD, serde_json::json!({ "passkey_assertion": { "nonce": first["passkey"]["nonce"], "credential": answer } }))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(failed_count(&conn), 1);
}

#[tokio::test]
async fn five_failures_lock_the_second_factor_and_the_rate_limit_applies() {
    let mut env = Env::new().await;
    let mut key = SoftKey::new();
    env.enrol(&env.session(USER), &key, "Phone").await;
    let conn = env.db(USER);
    for _ in 0..5 {
        env.fresh();
        let (status, _) = env.sign_in_with(USER, PASSWORD, &mut SoftKey::new()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    assert!(crate::mfa::totp::is_locked_out_from(&conn, "127.0.0.1").unwrap());
    assert!(!crate::mfa::totp::is_locked_out(&conn).unwrap(), "this source, not the account");
    // Locked: even the right key and password are refused from here, and
    // the challenge is not checked (nor used up).
    env.fresh();
    let (status, body) = env.sign_in_with(USER, PASSWORD, &mut key).await;
    assert_eq!((status, code(&body)), (StatusCode::UNAUTHORIZED, "INVALID_CREDENTIALS"));
    conn.execute("UPDATE mfa_lockout_sources SET locked_until = unixepoch() - 1", []).unwrap();
    env.fresh();
    let (status, body) = env.sign_in_with(USER, PASSWORD, &mut key).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(failed_count(&conn), 0, "reset by a success");

    // Login stays limited per IP (five at once, then one every 12 s).
    env.fresh();
    let mut statuses = Vec::new();
    for _ in 0..6 {
        statuses.push(env.login(USER, PASSWORD, serde_json::json!({})).await.0);
    }
    assert_eq!(statuses[..5], [StatusCode::OK; 5]);
    assert_eq!(statuses[5], StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn totp_and_passkey_side_by_side() {
    let mut env = Env::new().await;
    let mut key = SoftKey::new();
    env.enrol(&env.session(USER), &key, "Phone").await;
    let secret = crate::mfa::totp::generate_secret().unwrap();
    let (enc, nonce) = env.services.mfa_crypto.encrypt(secret.as_bytes()).unwrap();
    crate::db::mfa::upsert_totp_secret(&env.db(USER), &enc, &nonce).unwrap();

    let (_, first) = env.login(USER, PASSWORD, serde_json::json!({})).await;
    assert_eq!(first["mfa_type"], "passkey", "the passkey first");
    assert_eq!(first["mfa_methods"], serde_json::json!(["passkey", "totp"]));
    assert!(first["passkey"]["nonce"].is_string());

    // The authenticator app instead.
    let totp = totp_rs::TOTP::new(
        totp_rs::Algorithm::SHA1,
        6,
        1,
        30,
        totp_rs::Secret::Encoded(secret.clone()).to_bytes().unwrap(),
        None,
        String::new(),
    )
    .unwrap();
    let (status, body) = env.login(USER, PASSWORD, serde_json::json!({ "totp_code": totp.generate_current().unwrap() })).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (status, _) = env.login(USER, PASSWORD, serde_json::json!({ "totp_code": "000000" })).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Or the passkey.
    env.fresh();
    let (status, body) = env.sign_in_with(USER, PASSWORD, &mut key).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    // TOTP only: as before, without a passkey challenge.
    crate::db::mfa::delete_second_factor_key(&env.db(USER), &b64(&key.cred_id)).unwrap();
    let (_, first) = env.login(USER, PASSWORD, serde_json::json!({})).await;
    assert_eq!((first["mfa_type"].as_str(), first.get("passkey")), (Some("totp"), None));
    // A passkey answer is no use to an account without second-factor passkeys.
    let (_, again) = env.login(USER, PASSWORD, serde_json::json!({ "passkey_assertion": { "nonce": "x", "credential": {} } })).await;
    assert_eq!(again["mfa_required"], true);
}

#[tokio::test]
async fn administrators_with_a_passkey_confirm_with_it_and_can_reset_a_user() {
    let env = Env::new().await;
    let admin = env.session(ADMIN);
    // No two-step verification: the admin routes refuse.
    let (status, body) = env.send("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!((status, code(&body)), (StatusCode::FORBIDDEN, "ADMIN_2FA_REQUIRED"));

    // A second-factor passkey counts as two-step verification.
    let mut admin_key = SoftKey::new();
    env.enrol(&admin, &admin_key, "Admin key").await;
    let (status, body) = env.send("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!((status, code(&body)), (StatusCode::UNAUTHORIZED, "REAUTH_REQUIRED"));

    // Re-authentication asks for it.
    let (status, body) =
        env.send("POST", "/api/admin/reauth", Some(&admin), Some(serde_json::json!({ "password": PASSWORD }))).await;
    assert_eq!((status, code(&body)), (StatusCode::BAD_REQUEST, "PASSKEY_REQUIRED"));
    // A sign-in challenge does not do for re-authentication.
    let (_, first) = env.login(ADMIN, PASSWORD, serde_json::json!({})).await;
    let wrong_purpose = serde_json::json!({
        "password": PASSWORD,
        "passkey_assertion": { "nonce": first["passkey"]["nonce"], "credential": admin_key.get(&first["passkey"]["options"]) }
    });
    let (status, _) = env.send("POST", "/api/admin/reauth", Some(&admin), Some(wrong_purpose)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (_, challenge) = env.send("POST", "/api/mfa/second-factor/challenge", Some(&admin), None).await;
    let reauth = serde_json::json!({
        "password": PASSWORD,
        "passkey_assertion": { "nonce": challenge["nonce"], "credential": admin_key.get(&challenge["options"]) }
    });
    let (status, body) = env.send("POST", "/api/admin/reauth", Some(&admin), Some(reauth)).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Erik has a second-factor passkey, TOTP and a passwordless passkey.
    env.enrol(&env.session(USER), &SoftKey::new(), "Phone").await;
    let conn = env.db(USER);
    crate::db::mfa::upsert_totp_secret(&conn, &[1u8; 32], &[2u8; 12]).unwrap();
    crate::db::mfa::insert_passkey(
        &conn,
        crate::db::mfa::NewPasskey {
            credential_id: "cred-prf",
            passkey_json: "{}",
            prf_salt: &[0u8; 32],
            encrypted_imap: &[0u8; 16],
            imap_nonce: &[0u8; 12],
            name: "Laptop",
        },
        ServerEndpoint { host: "imap.example.com".to_string(), port: 993, tls: true },
        ServerEndpoint { host: "smtp.example.com".to_string(), port: 587, tls: true },
    )
    .unwrap();
    crate::db::mfa::set_passkey_only(&conn, true).unwrap();

    let (status, body) = env.send("POST", &format!("/api/admin/users/{USER}/reset-two-step"), Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        (body["totp"].as_bool(), body["secondFactorPasskeys"].as_u64(), body["passkeys"].as_u64()),
        (Some(true), Some(1), Some(1))
    );
    assert!(!crate::db::mfa::has_two_step(&conn).unwrap());
    // Erik signs in with the password alone, and enrols again later.
    let (status, body) = env.login(USER, PASSWORD, serde_json::json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let log = crate::db::server::with_server_db(&env.services.server_db, |c| crate::db::server::list_admin_log(c, 10))
        .await
        .unwrap();
    assert!(log.iter().any(|e| e.action == "reset_two_step"), "logged");

    // Not on themselves (nor another administrator).
    let (status, body) = env.send("POST", &format!("/api/admin/users/{ADMIN}/reset-two-step"), Some(&admin), None).await;
    assert_eq!((status, code(&body)), (StatusCode::FORBIDDEN, "ADMIN_PROTECTED"));
    // A user who never signed in: nothing to reset, no directory made.
    let (status, body) = env.send("POST", "/api/admin/users/new@example.com/reset-two-step", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(!std::path::Path::new(&env.data).join(crate::auth::user_data::hash_email("new@example.com")).exists());
}

#[tokio::test]
async fn the_admin_user_list_counts_second_factor_passkeys() {
    let env = Env::new().await;
    let admin = env.session(ADMIN);
    env.enrol(&admin, &SoftKey::new(), "Admin key").await;
    env.services.admin.stamp_ago(&admin.1, Duration::from_secs(1));
    env.services.store.set_auth_method(&admin.1, crate::auth::session::AuthMethod::PasswordPasskey);
    env.enrol(&env.session(USER), &SoftKey::new(), "Phone").await;
    let (status, body) = env.send("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let two_step = |login: &str| {
        body["users"].as_array().unwrap().iter().find(|u| u["login"] == login).map(|u| u["twoStep"].clone())
    };
    assert_eq!(two_step(USER), Some(serde_json::json!(true)));
    assert_eq!(two_step(OTHER), Some(serde_json::json!(false)));
}
