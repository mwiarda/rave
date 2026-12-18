//! OIDC SSO provider administration and linking routes: authorization, admin
//! log, provider changes clearing links, successful linking, callback failures,
//! unlink, cookie attributes and DEMO_MODE.

use super::*;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

struct Env {
    app: Router,
    config: Arc<AppConfig>,
    server_db: Arc<crate::db::server::ServerDb>,
    store: Arc<SessionStore>,
    account_id: String,
    db_pool_manager: Arc<crate::db::pool::DbPoolManager>,
    admin: Arc<crate::routes::admin::AdminState>,
    session: Vec<(&'static str, String)>,
    _data: TempDir,
    _static: TempDir,
}

async fn env_full(config: fn(&mut AppConfig), reauth: bool, admin: bool) -> Env {
    let static_dir = setup_static_dir();
    let data_dir = TempDir::new().unwrap();
    let data = data_dir.path().to_str().unwrap().to_string();
    let mut cfg = (*test_config_with_imap(static_dir.path().to_str().unwrap(), &data)).clone();
    cfg.user_directory_command = Some("true".into());
    cfg.allow_custom_mail_servers = false;
    cfg.rave_admins = if admin { "alice@example.com".into() } else { "other@example.com".into() };
    cfg.rave_admin_require_2fa = false;
    // The local mock provider runs on 127.0.0.1 over http; production has no
    // implicit loopback allowance.
    cfg.oidc_allowed_private_hosts = "127.0.0.1/32".into();
    config(&mut cfg);
    let config = Arc::new(cfg);
    crate::auth::oidc::init(&config).unwrap();
    provision_user_db(&data, &crate::auth::user_data::hash_email("alice@example.com"));
    let store = test_store();
    let (browser_id, account_id, token) = setup_test_account(&store, "alice@example.com");
    let server_db = Arc::new(crate::db::server::ServerDb::open_in_memory());
    let db_pool_manager = test_db_pool_manager(&data);
    let admin = Arc::new(crate::routes::admin::AdminState::default());
    if reauth {
        admin.stamp_ago(&account_id, std::time::Duration::from_secs(1));
    }
    let app = create_router(AppServices {
        config: config.clone(),
        store: store.clone(),
        search_engine: test_search_engine(&data),
        db_pool_manager: db_pool_manager.clone(),
        server_db: server_db.clone(),
        admin: admin.clone(),
        ..test_services("/tmp")
    });
    let session = auth_headers(&browser_id, &account_id, &token);
    Env { app, config, server_db, store, account_id, db_pool_manager, admin, session, _data: data_dir, _static: static_dir }
}

async fn env_with(config: fn(&mut AppConfig)) -> Env {
    env_full(config, true, true).await
}

async fn env() -> Env {
    env_with(|_| {}).await
}

async fn env_no_reauth() -> Env {
    env_full(|_| {}, false, true).await
}

async fn env_non_admin() -> Env {
    env_full(|_| {}, true, false).await
}

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    json: Value,
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    session: &[(&'static str, String)],
    body: Option<Value>,
) -> Answer {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-requested-with", "XMLHttpRequest");
    if body.is_some() {
        req = req.header("content-type", "application/json");
    }
    for (k, v) in session {
        req = req.header(*k, v);
    }
    let body = body.map(|v| Body::from(v.to_string())).unwrap_or_else(Body::empty);
    let resp = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    Answer { status, headers, json: serde_json::from_slice(&bytes).unwrap_or(Value::Null) }
}

fn provider_payload(id: &str, name: &str, issuer: &str, secret: &str) -> Value {
    json!({
        "id": id,
        "displayName": name,
        "issuer": issuer,
        "clientId": "client-id",
        "clientSecret": secret,
        "redirectUri": format!("https://mail.example.com/api/auth/oidc/{id}/callback"),
        "scopes": "openid email profile",
        "enabled": true
    })
}

async fn create_provider(e: &Env, id: &str, issuer: &str) -> Answer {
    call(
        &e.app,
        "POST",
        "/api/admin/sso/providers",
        &e.session,
        Some(provider_payload(id, "Example", issuer, "secret")),
    )
    .await
}

fn header_cookie(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get("set-cookie")?.to_str().ok()?;
    Some(raw.split(';').next()?.trim().to_string())
}

fn with_flow_cookie(session: &[(&'static str, String)], flow_cookie: &str) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = session.to_vec();
    if let Some((_, cookie)) = out.iter_mut().find(|(k, _)| *k == "cookie") {
        cookie.push_str("; ");
        cookie.push_str(flow_cookie);
    } else {
        out.push(("cookie", flow_cookie.to_string()));
    }
    out
}

fn query_param(url: &str, name: &str) -> Option<String> {
    url::Url::parse(url).ok()?.query_pairs().find(|(k, _)| k == name).map(|(_, v)| v.into_owned())
}

#[derive(Clone)]
struct MockIdp {
    issuer: String,
    key: Arc<jsonwebtoken::EncodingKey>,
    nonce: Arc<Mutex<Option<String>>>,
    extra: Arc<Mutex<Value>>,
    userinfo: Arc<Mutex<Value>>,
    token_override: Arc<Mutex<Option<String>>>,
}

impl MockIdp {
    fn set_nonce(&self, nonce: &str) {
        *self.nonce.lock().unwrap() = Some(nonce.to_string());
    }
    fn set_extra(&self, extra: Value) {
        *self.extra.lock().unwrap() = extra;
    }
    fn set_token_override(&self, token: Option<String>) {
        *self.token_override.lock().unwrap() = token;
    }
    fn set_userinfo(&self, userinfo: Value) {
        *self.userinfo.lock().unwrap() = userinfo;
    }
}

async fn mock_idp() -> MockIdp {
    use axum::extract::State;
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use crate::auth::oidc::tests::{TEST_E, TEST_N, TEST_PRIVATE_PEM};

    #[derive(Clone)]
    struct StateIdp {
        idp: MockIdp,
    }

    fn sign(idp: &MockIdp) -> String {
        let now = crate::auth::oidc::now();
        let mut claims = json!({
            "iss": idp.issuer,
            "sub": "alice-subject",
            "aud": "client-id",
            "exp": now + 3600,
            "iat": now,
        });
        if let Some(n) = idp.nonce.lock().unwrap().clone() {
            claims["nonce"] = json!(n);
        }
        if let Some(extra) = idp.extra.lock().unwrap().as_object() {
            for (k, v) in extra {
                claims[k] = v.clone();
            }
        }
        let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
        header.kid = Some("test-key".into());
        jsonwebtoken::encode(&header, &claims, &idp.key).unwrap()
    }

    async fn discovery(State(s): State<StateIdp>) -> Json<Value> {
        Json(json!({
            "issuer": s.idp.issuer,
            "authorization_endpoint": format!("{}/authorize", s.idp.issuer),
            "token_endpoint": format!("{}/token", s.idp.issuer),
            "jwks_uri": format!("{}/jwks", s.idp.issuer),
            "userinfo_endpoint": format!("{}/userinfo", s.idp.issuer),
        }))
    }

    async fn jwks() -> Json<Value> {
        Json(json!({"keys": [{
            "kty": "RSA", "kid": "test-key", "use": "sig", "alg": "RS256",
            "n": TEST_N, "e": TEST_E
        }]}))
    }

    async fn token(State(s): State<StateIdp>, _body: String) -> Json<Value> {
        let id_token = s.idp.token_override.lock().unwrap().clone().unwrap_or_else(|| sign(&s.idp));
        Json(json!({
            "access_token": "access-token",
            "id_token": id_token,
            "refresh_token": "refresh-1",
            "token_type": "Bearer",
            "expires_in": 3600
        }))
    }

    async fn userinfo(State(s): State<StateIdp>) -> Json<Value> {
        Json(s.idp.userinfo.lock().unwrap().clone())
    }

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let issuer = format!("http://{addr}");
    let key = jsonwebtoken::EncodingKey::from_rsa_pem(TEST_PRIVATE_PEM.as_bytes()).unwrap();
    let idp = MockIdp {
        issuer: issuer.clone(),
        key: Arc::new(key),
        nonce: Arc::new(Mutex::new(None)),
        extra: Arc::new(Mutex::new(json!({"email": "alice@example.com", "email_verified": true}))),
        userinfo: Arc::new(Mutex::new(json!({
            "sub": "alice-subject", "email": "alice@example.com", "email_verified": true
        }))),
        token_override: Arc::new(Mutex::new(None)),
    };
    let app = Router::new()
        .route("/.well-known/openid-configuration", get(discovery))
        .route("/jwks", get(jwks))
        .route("/token", post(token))
        .route("/userinfo", get(userinfo))
        .with_state(StateIdp { idp: idp.clone() });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    idp
}

struct Flow {
    state: String,
    cookie: String,
}

async fn start_link(e: &Env, id: &str, idp: &MockIdp) -> Flow {
    let started = call(
        &e.app,
        "POST",
        &format!("/api/auth/oidc/{id}/link"),
        &e.session,
        Some(json!({})),
    )
    .await;
    assert_eq!(started.status, StatusCode::OK, "{}", started.json);
    let url = started.json["url"].as_str().unwrap();
    let state = query_param(url, "state").unwrap();
    let nonce = query_param(url, "nonce").unwrap();
    assert!(state.len() > 20);
    assert!(!url.contains("offline_access"), "{url}");
    assert!(url.contains("prompt=select_account"), "{url}");
    idp.set_nonce(&nonce);
    let cookie = header_cookie(&started.headers).expect("flow cookie");
    Flow { state, cookie }
}

async fn callback(e: &Env, id: &str, flow: &Flow, session: &[(&'static str, String)]) -> Answer {
    let headers = with_flow_cookie(session, &flow.cookie);
    call(
        &e.app,
        "GET",
        &format!("/api/auth/oidc/{id}/callback?code=auth-code&state={}", flow.state),
        &headers,
        None,
    )
    .await
}

async fn link_count(e: &Env, id: &str) -> usize {
    crate::db::server::with_server_db(&e.server_db, {
        let id = id.to_string();
        move |c| crate::db::server::list_oidc_links_by_provider(c, &id)
    })
    .await
    .unwrap()
    .len()
}

#[tokio::test]
async fn admin_provider_create_rejects_duplicate_without_overwriting_secret() {
    let e = env().await;
    let first = create_provider(&e, "example", "https://idp.example").await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.json);
    assert_eq!(first.json["provider"]["hasSecret"], true);

    let duplicate = call(
        &e.app,
        "POST",
        "/api/admin/sso/providers",
        &e.session,
        Some(provider_payload("example", "Changed", "https://idp2.example", "")),
    )
    .await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT, "{}", duplicate.json);

    let list = call(&e.app, "GET", "/api/admin/sso/providers", &e.session, None).await;
    assert_eq!(list.status, StatusCode::OK);
    let providers = list.json["providers"].as_array().unwrap();
    assert_eq!(providers.len(), 1);
    assert_eq!(providers[0]["displayName"], "Example");
    assert_eq!(providers[0]["issuer"], "https://idp.example");
    assert_eq!(providers[0]["hasSecret"], true, "the existing secret is kept");

    let log = crate::db::server::with_server_db(&e.server_db, |c| crate::db::server::list_admin_log(c, 10))
        .await
        .unwrap();
    assert_eq!(log[0].action, "add_sso_provider");
    assert_eq!(log[0].target.as_deref(), Some("example"));
}

#[tokio::test]
async fn admin_provider_issuer_change_clears_links_and_delete_removes_provider() {
    let e = env().await;
    let created = create_provider(&e, "example", "https://idp.example").await;
    assert_eq!(created.status, StatusCode::OK, "{}", created.json);

    let link = crate::db::server::OidcLink {
        provider_id: "example".into(),
        issuer: "https://idp.example".into(),
        subject: "alice-sub".into(),
        user_hash: "alice-hash".into(),
        login: "alice@example.com".into(),
        email: Some("alice@example.com".into()),
        refresh_sealed: None,
    };
    crate::db::server::with_server_db(&e.server_db, { let link = link.clone(); move |c| crate::db::server::save_oidc_link(c, &link, 1) })
        .await
        .unwrap();

    let updated = call(
        &e.app,
        "PUT",
        "/api/admin/sso/providers/example",
        &e.session,
        Some(provider_payload("example", "Example", "https://idp2.example", "")),
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK, "{}", updated.json);
    assert_eq!(updated.json["provider"]["issuer"], "https://idp2.example");
    assert_eq!(updated.json["provider"]["hasSecret"], true);
    assert!(
        crate::db::server::with_server_db(&e.server_db, |c| crate::db::server::list_oidc_links_by_provider(c, "example"))
            .await
            .unwrap()
            .is_empty(),
        "links of the old issuer are gone"
    );

    let link = crate::db::server::OidcLink { issuer: "https://idp2.example".into(), ..link };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_link(c, &link, 2))
        .await
        .unwrap();
    let deleted = call(&e.app, "DELETE", "/api/admin/sso/providers/example", &e.session, None).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.json);
    assert_eq!(deleted.json["removed"], true);
    assert!(crate::db::server::with_server_db(&e.server_db, crate::db::server::list_oidc_providers)
        .await
        .unwrap()
        .is_empty());
    assert!(crate::db::server::with_server_db(&e.server_db, |c| crate::db::server::list_oidc_links_by_provider(c, "example"))
        .await
        .unwrap()
        .is_empty());

    let log = crate::db::server::with_server_db(&e.server_db, |c| crate::db::server::list_admin_log(c, 10))
        .await
        .unwrap();
    let actions: Vec<&str> = log.iter().map(|e| e.action.as_str()).collect();
    assert_eq!(actions, ["delete_sso_provider", "update_sso_provider", "add_sso_provider"]);
}

#[tokio::test]
async fn non_admin_is_forbidden_from_provider_admin() {
    let e = env_non_admin().await;
    for (method, uri, body) in [
        ("GET", "/api/admin/sso/providers", None),
        ("POST", "/api/admin/sso/providers", Some(provider_payload("example", "Example", "https://idp.example", "secret"))),
        ("PUT", "/api/admin/sso/providers/example", Some(provider_payload("example", "Example", "https://idp.example", "secret"))),
        ("DELETE", "/api/admin/sso/providers/example", None),
    ] {
        let reply = call(&e.app, method, uri, &e.session, body).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {uri}: {}", reply.json);
        assert_eq!(reply.json["error"]["code"], "NOT_ADMIN", "{method} {uri}: {}", reply.json);
    }
}

#[tokio::test]
async fn admin_and_linking_require_recent_reauthentication() {
    let e = env_no_reauth().await;
    let list = call(&e.app, "GET", "/api/admin/sso/providers", &e.session, None).await;
    assert_eq!(list.status, StatusCode::UNAUTHORIZED);
    assert_eq!(list.json["error"]["code"], "REAUTH_REQUIRED");
    let create = call(
        &e.app,
        "POST",
        "/api/admin/sso/providers",
        &e.session,
        Some(provider_payload("example", "Example", "https://idp.example", "secret")),
    )
    .await;
    assert_eq!(create.status, StatusCode::UNAUTHORIZED);
    assert_eq!(create.json["error"]["code"], "REAUTH_REQUIRED");
    let link = call(&e.app, "POST", "/api/auth/oidc/example/link", &e.session, Some(json!({}))).await;
    assert_eq!(link.status, StatusCode::UNAUTHORIZED);
    assert_eq!(link.json["error"]["code"], "REAUTH_REQUIRED");
    let unlink = call(&e.app, "POST", "/api/auth/oidc/example/unlink", &e.session, Some(json!({}))).await;
    assert_eq!(unlink.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unlink.json["error"]["code"], "REAUTH_REQUIRED");
}

#[tokio::test]
async fn private_provider_needs_oidc_allowed_private_hosts() {
    let e = env().await;
    let refused = create_provider(&e, "example", "https://10.0.0.1").await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{}", refused.json);
    let refused = create_provider(&e, "loopback", "https://[::1]").await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{}", refused.json);

    let e = env_with(|c| c.oidc_allowed_private_hosts = "127.0.0.1/32, 10.0.0.0/8".into()).await;
    let allowed = create_provider(&e, "example", "https://10.0.0.1").await;
    assert_eq!(allowed.status, StatusCode::OK, "{}", allowed.json);
}

#[tokio::test]
async fn redirect_uri_validation_does_not_require_private_hosts_allowlist() {
    let e = env_with(|c| c.oidc_allowed_private_hosts = String::new()).await;
    let mut payload = provider_payload("example", "Example", "https://idp.example", "secret");
    payload["redirectUri"] = json!("http://192.168.1.10:3000/api/auth/oidc/example/callback");
    let created = call(&e.app, "POST", "/api/admin/sso/providers", &e.session, Some(payload)).await;
    assert_eq!(created.status, StatusCode::OK, "{}", created.json);

    for bad in [
        "ftp://mail.example.com/api/auth/oidc/bad/callback",
        "https://user:pass@mail.example.com/api/auth/oidc/bad/callback",
        "https://mail.example.com/api/auth/oidc/bad/callback#fragment",
        "/api/auth/oidc/bad/callback",
    ] {
        let mut payload = provider_payload("bad", "Bad", "https://idp.example", "secret");
        payload["redirectUri"] = json!(bad);
        let refused = call(&e.app, "POST", "/api/admin/sso/providers", &e.session, Some(payload)).await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{bad}: {}", refused.json);
    }
}

#[tokio::test]
async fn successful_link_without_email_verified_and_unlink() {
    let e = env().await;
    let idp = mock_idp().await;
    idp.set_extra(json!({"email": "alice@example.com"})); // no email_verified (Entra ID)
    let created = create_provider(&e, "example", &idp.issuer).await;
    assert_eq!(created.status, StatusCode::OK, "{}", created.json);

    let flow = start_link(&e, "example", &idp).await;
    let done = callback(&e, "example", &flow, &e.session).await;
    assert_eq!(done.status, StatusCode::SEE_OTHER);
    let location = done.headers.get("location").unwrap().to_str().unwrap();
    assert!(location.contains("sso=connected"), "{location}");
    assert_eq!(link_count(&e, "example").await, 1);

    let status = call(&e.app, "GET", "/api/auth/sso/status", &e.session, None).await;
    assert_eq!(status.status, StatusCode::OK);
    assert_eq!(status.json["providers"][0]["linked"], true);
    assert_eq!(status.json["providers"][0]["email"], "alice@example.com");

    let unlink = call(&e.app, "POST", "/api/auth/oidc/example/unlink", &e.session, Some(json!({}))).await;
    assert_eq!(unlink.status, StatusCode::OK, "{}", unlink.json);
    assert_eq!(unlink.json["removed"], true);
    assert_eq!(link_count(&e, "example").await, 0);
}

#[tokio::test]
async fn callback_from_provider_redirect_uses_the_live_session() {
    // A cross-site redirect from the provider carries the SameSite=Lax flow
    // cookie but not the SameSite=Strict session cookies.
    let e = env().await;
    let idp = mock_idp().await;
    create_provider(&e, "example", &idp.issuer).await;
    let flow = start_link(&e, "example", &idp).await;
    let done = callback(&e, "example", &flow, &[]).await;
    assert_eq!(done.status, StatusCode::SEE_OTHER);
    assert!(done.headers.get("location").unwrap().to_str().unwrap().contains("sso=connected"));
    assert_eq!(link_count(&e, "example").await, 1);
}

#[tokio::test]
async fn link_falls_back_to_userinfo_without_email_claim() {
    let e = env().await;
    let idp = mock_idp().await;
    idp.set_extra(json!({})); // no email in ID token
    create_provider(&e, "example", &idp.issuer).await;
    let flow = start_link(&e, "example", &idp).await;
    let done = callback(&e, "example", &flow, &e.session).await;
    assert_eq!(done.status, StatusCode::SEE_OTHER);
    assert!(done.headers.get("location").unwrap().to_str().unwrap().contains("sso=connected"));
    let status = call(&e.app, "GET", "/api/auth/sso/status", &e.session, None).await;
    assert_eq!(status.json["providers"][0]["linked"], true);
    assert_eq!(status.json["providers"][0]["email"], "alice@example.com");
}

#[tokio::test]
async fn link_without_provider_email_stores_none() {
    let e = env().await;
    let idp = mock_idp().await;
    idp.set_extra(json!({})); // no email in ID token
    idp.set_userinfo(json!({"sub": "alice-subject"})); // or in userinfo
    create_provider(&e, "example", &idp.issuer).await;
    let flow = start_link(&e, "example", &idp).await;
    let done = callback(&e, "example", &flow, &e.session).await;
    assert_eq!(done.status, StatusCode::SEE_OTHER);
    assert!(done.headers.get("location").unwrap().to_str().unwrap().contains("sso=connected"));
    let status = call(&e.app, "GET", "/api/auth/sso/status", &e.session, None).await;
    assert_eq!(status.json["providers"][0]["linked"], true);
    assert!(status.json["providers"][0]["email"].is_null());
    let link = crate::db::server::with_server_db(&e.server_db, |c| {
        crate::db::server::find_oidc_link_by_user(c, &crate::auth::user_data::hash_email("alice@example.com"), "example")
    })
    .await
    .unwrap()
    .unwrap();
    assert!(link.email.is_none());
}

#[tokio::test]
async fn callback_failure_paths_do_not_link() {
    let e = env().await;
    let idp = mock_idp().await;
    create_provider(&e, "example", &idp.issuer).await;

    // Wrong/tampered state.
    let flow = start_link(&e, "example", &idp).await;
    let bad = Flow { state: format!("{}x", flow.state), cookie: flow.cookie.clone() };
    let reply = callback(&e, "example", &bad, &e.session).await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert!(reply.headers.get("location").unwrap().to_str().unwrap().contains("sso_login="));
    assert_eq!(link_count(&e, "example").await, 0);

    // Wrong cookie nonce.
    let flow = start_link(&e, "example", &idp).await;
    let bad_cookie = flow.cookie.replacen(&flow.cookie.split('=').nth(1).unwrap().split('.').next().unwrap().to_string(), "wrong-nonce", 1);
    let bad = Flow { state: flow.state.clone(), cookie: bad_cookie };
    let reply = callback(&e, "example", &bad, &e.session).await;
    assert!(reply.headers.get("location").unwrap().to_str().unwrap().contains("sso=link_failed"));
    assert_eq!(link_count(&e, "example").await, 0);

    // Wrong token nonce.
    let flow = start_link(&e, "example", &idp).await;
    idp.set_nonce("wrong-token-nonce");
    let reply = callback(&e, "example", &flow, &e.session).await;
    assert!(reply.headers.get("location").unwrap().to_str().unwrap().contains("sso=link_failed"));
    assert_eq!(link_count(&e, "example").await, 0);


    // Signed in as another user (session does not match the sealed state).
    let (browser, account, token) = setup_test_account(&e.store, "bob@example.com");
    let bob = auth_headers(&browser, &account, &token);
    let flow = start_link(&e, "example", &idp).await;
    let reply = callback(&e, "example", &flow, &bob).await;
    assert!(reply.headers.get("location").unwrap().to_str().unwrap().contains("sso=link_failed"));
    assert_eq!(link_count(&e, "example").await, 0);

    // alg: none and HS256 ID tokens are refused.
    let none_token = "eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.eyJzdWIiOiJhbGljZS1zdWJqZWN0In0.";
    for token in [
        none_token.to_string(),
        jsonwebtoken::encode(
            &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
            &json!({"iss": idp.issuer, "sub": "alice-subject", "aud": "client-id", "exp": crate::auth::oidc::now() + 3600}),
            &jsonwebtoken::EncodingKey::from_secret(b"secret").unwrap(),
        )
        .unwrap(),
    ] {
        let flow = start_link(&e, "example", &idp).await;
        idp.set_token_override(Some(token));
        let reply = callback(&e, "example", &flow, &e.session).await;
        idp.set_token_override(None);
        assert!(
            reply.headers.get("location").is_some_and(|l| l.to_str().unwrap().contains("sso=link_failed")),
            "status {:?} headers {:?} body {}",
            reply.status,
            reply.headers,
            reply.json
        );
        assert_eq!(link_count(&e, "example").await, 0);
    }

    // No live session (signed out before the callback).
    let flow = start_link(&e, "example", &idp).await;
    e.store.remove_account(&e.account_id);
    let reply = callback(&e, "example", &flow, &[]).await;
    assert!(reply.headers.get("location").unwrap().to_str().unwrap().contains("sso=link_failed"));
    assert_eq!(link_count(&e, "example").await, 0);
}

#[tokio::test]
async fn signin_cookie_uses_host_prefix_and_root_path() {
    let e = env_with(|c| {
        c.base_path = Some("/webmail".into());
        c.cookie_secure = "true".into();
    })
    .await;
    let a = call(
        &e.app,
        "GET",
        "/webmail/api/auth/oidc/example/callback?code=x&state=y",
        &[],
        None,
    )
    .await;
    assert_eq!(a.status, StatusCode::SEE_OTHER);
    let cookie = a.headers.get("set-cookie").unwrap().to_str().unwrap();
    assert!(cookie.starts_with("__Host-rav_oidc_signin=;"), "{cookie}");
    assert!(cookie.contains("Path=/;"), "{cookie}");
    assert!(cookie.contains(" Secure;"), "{cookie}");
    let location = a.headers.get("location").unwrap().to_str().unwrap();
    assert!(location.starts_with("/webmail/?sso_login=unavailable"), "{location}");
}

async fn seed_session_link(e: &Env, login: &str, provider_id: &str, issuer: &str, subject: &str) {
    let provider = crate::db::server::OidcProviderRecord {
        id: provider_id.into(),
        display_name: "Example".into(),
        issuer: issuer.into(),
        client_id: "client-id".into(),
        client_secret_sealed: crate::auth::oidc::seal_secret("secret"),
        redirect_uri: format!("https://mail.example.com/api/auth/oidc/{provider_id}/callback"),
        scopes: "openid email profile".into(),
        enabled: true,
        trusted_admin_two_step: false,
        created_at: 1,
        updated_at: 1,
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &provider))
        .await
        .unwrap();
    let link = crate::db::server::OidcLink {
        provider_id: provider_id.into(),
        issuer: issuer.into(),
        subject: subject.into(),
        user_hash: crate::auth::user_data::hash_email(login),
        login: login.into(),
        email: Some(login.into()),
        refresh_sealed: Some(crate::auth::oidc::seal_refresh("refresh-0").unwrap()),
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_link(c, &link, 1))
        .await
        .unwrap();
}

async fn seed_provider_and_link(e: &Env) -> (String, String) {
    seed_session_link(e, "alice@example.com", "example", "https://idp.example", "alice-sub").await;
    let (account_id, _, marker) = oidc_session(e, "alice@example.com", "example", "https://idp.example", "alice-sub");
    let token = crate::auth::oidc::mint_mailbox_token(
        "alice@example.com",
        &crate::auth::user_data::hash_email("alice@example.com"),
        "example",
        "https://idp.example",
        "alice-sub",
        &crate::auth::oidc::session_marker_ref(&marker),
    )
    .unwrap();
    (token, account_id)
}

fn oidc_session(
    e: &Env,
    login: &str,
    provider_id: &str,
    issuer: &str,
    subject: &str,
) -> (String, Vec<(&'static str, String)>, String) {
    let browser_id = e.store.create_browser();
    let marker = crate::auth::oidc::encode_mail_secret(provider_id, issuer, subject).unwrap();
    let user_hash = crate::auth::user_data::hash_email(login);
    let (token, account_id) = e.store.add_account_to_browser(
        &browser_id,
        login.to_string(),
        marker.clone(),
        user_hash,
        crate::auth::session::ServerEndpoint { host: "imap.example.com".into(), port: 993, tls: true },
        crate::auth::session::ServerEndpoint { host: "smtp.example.com".into(), port: 587, tls: true },
    );
    e.store.set_auth_method(&account_id, crate::auth::session::AuthMethod::Oidc);
    let headers = auth_headers(&browser_id, &account_id, &token);
    (account_id, headers, marker)
}

async fn add_oidc_session(
    e: &Env,
    login: &str,
    provider_id: &str,
    issuer: &str,
    subject: &str,
) -> (String, Vec<(&'static str, String)>) {
    let link_exists = crate::db::server::with_server_db(&e.server_db, {
        let user_hash = crate::auth::user_data::hash_email(login);
        let provider_id = provider_id.to_string();
        move |c| crate::db::server::find_oidc_link_by_user(c, &user_hash, &provider_id)
    })
    .await
    .ok()
    .flatten()
    .is_some();
    if !link_exists {
        seed_session_link(e, login, provider_id, issuer, subject).await;
    }
    let (account_id, headers, _) = oidc_session(e, login, provider_id, issuer, subject);
    (account_id, headers)
}

async fn call_internal(
    app: &Router,
    token: Option<&str>,
    secret: Option<&str>,
) -> (StatusCode, Value) {
    use axum::extract::ConnectInfo;
    use std::net::SocketAddr;
    let mut req = Request::builder()
        .method("POST")
        .uri("/internal/sso/introspect")
        .header("content-type", "application/x-www-form-urlencoded");
    if let Some(secret) = secret {
        let cred = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            format!("dovecot:{secret}"),
        );
        req = req.header("authorization", format!("Basic {cred}"));
    }
    let body = token.map(|t| format!("token={t}")).unwrap_or_default();
    let mut req = req.body(Body::from(body)).unwrap();
    req.extensions_mut().insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 40000))));
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn public_providers_only_offer_enabled_providers_when_mailbox_sso_is_configured() {
    let e = env().await;
    let provider = crate::db::server::OidcProviderRecord {
        id: "example".into(),
        display_name: "Example".into(),
        issuer: "https://idp.example".into(),
        client_id: "client-id".into(),
        client_secret_sealed: None,
        redirect_uri: "https://mail.example.com/api/auth/oidc/example/callback".into(),
        scopes: "openid email profile".into(),
        enabled: true,
        trusted_admin_two_step: false,
        created_at: 1,
        updated_at: 1,
    };
    crate::db::server::with_server_db(&e.server_db, {
        let provider = provider.clone();
        move |c| crate::db::server::save_oidc_provider(c, &provider)
    })
    .await
    .unwrap();
    let off = call(&e.app, "GET", "/api/auth/providers", &[], None).await;
    assert_eq!(off.status, StatusCode::OK);
    assert_eq!(off.json["providers"], json!([]), "without the mailbox path SSO sign-in is not offered");

    let e = env_with(|c| {
        c.user_directory_command = None;
        c.sso_introspect_bind = Some("127.0.0.1:0".into());
        c.sso_introspect_secret_file = Some(format!("{}/sso-introspect.key", c.data_dir));
    })
    .await;
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &provider))
        .await
        .unwrap();
    let on = call(&e.app, "GET", "/api/auth/providers", &[], None).await;
    assert_eq!(on.status, StatusCode::OK);
    assert_eq!(on.json["providers"][0]["id"], "example");
    assert_eq!(on.json["providers"][0]["display_name"], "Example");
}

#[tokio::test]
async fn callback_signs_in_a_linked_identity_without_creating_an_account() {
    let issuer = crate::auth::oidc::tests::test_mock_oidc("http://LOCAL".into()).await;
    let e = env_with(|c| {
        c.user_directory_command = None;
        c.sso_introspect_bind = Some("127.0.0.1:0".into());
        c.sso_introspect_secret_file = Some(format!("{}/sso-introspect.key", c.data_dir));
    })
    .await;
    let provider = crate::db::server::OidcProviderRecord {
        id: "example".into(),
        display_name: "Example".into(),
        issuer: issuer.clone(),
        client_id: "client-id".into(),
        client_secret_sealed: crate::auth::oidc::seal_secret("client-secret"),
        redirect_uri: "https://mail.example.com/api/auth/oidc/example/callback".into(),
        scopes: "openid email profile offline_access".into(),
        enabled: true,
        trusted_admin_two_step: false,
        created_at: 1,
        updated_at: 1,
    };
    let link = crate::db::server::OidcLink {
        provider_id: "example".into(),
        issuer: issuer.clone(),
        subject: "alice-subject".into(),
        user_hash: crate::auth::user_data::hash_email("alice@example.com"),
        login: "alice@example.com".into(),
        email: Some("alice@example.com".into()),
        refresh_sealed: Some(crate::auth::oidc::seal_refresh("refresh-0").unwrap()),
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &provider))
        .await
        .unwrap();
    let link_saved = link.clone();
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_link(c, &link_saved, 1))
        .await
        .unwrap();
    let state = crate::auth::oidc::seal_state("nonce-test", "login", "example", "").unwrap();
    let resp = call(
        &e.app,
        "GET",
        &format!("/api/auth/oidc/example/callback?code=code&state={state}"),
        &[("cookie", "rav_oidc_signin=nonce-test.verifier".to_string())],
        None,
    )
    .await;
    assert_eq!(resp.status, StatusCode::SEE_OTHER, "{}", resp.json);
    assert_eq!(resp.headers.get("location").unwrap(), "/mail");
    let cookies = resp
        .headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect::<Vec<_>>();
    assert!(cookies.iter().any(|c| c.starts_with("rav_session_")), "{cookies:?}");
    assert!(cookies.iter().any(|c| c.starts_with("rav_browser=")), "{cookies:?}");
    assert!(cookies.iter().any(|c| c.starts_with("rav_oidc_signin=;") && c.contains("Max-Age=0")), "{cookies:?}");
    let session = e
        .app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/session")
                .header("cookie", cookies.join("; "))
                .header("x-active-account", cookies.iter().find_map(|c| c.strip_prefix("rav_session_").and_then(|c| c.split('=').next())).unwrap_or(""))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(session.status(), StatusCode::OK, "the SSO session works");
    let account_id = cookies
        .iter()
        .find_map(|c| c.strip_prefix("rav_session_").and_then(|c| c.split('=').next()))
        .unwrap();
    assert!(
        !e.admin.recently_authenticated(account_id),
        "SSO sign-in does not open the re-authentication window"
    );
    let updated = crate::db::server::with_server_db(&e.server_db, {
        let issuer = issuer.clone();
        move |c| crate::db::server::find_oidc_link_by_subject(c, &issuer, "alice-subject")
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(crate::auth::oidc::open_refresh(updated.refresh_sealed.as_deref().unwrap()).as_deref(), Some("refresh-1"));
}

#[tokio::test]
async fn internal_introspection_checks_the_secret_token_and_account_state() {
    let e = env_with(|c| {
        c.user_directory_command = None;
        c.sso_introspect_bind = Some("127.0.0.1:0".into());
        c.sso_introspect_secret_file = Some(format!("{}/sso-introspect.key", c.data_dir));
    })
    .await;
    let secret = "ab".repeat(32);
    std::fs::write(e._data.path().join("sso-introspect.key"), &secret).unwrap();
    let (token, account_id) = seed_provider_and_link(&e).await;
    let router = crate::routes::oidc::internal_router(Arc::new(crate::routes::oidc::InternalSso {
        config: e.config.clone(),
        server_db: e.server_db.clone(),
        db_pool_manager: e.db_pool_manager.clone(),
        store: e.store.clone(),
    }));

    let (status, body) = call_internal(&router, Some(&token), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["active"], false);

    let (status, body) = call_internal(&router, Some(&token), Some("wrong-secret")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["active"], false);

    let (status, body) = call_internal(&router, Some("not-a-token"), Some(&secret)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["active"], false);

    let (status, body) = call_internal(&router, Some(&token), Some(&secret)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["active"], true);
    assert_eq!(body["username"], "alice@example.com");

    e.db_pool_manager.flags().set_disabled("alice@example.com", true);
    let (status, body) = call_internal(&router, Some(&token), Some(&secret)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["active"], false, "a disabled account gets no mailbox login");
    e.db_pool_manager.flags().set_disabled("alice@example.com", false);
    let (status, body) = call_internal(&router, Some(&token), Some(&secret)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["active"], true);
    e.store.remove_account(&account_id);
    let (status, body) = call_internal(&router, Some(&token), Some(&secret)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["active"], false, "a signed-out session invalidates its mailbox tokens");
}


#[tokio::test]
async fn link_state_failures_return_to_settings_and_provider_is_url_encoded() {
    let e = env().await;
    let state = crate::auth::oidc::seal_state("nonce-link", "link", "example", "").unwrap();
    let link = call(
        &e.app,
        "GET",
        &format!("/api/auth/oidc/example/callback?state={state}"),
        &[],
        None,
    )
    .await;
    assert_eq!(link.status, StatusCode::SEE_OTHER, "{}", link.json);
    assert_eq!(
        link.headers.get("location").unwrap(),
        "/mail?sso=link_failed&provider=example#/settings/security",
        "a link failure with a valid link state goes back to Settings"
    );

    let encoded = call(&e.app, "GET", "/api/auth/oidc/bad%22id/callback", &[], None).await;
    assert_eq!(encoded.status, StatusCode::SEE_OTHER);
    let location = encoded.headers.get("location").unwrap().to_str().unwrap();
    assert!(location.contains("provider=bad%22id"), "{location}");
    assert!(!location.contains("bad\"id"), "{location}");
}

#[tokio::test]
async fn oidc_reauth_starts_a_provider_flow_and_callback_stamps_the_session() {
    let issuer = crate::auth::oidc::tests::test_mock_oidc("http://LOCAL".into()).await;
    let e = env_with(|c| {
        c.user_directory_command = None;
        c.sso_introspect_bind = Some("127.0.0.1:0".into());
        c.sso_introspect_secret_file = Some(format!("{}/sso-introspect.key", c.data_dir));
    })
    .await;
    let provider = crate::db::server::OidcProviderRecord {
        id: "example".into(),
        display_name: "Example".into(),
        issuer: issuer.clone(),
        client_id: "client-id".into(),
        client_secret_sealed: crate::auth::oidc::seal_secret("client-secret"),
        redirect_uri: "https://mail.example.com/api/auth/oidc/example/callback".into(),
        scopes: "openid email profile offline_access".into(),
        enabled: true,
        trusted_admin_two_step: false,
        created_at: 1,
        updated_at: 1,
    };
    let link = crate::db::server::OidcLink {
        provider_id: "example".into(),
        issuer: issuer.clone(),
        subject: "alice-subject".into(),
        user_hash: crate::auth::user_data::hash_email("alice@example.com"),
        login: "alice@example.com".into(),
        email: Some("alice@example.com".into()),
        refresh_sealed: Some(crate::auth::oidc::seal_refresh("refresh-0").unwrap()),
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &provider))
        .await
        .unwrap();
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_link(c, &link, 1))
        .await
        .unwrap();
    let (account_id, oidc_session) = add_oidc_session(
        &e,
        "alice@example.com",
        "example",
        &issuer,
        "alice-subject",
    )
    .await;

    let started = call(
        &e.app,
        "POST",
        "/api/auth/oidc/example/reauth",
        &oidc_session,
        Some(json!({ "return_to": "/mail#/settings/security" })),
    )
    .await;
    assert_eq!(started.status, StatusCode::OK, "{}", started.json);
    let url = started.json["url"].as_str().unwrap();
    assert!(url.starts_with(&issuer), "{}", started.json);
    assert!(url.contains("prompt=login") && url.contains("max_age=0"), "{url}");

    let extra = serde_json::to_string(&serde_json::json!({
        "account_id": account_id,
        "user_hash": crate::auth::user_data::hash_email("alice@example.com"),
        "return_to": "/mail#/settings/security",
    }))
    .unwrap();
    let state = crate::auth::oidc::seal_state("nonce-test", "reauth", "example", &extra).unwrap();
    let finished = call(
        &e.app,
        "GET",
        &format!("/api/auth/oidc/example/callback?code=code&state={state}"),
        &[("cookie", "rav_oidc_signin=nonce-test.verifier".to_string())],
        None,
    )
    .await;
    assert_eq!(finished.status, StatusCode::SEE_OTHER, "{}", finished.json);
    assert_eq!(finished.headers.get("location").unwrap(), "/mail#/settings/security");
    assert!(e.admin.recently_authenticated(&account_id), "provider confirmation refreshed the TTL");
}

#[tokio::test]
async fn oidc_admin_session_satisfies_admin_2fa_without_a_local_factor() {
    let e = env_with(|c| {
        c.rave_admin_require_2fa = true;
        c.user_directory_command = Some("true".into());
    })
    .await;
    let provider = crate::db::server::OidcProviderRecord {
        id: "example".into(),
        display_name: "Example".into(),
        issuer: "https://idp.example".into(),
        client_id: "client-id".into(),
        client_secret_sealed: None,
        redirect_uri: "https://mail.example.com/api/auth/oidc/example/callback".into(),
        scopes: "openid email profile".into(),
        enabled: true,
        trusted_admin_two_step: false,
        created_at: 1,
        updated_at: 1,
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &provider))
        .await
        .unwrap();
    let (account_id, oidc_session) = add_oidc_session(
        &e,
        "alice@example.com",
        "example",
        "https://idp.example",
        "alice-subject",
    )
    .await;
    e.admin.stamp(&account_id, std::time::Instant::now());

    let denied = call(&e.app, "GET", "/api/admin/sso/providers", &oidc_session, None).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN, "{}", denied.json);
    assert_eq!(denied.json["error"]["code"], "ADMIN_2FA_REQUIRED");

    let mut provider = crate::auth::oidc::provider_from_db(&e.server_db, "example").await.unwrap().unwrap();
    provider.trusted_admin_two_step = true;
    let record = crate::db::server::OidcProviderRecord {
        id: provider.id,
        display_name: provider.display_name,
        issuer: provider.issuer,
        client_id: provider.client_id,
        client_secret_sealed: crate::auth::oidc::seal_secret("secret"),
        redirect_uri: provider.redirect_uri,
        scopes: provider.scopes,
        enabled: provider.enabled,
        trusted_admin_two_step: true,
        created_at: 1,
        updated_at: 2,
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &record))
        .await
        .unwrap();
    let allowed = call(&e.app, "GET", "/api/admin/sso/providers", &oidc_session, None).await;
    assert_eq!(allowed.status, StatusCode::OK, "{}", allowed.json);
}

#[tokio::test]
async fn oidc_sessions_skip_the_local_password_change_gate_and_refuse_local_mfa_controls() {
    let e = env().await;
    let (account_id, oidc_session) = add_oidc_session(
        &e,
        "alice@example.com",
        "example",
        "https://idp.example",
        "alice-subject",
    )
    .await;
    e.admin.stamp(&account_id, std::time::Instant::now());
    e.db_pool_manager.flags().set_must_change("alice@example.com", true);

    let session = call(&e.app, "GET", "/api/auth/session", &oidc_session, None).await;
    assert_eq!(session.status, StatusCode::OK, "{}", session.json);
    assert_eq!(session.json["user"]["mustChangePassword"], false);
    assert_eq!(session.json["user"]["ssoProvider"], "example");

    let mfa = call(
        &e.app,
        "POST",
        "/api/mfa/passkey/register/complete",
        &oidc_session,
        Some(json!({ "nonce": "x", "credential": {} })),
    )
    .await;
    assert_eq!(mfa.status, StatusCode::FORBIDDEN, "{}", mfa.json);
    assert_eq!(mfa.json["error"]["code"], "SSO_SESSION");
}

#[tokio::test]
async fn link_cookie_is_host_prefixed_in_secure_deployments() {
    let e = env_with(|c| {
        c.cookie_secure = "true".into();
    })
    .await;
    let idp = mock_idp().await;
    create_provider(&e, "example", &idp.issuer).await;
    let started = call(
        &e.app,
        "POST",
        "/api/auth/oidc/example/link",
        &e.session,
        Some(json!({})),
    )
    .await;
    assert_eq!(started.status, StatusCode::OK, "{}", started.json);
    let cookie = started.headers.get("set-cookie").unwrap().to_str().unwrap();
    assert!(cookie.starts_with("__Host-rav_oidc_signin="), "{cookie}");
    assert!(cookie.contains("Path=/;"), "{cookie}");
    assert!(cookie.contains(" Secure;"), "{cookie}");
    let url = started.json["url"].as_str().unwrap();
    assert!(url.contains("prompt=select_account"), "{url}");
}

#[tokio::test]
async fn stale_auth_time_does_not_confirm_sso_reauth() {
    let e = env().await;
    let idp = mock_idp().await;
    create_provider(&e, "example", &idp.issuer).await;
    let (account_id, oidc_session) = add_oidc_session(
        &e,
        "alice@example.com",
        "example",
        &idp.issuer,
        "alice-subject",
    )
    .await;
    let started = call(
        &e.app,
        "POST",
        "/api/auth/oidc/example/reauth",
        &oidc_session,
        Some(json!({ "return_to": "/mail#/settings/security" })),
    )
    .await;
    assert_eq!(started.status, StatusCode::OK, "{}", started.json);
    let url = started.json["url"].as_str().unwrap();
    assert!(url.contains("prompt=login") && url.contains("max_age=0"), "{url}");
    let state = query_param(url, "state").unwrap();
    let nonce = query_param(url, "nonce").unwrap();
    let flow_cookie = header_cookie(&started.headers).expect("flow cookie");
    idp.set_nonce(&nonce);
    idp.set_extra(json!({
        "email": "alice@example.com",
        "email_verified": true,
        "auth_time": crate::auth::oidc::now() - 3600
    }));
    let headers = with_flow_cookie(&oidc_session, &flow_cookie);
    let finished = call(
        &e.app,
        "GET",
        &format!("/api/auth/oidc/example/callback?code=code&state={state}"),
        &headers,
        None,
    )
    .await;
    assert_eq!(finished.status, StatusCode::SEE_OTHER);
    let location = finished.headers.get("location").unwrap().to_str().unwrap();
    assert!(location.contains("sso=reauth_failed"), "{location}");
    assert!(!e.admin.recently_authenticated(&account_id), "stale auth_time must not stamp reauth");
}

#[tokio::test]
async fn unlink_ends_sessions_created_through_that_provider() {
    let e = env().await;
    let (account_id, oidc_session) = add_oidc_session(
        &e,
        "alice@example.com",
        "example",
        "https://idp.example",
        "alice-subject",
    )
    .await;
    e.admin.stamp(&account_id, std::time::Instant::now());
    assert!(e.store.get_session_for_account(&account_id).is_some());
    let unlink = call(
        &e.app,
        "POST",
        "/api/auth/oidc/example/unlink",
        &oidc_session,
        Some(json!({})),
    )
    .await;
    assert_eq!(unlink.status, StatusCode::OK, "{}", unlink.json);
    assert_eq!(unlink.json["removed"], true);
    assert!(e.store.get_session_for_account(&account_id).is_none(), "unlink signs out its SSO sessions");
}

#[tokio::test]
async fn disabling_changing_issuer_or_deleting_a_provider_ends_its_sessions() {
    for action in ["disable", "issuer", "delete"] {
        let e = env().await;
        let created = create_provider(&e, "example", "https://idp.example").await;
        assert_eq!(created.status, StatusCode::OK, "{}", created.json);
        let (account_id, _) = add_oidc_session(
            &e,
            "alice@example.com",
            "example",
            "https://idp.example",
            "alice-subject",
        )
        .await;
        assert!(e.store.get_session_for_account(&account_id).is_some());
        let answer = match action {
            "disable" => {
                let mut payload = provider_payload("example", "Example", "https://idp.example", "");
                payload["enabled"] = json!(false);
                payload["clearSecret"] = json!(false);
                call(&e.app, "PUT", "/api/admin/sso/providers/example", &e.session, Some(payload)).await
            }
            "issuer" => {
                let payload = provider_payload("example", "Example", "https://idp2.example", "");
                call(&e.app, "PUT", "/api/admin/sso/providers/example", &e.session, Some(payload)).await
            }
            _ => call(&e.app, "DELETE", "/api/admin/sso/providers/example", &e.session, None).await,
        };
        assert_eq!(answer.status, StatusCode::OK, "{action}: {}", answer.json);
        assert!(e.store.get_session_for_account(&account_id).is_none(), "{action} ends SSO sessions");
    }
}

#[tokio::test]
async fn oidc_session_without_a_valid_marker_is_dropped() {
    let e = env().await;
    seed_session_link(&e, "alice@example.com", "example", "https://idp.example", "alice-subject").await;
    let browser = e.store.create_browser();
    let user_hash = crate::auth::user_data::hash_email("alice@example.com");
    let (token, account_id) = e.store.add_account_to_browser(
        &browser,
        "alice@example.com".into(),
        "ordinary-password".into(),
        user_hash,
        crate::auth::session::ServerEndpoint { host: "imap.example.com".into(), port: 993, tls: true },
        crate::auth::session::ServerEndpoint { host: "smtp.example.com".into(), port: 587, tls: true },
    );
    e.store.set_auth_method(&account_id, crate::auth::session::AuthMethod::Oidc);
    let headers = auth_headers(&browser, &account_id, &token);
    let session = call(&e.app, "GET", "/api/auth/session", &headers, None).await;
    assert_eq!(session.status, StatusCode::UNAUTHORIZED);
    assert_eq!(session.json["error"]["code"], "ACCOUNT_SESSION_EXPIRED");
    assert!(e.store.get_session_for_account(&account_id).is_none(), "the invalid session was removed");
}

#[tokio::test]
async fn a_disabled_provider_rejects_its_existing_browser_sessions() {
    let e = env().await;
    let (account_id, oidc_session) = add_oidc_session(
        &e,
        "alice@example.com",
        "example",
        "https://idp.example",
        "alice-subject",
    )
    .await;
    // Simulate a provider disabled outside the admin route while the session lives.
    let provider = crate::auth::oidc::provider_from_db(&e.server_db, "example").await.unwrap().unwrap();
    let record = crate::db::server::OidcProviderRecord {
        id: provider.id,
        display_name: provider.display_name,
        issuer: provider.issuer,
        client_id: provider.client_id,
        client_secret_sealed: crate::auth::oidc::seal_secret("secret"),
        redirect_uri: provider.redirect_uri,
        scopes: provider.scopes,
        enabled: false,
        trusted_admin_two_step: false,
        created_at: 1,
        updated_at: 2,
    };
    crate::db::server::with_server_db(&e.server_db, move |c| crate::db::server::save_oidc_provider(c, &record))
        .await
        .unwrap();
    let session = call(&e.app, "GET", "/api/auth/session", &oidc_session, None).await;
    assert_eq!(session.status, StatusCode::UNAUTHORIZED);
    assert!(e.store.get_session_for_account(&account_id).is_none());
}
