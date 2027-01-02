use crate::common::{
    TestUser, auth_header, call_and_read_body_json, call_and_read_body_json_with_status,
    create_test_app_and_login, login_as,
};
use actix_http::Request;
use actix_multipart_rfc7578::client::multipart;
use actix_web::{
    Error,
    body::to_bytes,
    dev::{Service, ServiceResponse},
    http::{StatusCode, header},
    test,
};
use arcadia_common::nzb::compress_nzb_gzip;
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{
        nzb::{
            ModerateNzbReleaseRequest, NzbAnimeWatchlistRow, NzbPushTargetRow, NzbReleaseDetail,
            NzbReleaseStatus, NzbReleaseSummary, NzbSearchResponse, UpsertAnimeWatchlistRequest,
            UpsertNzbIntegrationRequest,
        },
        user::{APIKeyScope, CreatedAPIKey, UserCreatedAPIKey, UserPermission},
    },
};
use sqlx::PgPool;
use std::io::Cursor;
use std::sync::Arc;

const SAMPLE_NZB: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE nzb PUBLIC "-//newzBin//DTD NZB 1.1//EN" "http://www.newzbin.com/DTD/nzb/nzb-1.1.dtd">
<nzb xmlns="http://www.newzbin.com/DTD/2003/nzb">
  <head>
    <meta type="title">[SubsPlease] Sousou no Frieren - 12 (1080p) [DEADBEEF]</meta>
    <meta type="category">TV &gt; Anime</meta>
  </head>
  <file poster="sulmar@example.invalid" date="1735400000" subject='[SubsPlease] Sousou no Frieren - 12 "frieren_12.mkv" yEnc (1/2)'>
    <groups>
      <group>alt.binaries.multimedia.anime</group>
    </groups>
    <segments>
      <segment bytes="1024000" number="1">sulmar-001@example.invalid</segment>
      <segment bytes="512000" number="2">sulmar-002@example.invalid</segment>
    </segments>
  </file>
</nzb>"#;

async fn grant_nzb_permissions_to_user(pool: &PgPool, username: &str) {
    sqlx::query(
        r#"
        UPDATE users
        SET permissions = array_cat(
            permissions,
            ARRAY['upload_nzb', 'download_nzb', 'moderate_nzb', 'manage_nzb_integrations']::user_permissions_enum[]
        )
        WHERE username = $1
        "#,
    )
    .bind(username)
    .execute(pool)
    .await
    .unwrap();
}

async fn upload_nzb_request<S>(
    service: &S,
    token: &str,
    filename: &str,
    bytes: Vec<u8>,
    category_id: &str,
) -> ServiceResponse
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let mut form = multipart::Form::default();
    form.add_reader_file("nzb_file", Cursor::new(bytes), filename);
    form.add_text("category_id", category_id);
    form.add_text("tmdb_id", "tv/209867");
    if filename == "frieren_12.nzb" {
        form.add_reader_file(
            "nfo_file",
            Cursor::new(b"Audio\nLanguage : Portuguese (Brazil)\n".to_vec()),
            "frieren_12.nfo",
        );
    }
    let req = test::TestRequest::post()
        .uri("/api/nzb")
        .insert_header(auth_header(token))
        .insert_header((header::CONTENT_TYPE, form.content_type()))
        .set_payload(to_bytes(multipart::Body::from(form)).await.unwrap())
        .to_request();
    test::call_service(service, req).await
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group", "with_test_edition_group"))]
async fn test_nzb_end_to_end_and_newznab_contract(pool: PgPool) {
    let raw_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;
    let regular_user = login_as(&service, TestUser::EditArtist).await;
    grant_nzb_permissions_to_user(&raw_pool, "user_basic").await;

    // 1. Upload plain NZB -> 201 Created
    let res = upload_nzb_request(
        &service,
        &user.token,
        "frieren_12.nzb",
        SAMPLE_NZB.as_bytes().to_vec(),
        "5070",
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = to_bytes(res.into_body()).await.unwrap();
    let env: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let created: NzbReleaseSummary = serde_json::from_value(env["data"].clone()).unwrap();
    assert_eq!(created.newznab_category_id, 5070);
    assert_eq!(created.file_count, 1);
    assert_eq!(created.segment_count, 2);
    assert_eq!(created.tmdb_id.as_deref(), Some("209867"));
    assert!(created.languages.iter().any(|l| l == "pt-BR"));
    assert!(!created.is_semantic_duplicate);

    // Bonus points NzbUploadReward awarded on approved upload
    let bp_logs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::BIGINT FROM bonus_points_logs WHERE action = 'nzb_upload_reward' AND item_id = $1",
    )
    .bind(created.id)
    .fetch_one(&raw_pool)
    .await
    .unwrap();
    assert_eq!(bp_logs, 1);

    // 2. Duplicate binary NZB -> 409 Conflict
    let dup_res = upload_nzb_request(
        &service,
        &user.token,
        "frieren_12_dup.nzb",
        SAMPLE_NZB.as_bytes().to_vec(),
        "5070",
    )
    .await;
    assert_eq!(dup_res.status(), StatusCode::CONFLICT);

    // 3. Semantic duplicate (reordered segments + gzipped) -> 201 with is_semantic_duplicate == true
    let reordered = SAMPLE_NZB
        .replace("12 (1080p)", "12 REPACK (1080p)")
        .replace(
            "<segment bytes=\"1024000\" number=\"1\">sulmar-001@example.invalid</segment>\n      <segment bytes=\"512000\" number=\"2\">sulmar-002@example.invalid</segment>",
            "<segment bytes=\"512000\" number=\"2\">sulmar-002@example.invalid</segment>\n      <segment bytes=\"1024000\" number=\"1\">sulmar-001@example.invalid</segment>",
        );
    let gz = compress_nzb_gzip(reordered.as_bytes()).unwrap();
    let sem_res = upload_nzb_request(&service, &user.token, "frieren_12.nzb.gz", gz, "5070").await;
    assert_eq!(sem_res.status(), StatusCode::CREATED);
    let sem_body = to_bytes(sem_res.into_body()).await.unwrap();
    let sem_env: serde_json::Value = serde_json::from_slice(&sem_body).unwrap();
    let sem_created: NzbReleaseSummary = serde_json::from_value(sem_env["data"].clone()).unwrap();
    assert!(sem_created.is_semantic_duplicate);

    // 4. FTS + pg_trgm search filtered by anime category 5070
    let search_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb?q=Frieren&category_id=5070")
        .to_request();
    let search_res: NzbSearchResponse = call_and_read_body_json(&service, search_req).await;
    assert_eq!(search_res.total, 2);

    // 5. Detail & Download increments grab_count and records download history
    let detail_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", created.id))
        .to_request();
    let detail: NzbReleaseDetail = call_and_read_body_json(&service, detail_req).await;
    assert_eq!(detail.files.len(), 1);

    let dl_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}/download", created.id))
        .to_request();
    let dl_res = test::call_service(&service, dl_req).await;
    assert_eq!(dl_res.status(), StatusCode::OK);
    assert_eq!(
        dl_res
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap(),
        "application/x-nzb"
    );
    let dl_bytes = to_bytes(dl_res.into_body()).await.unwrap();
    assert!(
        std::str::from_utf8(&dl_bytes)
            .unwrap()
            .contains("sulmar-001@example.invalid")
    );

    let history_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::BIGINT FROM nzb_download_history WHERE nzb_release_id = $1",
    )
    .bind(created.id)
    .fetch_one(&raw_pool)
    .await
    .unwrap();
    assert_eq!(history_count, 1);

    // 6. Newznab API tests
    let caps_req = test::TestRequest::get()
        .uri("/api/newznab?t=caps")
        .to_request();
    let caps_res = test::call_service(&service, caps_req).await;
    assert_eq!(caps_res.status(), StatusCode::OK);
    let caps_xml =
        String::from_utf8(to_bytes(caps_res.into_body()).await.unwrap().to_vec()).unwrap();
    assert!(caps_xml.contains(r#"id="5070" name="Anime""#));

    let bad_key_req = test::TestRequest::get()
        .uri("/api/newznab?t=search&apikey=invalid_key")
        .to_request();
    let bad_key_xml = String::from_utf8(
        to_bytes(test::call_service(&service, bad_key_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(bad_key_xml.contains(r#"code="100""#));

    let key_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/api-keys")
        .set_json(UserCreatedAPIKey {
            name: "sulmar_newznab".into(),
            scopes: vec![APIKeyScope::Nzb],
            daily_download_limit: None,
            daily_search_limit: None,
        })
        .to_request();
    let api_key: CreatedAPIKey =
        call_and_read_body_json_with_status(&service, key_req, StatusCode::CREATED).await;

    let tv_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=tvsearch&apikey={}&tmdbid=209867",
            api_key.value
        ))
        .to_request();
    let tv_xml = String::from_utf8(
        to_bytes(test::call_service(&service, tv_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(tv_xml.contains("<rss version=\"2.0\""));
    assert!(tv_xml.contains("Frieren"));
    assert!(tv_xml.contains(r#"name="category" value="5070""#));

    // Multi-category Newznab query (5040,5070) must match anime release in 5070
    let multicat_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=tvsearch&apikey={}&cat=5040,5070",
            api_key.value
        ))
        .to_request();
    let multicat_xml = String::from_utf8(
        to_bytes(test::call_service(&service, multicat_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(multicat_xml.contains("Frieren"));

    // API key with APIKeyScope::Nzb can reach /api/nzb but NOT /api/nzb/integrations
    let apikey_nzb_ok = test::TestRequest::get()
        .uri("/api/nzb")
        .insert_header(("api-key", api_key.value.as_str()))
        .to_request();
    assert_eq!(
        test::call_service(&service, apikey_nzb_ok).await.status(),
        StatusCode::OK
    );
    let apikey_int_get_forbidden = test::TestRequest::get()
        .uri("/api/nzb/integrations")
        .insert_header(("api-key", api_key.value.as_str()))
        .to_request();
    assert_eq!(
        test::call_service(&service, apikey_int_get_forbidden)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    let apikey_int_post_forbidden = test::TestRequest::post()
        .uri("/api/nzb/integrations")
        .insert_header(("api-key", api_key.value.as_str()))
        .set_json(UpsertNzbIntegrationRequest {
            slug: "via-api-key".into(),
            display_name: "Blocked".into(),
            kind: "webhook".into(),
            base_url: "https://example.invalid".into(),
            enabled: false,
            allow_private_lan: false,
            timeout_seconds: 5,
            max_retries: 0,
            secret_env_key: None,
            options: Some(serde_json::json!({})),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, apikey_int_post_forbidden)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );

    // Regular user without download_nzb gets Newznab code="102" on t=get
    let regular_key_req = test::TestRequest::post()
        .insert_header(auth_header(&regular_user.token))
        .uri("/api/users/api-keys")
        .set_json(UserCreatedAPIKey {
            name: "no_dl_newznab".into(),
            scopes: vec![APIKeyScope::Nzb],
            daily_download_limit: None,
            daily_search_limit: None,
        })
        .to_request();
    let regular_api_key: CreatedAPIKey =
        call_and_read_body_json_with_status(&service, regular_key_req, StatusCode::CREATED).await;
    let denied_get_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=get&id={}&apikey={}",
            created.id, regular_api_key.value
        ))
        .to_request();
    let denied_get_xml = String::from_utf8(
        to_bytes(
            test::call_service(&service, denied_get_req)
                .await
                .into_body(),
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(denied_get_xml.contains(r#"code="102""#));

    let get_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=get&id={}&apikey={}",
            created.id, api_key.value
        ))
        .to_request();
    let get_res = test::call_service(&service, get_req).await;
    assert_eq!(get_res.status(), StatusCode::OK);

    // Newznab t=details & t=getnfo
    let details_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=details&id={}&apikey={}",
            created.id, api_key.value
        ))
        .to_request();
    let details_xml = String::from_utf8(
        to_bytes(test::call_service(&service, details_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(details_xml.contains("Frieren"));
    assert!(details_xml.contains("Portuguese (Brazil)"));
    assert!(details_xml.contains(r#"name="password" value="0""#));

    let nfo_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=getnfo&id={}&apikey={}",
            created.id, api_key.value
        ))
        .to_request();
    let nfo_res = test::call_service(&service, nfo_req).await;
    assert_eq!(nfo_res.status(), StatusCode::OK);
    let nfo_text =
        String::from_utf8(to_bytes(nfo_res.into_body()).await.unwrap().to_vec()).unwrap();
    assert!(nfo_text.contains("Portuguese (Brazil)"));

    // Daily quota enforcement (daily_search_limit = 1) + rotation
    let quota_key_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/api-keys")
        .set_json(UserCreatedAPIKey {
            name: "quota_key".into(),
            scopes: vec![APIKeyScope::Nzb],
            daily_download_limit: Some(1),
            daily_search_limit: Some(1),
        })
        .to_request();
    let quota_key: CreatedAPIKey =
        call_and_read_body_json_with_status(&service, quota_key_req, StatusCode::CREATED).await;
    let q1_req = test::TestRequest::get()
        .uri(&format!("/api/newznab?t=search&apikey={}", quota_key.value))
        .to_request();
    let q1_xml = String::from_utf8(
        to_bytes(test::call_service(&service, q1_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(q1_xml.contains("<rss"));
    let q2_req = test::TestRequest::get()
        .uri(&format!("/api/newznab?t=search&apikey={}", quota_key.value))
        .to_request();
    let q2_xml = String::from_utf8(
        to_bytes(test::call_service(&service, q2_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(q2_xml.contains(r#"code="500""#));

    // REST /api/nzb and Newznab t=getnfo must also enforce the same exhausted daily quota
    let rest_quota_req = test::TestRequest::get()
        .uri("/api/nzb")
        .insert_header(("api-key", quota_key.value.as_str()))
        .to_request();
    assert_eq!(
        test::call_service(&service, rest_quota_req).await.status(),
        StatusCode::TOO_MANY_REQUESTS
    );
    let getnfo_quota_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=getnfo&id={}&apikey={}",
            created.id, quota_key.value
        ))
        .to_request();
    let getnfo_quota_xml = String::from_utf8(
        to_bytes(
            test::call_service(&service, getnfo_quota_req)
                .await
                .into_body(),
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(getnfo_quota_xml.contains(r#"code="500""#));

    // Spoofed Host header must never appear inside Newznab RSS links carrying apikey
    let spoof_req = test::TestRequest::get()
        .insert_header(("Host", "evil.example"))
        .uri(&format!("/api/newznab?t=search&apikey={}", api_key.value))
        .to_request();
    let spoof_xml = String::from_utf8(
        to_bytes(test::call_service(&service, spoof_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(!spoof_xml.contains("evil.example"));

    // Invalid imdb_id returns 0 rows (never drops filter); max_age_days=0 does not filter out releases
    let bad_imdb_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb?imdb_id=not-an-imdb-id")
        .to_request();
    let bad_imdb: NzbSearchResponse = call_and_read_body_json(&service, bad_imdb_req).await;
    assert_eq!(bad_imdb.total, 0);
    let zero_age_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb?max_age_days=0")
        .to_request();
    let zero_age: NzbSearchResponse = call_and_read_body_json(&service, zero_age_req).await;
    assert!(zero_age.total >= 1);

    // Clearable metadata field via clear_fields
    let clear_req = test::TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", created.id))
        .set_json(serde_json::json!({ "clear_fields": ["anilist_id"] }))
        .to_request();
    let cleared: NzbReleaseSummary = call_and_read_body_json(&service, clear_req).await;
    assert_eq!(cleared.anilist_id, None);

    // Approved -> Pending -> Approved must NOT award a second NzbUploadReward
    let to_pending = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}/moderation", created.id))
        .set_json(ModerateNzbReleaseRequest {
            status: NzbReleaseStatus::Pending,
            reason: Some("recheck".into()),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, to_pending).await.status(),
        StatusCode::OK
    );
    let back_approved = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}/moderation", created.id))
        .set_json(ModerateNzbReleaseRequest {
            status: NzbReleaseStatus::Approved,
            reason: Some("re-approved".into()),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, back_approved).await.status(),
        StatusCode::OK
    );
    let bp_rewards: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bonus_points_logs WHERE action = 'nzb_upload_reward' AND item_id = $1",
    )
    .bind(created.id)
    .fetch_one(&raw_pool)
    .await
    .unwrap();
    assert_eq!(bp_rewards, 1);

    let rotate_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri(&format!(
            "/api/users/api-keys/{}/rotate",
            api_key.api_key.id
        ))
        .to_request();
    let rotated: CreatedAPIKey = call_and_read_body_json(&service, rotate_req).await;
    assert_ne!(rotated.value, api_key.value);
    let old_key_req = test::TestRequest::get()
        .uri(&format!("/api/newznab?t=search&apikey={}", api_key.value))
        .to_request();
    let old_key_xml = String::from_utf8(
        to_bytes(test::call_service(&service, old_key_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(old_key_xml.contains(r#"code="100""#));
    let new_key_req = test::TestRequest::get()
        .uri(&format!("/api/newznab?t=search&apikey={}", rotated.value))
        .to_request();
    let new_key_xml = String::from_utf8(
        to_bytes(test::call_service(&service, new_key_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(new_key_xml.contains("<rss"));

    // Anime watchlist CRUD matching indexed release
    let wl_add_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/watchlist")
        .set_json(UpsertAnimeWatchlistRequest {
            title: "Frieren".into(),
            anilist_id: Some("154587".into()),
            status: "watching".into(),
            watched_episodes: 11,
            total_episodes: Some(28),
            notify_new_releases: true,
        })
        .to_request();
    let wl_row: NzbAnimeWatchlistRow = call_and_read_body_json(&service, wl_add_req).await;
    assert!(wl_row.matched_releases >= 1);
    let wl_del_req = test::TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/anime/watchlist/{}", wl_row.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, wl_del_req).await.status(),
        StatusCode::NO_CONTENT
    );

    // Push targets endpoint accessible to downloaders without exposing base_url/secrets
    let nzbget_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/integrations")
        .set_json(UpsertNzbIntegrationRequest {
            slug: "nzbget-main".into(),
            display_name: "NZBGet Test".into(),
            kind: "nzbget".into(),
            base_url: "http://192.168.1.50:6789".into(),
            enabled: true,
            allow_private_lan: true,
            timeout_seconds: 10,
            max_retries: 1,
            secret_env_key: Some("ARCADIA_NZB_INTEGRATION_NZBGET".into()),
            options: Some(serde_json::json!({})),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, nzbget_req).await.status(),
        StatusCode::OK
    );
    let push_targets_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/push-targets")
        .to_request();
    let push_targets: Vec<NzbPushTargetRow> =
        call_and_read_body_json(&service, push_targets_req).await;
    assert!(push_targets.iter().any(|t| t.kind == "nzbget"));

    let unknown_fn_req = test::TestRequest::get()
        .uri(&format!("/api/newznab?t=bogus&apikey={}", rotated.value))
        .to_request();
    let unknown_fn_xml = String::from_utf8(
        to_bytes(
            test::call_service(&service, unknown_fn_req)
                .await
                .into_body(),
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(unknown_fn_xml.contains(r#"code="202""#));

    let missing_item_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=get&id=999999&apikey={}",
            rotated.value
        ))
        .to_request();
    let missing_item_xml = String::from_utf8(
        to_bytes(
            test::call_service(&service, missing_item_req)
                .await
                .into_body(),
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(missing_item_xml.contains(r#"code="300""#));

    // 7. Moderation & soft delete
    let mod_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}/moderation", created.id))
        .set_json(ModerateNzbReleaseRequest {
            status: NzbReleaseStatus::FlaggedDuplicate,
            reason: Some("reviewed by Sulmar".into()),
        })
        .to_request();
    let moderated: NzbReleaseSummary = call_and_read_body_json(&service, mod_req).await;
    assert_eq!(moderated.status, NzbReleaseStatus::FlaggedDuplicate);

    // Non-moderator must NOT see non-approved releases in search, detail, or download
    let non_mod_search_req = test::TestRequest::get()
        .insert_header(auth_header(&regular_user.token))
        .uri("/api/nzb?status=flagged_duplicate")
        .to_request();
    let non_mod_search: NzbSearchResponse =
        call_and_read_body_json(&service, non_mod_search_req).await;
    assert_eq!(non_mod_search.total, 1); // only approved semantic duplicate is visible

    let non_mod_detail_req = test::TestRequest::get()
        .insert_header(auth_header(&regular_user.token))
        .uri(&format!("/api/nzb/{}", created.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, non_mod_detail_req)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );

    // Grant download_nzb only (not moderate_nzb) and confirm non-approved download is 404
    sqlx::query(
        "UPDATE users SET permissions = array_append(permissions, 'download_nzb'::user_permissions_enum) WHERE username = 'user_edit_art'",
    )
    .execute(&raw_pool)
    .await
    .unwrap();
    let non_mod_dl_req = test::TestRequest::get()
        .insert_header(auth_header(&regular_user.token))
        .uri(&format!("/api/nzb/{}/download", created.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, non_mod_dl_req).await.status(),
        StatusCode::NOT_FOUND
    );

    // Moderator can still view detail of flagged_duplicate release
    let mod_detail_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", created.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, mod_detail_req).await.status(),
        StatusCode::OK
    );

    // Batch import with 0 files -> 400 Bad Request
    let empty_batch = multipart::Form::default();
    let empty_batch_req = test::TestRequest::post()
        .uri("/api/nzb/import")
        .insert_header(auth_header(&user.token))
        .insert_header((header::CONTENT_TYPE, empty_batch.content_type()))
        .set_payload(to_bytes(multipart::Body::from(empty_batch)).await.unwrap())
        .to_request();
    assert_eq!(
        test::call_service(&service, empty_batch_req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // Normal user checking their own import job writes 0 unauthorized_accesses rows
    let job_id: i64 = sqlx::query_scalar(
        "INSERT INTO nzb_import_jobs (created_by_id, status, total_items) VALUES (101, 'completed', 1) RETURNING id",
    )
    .fetch_one(&raw_pool)
    .await
    .unwrap();
    let unauth_before: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::BIGINT FROM unauthorized_accesses")
            .fetch_one(&raw_pool)
            .await
            .unwrap();
    let own_job_req = test::TestRequest::get()
        .insert_header(auth_header(&regular_user.token))
        .uri(&format!("/api/nzb/import/{job_id}"))
        .to_request();
    assert_eq!(
        test::call_service(&service, own_job_req).await.status(),
        StatusCode::OK
    );
    let unauth_after: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::BIGINT FROM unauthorized_accesses")
            .fetch_one(&raw_pool)
            .await
            .unwrap();
    assert_eq!(unauth_before, unauth_after);

    let del_req = test::TestRequest::delete()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", created.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, del_req).await.status(),
        StatusCode::NO_CONTENT
    );

    // 8. Integration SSRF & excluded kind rejection
    let ssrf_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/integrations")
        .set_json(UpsertNzbIntegrationRequest {
            slug: "bad-meta".into(),
            display_name: "Meta".into(),
            kind: "webhook".into(),
            base_url: "http://169.254.169.254/latest/meta-data/".into(),
            enabled: true,
            allow_private_lan: true,
            timeout_seconds: 5,
            max_retries: 0,
            secret_env_key: None,
            options: Some(serde_json::json!({})),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, ssrf_req).await.status(),
        StatusCode::BAD_REQUEST
    );

    let excluded_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/integrations")
        .set_json(UpsertNzbIntegrationRequest {
            slug: "nope-tg".into(),
            display_name: "Nope".into(),
            kind: "telegram".into(),
            base_url: "https://example.invalid".into(),
            enabled: false,
            allow_private_lan: false,
            timeout_seconds: 5,
            max_retries: 0,
            secret_env_key: None,
            options: Some(serde_json::json!({})),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, excluded_req).await.status(),
        StatusCode::BAD_REQUEST
    );

    let bad_env_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/integrations")
        .set_json(UpsertNzbIntegrationRequest {
            slug: "bad-env".into(),
            display_name: "BadEnv".into(),
            kind: "webhook".into(),
            base_url: "https://example.invalid".into(),
            enabled: false,
            allow_private_lan: false,
            timeout_seconds: 5,
            max_retries: 0,
            secret_env_key: Some("ARCADIA_DATABASE__PASSWORD".into()),
            options: Some(serde_json::json!({})),
        })
        .to_request();
    assert_eq!(
        test::call_service(&service, bad_env_req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // ensure compiler keeps UserPermission referenced
    let _ = UserPermission::UploadNzb;

    // 8. TitleGroup + EditionGroup linking, anonymous masking, Home & Catalog integration, and failed-push quota refund
    let anon_xml = SAMPLE_NZB.replace("sulmar-001", "anon-tg-001");
    let mut tg_form = multipart::Form::default();
    tg_form.add_reader_file(
        "nzb_file",
        Cursor::new(anon_xml.into_bytes()),
        "beatles_nzb.nzb",
    );
    tg_form.add_text("category_id", "3040");
    tg_form.add_text("edition_group_id", "1");
    tg_form.add_text("anonymous", "true");
    let tg_upload_req = test::TestRequest::post()
        .uri("/api/nzb")
        .insert_header(auth_header(&user.token))
        .insert_header((header::CONTENT_TYPE, tg_form.content_type()))
        .set_payload(to_bytes(multipart::Body::from(tg_form)).await.unwrap())
        .to_request();
    let tg_created: NzbReleaseSummary =
        call_and_read_body_json_with_status(&service, tg_upload_req, StatusCode::CREATED).await;
    assert_eq!(tg_created.title_group_id, Some(1));
    assert_eq!(tg_created.edition_group_id, Some(1));
    assert_eq!(
        tg_created.title_group_name.as_deref(),
        Some("Love Me Do / P.S. I Love You")
    );
    assert!(
        tg_created
            .cover_url
            .as_deref()
            .is_some_and(|c| c.starts_with("https://"))
    );
    assert!(tg_created.uploaded_as_anonymous);
    assert_eq!(tg_created.uploaded_by_id, 0);
    assert_eq!(tg_created.uploaded_by_username, "anonymous");

    sqlx::query(
        "UPDATE title_groups SET name_aliases = ARRAY['Sousou no Frieren','Frieren'] WHERE id = 1",
    )
    .execute(&raw_pool)
    .await
    .unwrap();
    for term in ["Sousou%20no%20Frieren", "Friren"] {
        let alias_req = test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri(&format!(
                "/api/nzb?q={term}&title_group_id=1&is_batch={}",
                tg_created.is_batch
            ))
            .to_request();
        let matches: NzbSearchResponse = call_and_read_body_json(&service, alias_req).await;
        assert_eq!(matches.total, 1);
        assert!(matches.items.iter().any(|item| item.id == tg_created.id));
    }
    let report = test::TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", tg_created.id))
        .set_json(serde_json::json!({"availability":"partial"}))
        .to_request();
    let observed: NzbReleaseSummary = call_and_read_body_json(&service, report).await;
    assert_eq!(observed.availability.as_deref(), Some("partial"));
    assert!(observed.availability_checked_at.is_some());

    // Mismatched (title_group_id=1, edition_group_id=2) must fail with 400 Bad Request
    let mismatch_req = test::TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", tg_created.id))
        .set_json(serde_json::json!({
            "title_group_id": 1,
            "edition_group_id": 2
        }))
        .to_request();
    assert_eq!(
        test::call_service(&service, mismatch_req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // Batch filter title_group_ids: invalid -> empty, valid -> finds release
    let bad_tg_ids_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb?title_group_ids=abc")
        .to_request();
    let bad_tg_ids_res: NzbSearchResponse = call_and_read_body_json(&service, bad_tg_ids_req).await;
    assert_eq!(bad_tg_ids_res.total, 0);

    let ok_tg_ids_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb?title_group_ids=1,2")
        .to_request();
    let ok_tg_ids_res: NzbSearchResponse = call_and_read_body_json(&service, ok_tg_ids_req).await;
    assert_eq!(ok_tg_ids_res.total, 1);

    // Structured Catalog (/api/search/torrents/lite) & Home (/api/home) include NZB-backed TitleGroup 1
    let catalog_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/search/torrents/lite?page=1&page_size=10&order_by_column=torrent_created_at&order_by_direction=desc&title_group_include_empty_groups=false")
        .to_request();
    let catalog_res: serde_json::Value = call_and_read_body_json(&service, catalog_req).await;
    assert!(
        catalog_res["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tg| tg["id"].as_i64() == Some(1))
    );

    let home_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/home")
        .to_request();
    let home_json: serde_json::Value =
        call_and_read_body_json_with_status(&service, home_req, StatusCode::CREATED).await;
    assert!(
        home_json["latest_uploads"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tg| tg["id"].as_i64() == Some(1))
    );
    assert!(home_json["stats"]["titles"].as_i64().unwrap_or(0) >= 1);

    // Failed outbound push refunds daily download quota slot
    let refund_target_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/integrations")
        .set_json(UpsertNzbIntegrationRequest {
            slug: "nzbget-unreachable-local".into(),
            display_name: "NZBGet Unreachable".into(),
            kind: "nzbget".into(),
            base_url: "http://192.168.254.254:1".into(),
            enabled: true,
            allow_private_lan: true,
            timeout_seconds: 1,
            max_retries: 0,
            secret_env_key: None,
            options: Some(serde_json::json!({})),
        })
        .to_request();
    let refund_target: serde_json::Value =
        call_and_read_body_json(&service, refund_target_req).await;
    let refund_int_id = refund_target["id"].as_i64().unwrap();

    let dl_quota_key_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/api-keys")
        .set_json(UserCreatedAPIKey {
            name: "push-refund-key".into(),
            scopes: vec![APIKeyScope::Nzb],
            daily_download_limit: Some(1),
            daily_search_limit: None,
        })
        .to_request();
    let dl_quota_key: CreatedAPIKey =
        call_and_read_body_json_with_status(&service, dl_quota_key_req, StatusCode::CREATED).await;

    let fail_push_req = test::TestRequest::post()
        .insert_header(("api-key", dl_quota_key.value.as_str()))
        .uri(&format!("/api/nzb/{}/push", tg_created.id))
        .set_json(serde_json::json!({ "integration_id": refund_int_id }))
        .to_request();
    assert_eq!(
        test::call_service(&service, fail_push_req).await.status(),
        StatusCode::BAD_GATEWAY
    );

    // Since the push failed, the single daily download quota slot was refunded and direct download still succeeds
    let ok_dl_req = test::TestRequest::get()
        .insert_header(("api-key", dl_quota_key.value.as_str()))
        .uri(&format!("/api/nzb/{}/download", tg_created.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, ok_dl_req).await.status(),
        StatusCode::OK
    );

    // Now the 1/day quota is genuinely consumed, so the next download returns 429
    let exhausted_dl_req = test::TestRequest::get()
        .insert_header(("api-key", dl_quota_key.value.as_str()))
        .uri(&format!("/api/nzb/{}/download", tg_created.id))
        .to_request();
    assert_eq!(
        test::call_service(&service, exhausted_dl_req)
            .await
            .status(),
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_myanimelist_top_import_and_collage_sync(pool: PgPool) {
    use actix_web::{App, HttpResponse, HttpServer, web};
    use arcadia_api::{
        config::Config,
        handlers::nzb::mal::{ImportMalAnimeResponse, MalTopResponse, SyncMalCollageResponse},
    };

    sqlx::query(
        "UPDATE users SET permissions = permissions || ARRAY['upload_nzb'::user_permissions_enum, 'download_nzb'::user_permissions_enum, 'moderate_nzb'::user_permissions_enum, 'edit_collage'::user_permissions_enum, 'edit_title_group'::user_permissions_enum] WHERE id = 100",
    )
    .execute(&pool)
    .await
    .unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let mock_server = HttpServer::new(|| {
        App::new()
            .route(
                "/v4/top/anime",
                web::get().to(|| async {
                    HttpResponse::Ok().json(serde_json::json!({
                        "data": [
                            {
                                "mal_id": 60022,
                                "rank": 1,
                                "title": "ONE PIECE FAN LETTER",
                                "title_english": "One Piece Fan Letter",
                                "title_japanese": "ONE PIECE FAN LETTER",
                                "title_synonyms": ["OP Special 25th"],
                                "type": "Special",
                                "episodes": 1,
                                "score": 8.90,
                                "year": 2024,
                                "synopsis": "Special 25th anniversary episode.",
                                "images": {
                                    "jpg": {
                                        "large_image_url": "https://cdn.example/op_fan_letter.jpg"
                                    }
                                },
                                "studios": [{ "name": "Toei Animation" }],
                                "genres": [{ "name": "Action" }, { "name": "Adventure" }]
                            },
                            {
                                "mal_id": 51535,
                                "rank": 2,
                                "title": "Shingeki no Kyojin: The Final Season - Kanketsu-hen",
                                "title_english": "Attack on Titan: The Final Chapters",
                                "type": "Special",
                                "episodes": 2,
                                "score": 8.87,
                                "year": 2023,
                                "synopsis": "Final special episodes.",
                                "images": {
                                    "jpg": {
                                        "large_image_url": "https://cdn.example/aot_special.jpg"
                                    }
                                },
                                "studios": [{ "name": "MAPPA" }],
                                "genres": [{ "name": "Action" }, { "name": "Drama" }]
                            }
                        ]
                    }))
                }),
            )
            .route(
                "/v4/anime/60022",
                web::get().to(|| async {
                    HttpResponse::Ok().json(serde_json::json!({
                        "data": {
                            "mal_id": 60022,
                            "rank": 1,
                            "title": "ONE PIECE FAN LETTER",
                            "title_english": "One Piece Fan Letter",
                            "title_synonyms": ["OP Special 25th"],
                            "type": "Special",
                            "episodes": 1,
                            "score": 8.90,
                            "year": 2024,
                            "synopsis": "Special 25th anniversary episode.",
                            "images": {
                                "jpg": {
                                    "large_image_url": "https://cdn.example/op_fan_letter.jpg"
                                }
                            },
                            "studios": [{ "name": "Toei Animation" }],
                            "genres": [{ "name": "Action" }, { "name": "Adventure" }]
                        }
                    }))
                }),
            )
    })
    .listen(listener)
    .unwrap()
    .run();
    let server_handle = mock_server.handle();
    tokio::spawn(mock_server);

    let mut config = Config::load();
    config.api.jikan_base_url = Some(format!("http://{mock_addr}/v4"));

    let arc_pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = crate::common::create_test_app_with_config(arc_pool, config).await;
    let user = login_as(&service, TestUser::Standard).await;

    // 1. Built-in external source `/api/external-sources/myanimelist`
    let ext_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/myanimelist?url=https://myanimelist.net/anime/60022")
        .to_request();
    let ext_body: serde_json::Value = call_and_read_body_json(&service, ext_req).await;
    assert_eq!(
        ext_body["title_group"]["name"].as_str(),
        Some("ONE PIECE FAN LETTER")
    );

    // 2. Top Specials ranking before importing/uploading
    let top_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/mal/top?kind=special&limit=10")
        .to_request();
    let top_before: MalTopResponse = call_and_read_body_json(&service, top_req).await;
    assert_eq!(top_before.kind, "special");
    assert_eq!(top_before.provider, "jikan_v4");
    assert_eq!(top_before.total_items, 2);
    assert_eq!(top_before.covered_items, 0);

    // 3. 1-click import of MAL #60022 into Arcadia TitleGroups (and idempotent re-import)
    let imp_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/mal/import")
        .set_json(serde_json::json!({ "mal_id": "https://myanimelist.net/anime/60022/One_Piece_Fan_Letter" }))
        .to_request();
    let imported: ImportMalAnimeResponse = call_and_read_body_json(&service, imp_req).await;
    assert!(imported.created);
    assert_eq!(imported.mal_id, 60022);

    let imp_again_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/mal/import")
        .set_json(serde_json::json!({ "mal_id": "60022" }))
        .to_request();
    let imported_again: ImportMalAnimeResponse =
        call_and_read_body_json(&service, imp_again_req).await;
    assert!(!imported_again.created);
    assert_eq!(imported_again.title_group_id, imported.title_group_id);

    // 4. Upload an NZB linked to `mal_id=60022` and verify live coverage reflects `available_nzbs == 1`
    let nzb_bytes = SAMPLE_NZB
        .replace("sulmar-001", "mal60022-001")
        .replace("sulmar-002", "mal60022-002")
        .into_bytes();
    let mut form = multipart::Form::default();
    form.add_reader_file(
        "nzb_file",
        Cursor::new(nzb_bytes),
        "One.Piece.Fan.Letter.SPECIAL.1080p.BluRay.HEVC.Dual-Audio.nzb",
    );
    form.add_text("category_id", "5070");
    form.add_text("title_group_id", imported.title_group_id.to_string());
    form.add_text("mal_id", "60022");
    let up_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .insert_header((header::CONTENT_TYPE, form.content_type()))
        .uri("/api/nzb")
        .set_payload(to_bytes(multipart::Body::from(form)).await.unwrap())
        .to_request();
    let _: NzbReleaseSummary =
        call_and_read_body_json_with_status(&service, up_req, StatusCode::CREATED).await;

    let top_after_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/mal/top?kind=special&limit=10")
        .to_request();
    let top_after: MalTopResponse = call_and_read_body_json(&service, top_after_req).await;
    assert_eq!(top_after.covered_items, 1);
    let first_item = top_after.items.first().unwrap();
    assert_eq!(first_item.available_nzbs, 1);
    assert_eq!(first_item.title_group_id, Some(imported.title_group_id));

    // 5. Auto-sync official collage "Top Especiais — MyAnimeList"
    let sync_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/mal/sync-collage")
        .set_json(serde_json::json!({ "kind": "special", "limit": 10 }))
        .to_request();
    let synced: SyncMalCollageResponse = call_and_read_body_json(&service, sync_req).await;
    assert!(synced.collage_id > 0);
    assert_eq!(synced.collage_name, "Top Especiais — MyAnimeList");
    assert_eq!(synced.total_entries, 2);
    assert_eq!(synced.covered_entries, 1);
    assert_eq!(synced.imported_titles, 1);

    server_handle.stop(true).await;
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_unified_anidb_anilist_mal_and_broken_name_reconcile(pool: PgPool) {
    use actix_web::{App, HttpResponse, HttpServer, web};
    use arcadia_api::{
        config::Config, handlers::nzb::mal::ReconcileAnimeResponse,
        services::anime_hub_service::ResolvedAnimeMetadata,
    };
    use arcadia_storage::models::nzb::NzbTitleAnimeMetadataRow;

    let raw_pool = pool.clone();
    sqlx::query(
        "UPDATE users SET permissions = permissions || ARRAY['upload_nzb'::user_permissions_enum, 'download_nzb'::user_permissions_enum, 'moderate_nzb'::user_permissions_enum, 'edit_title_group'::user_permissions_enum] WHERE id = 100",
    )
    .execute(&raw_pool)
    .await
    .unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let mock_server = HttpServer::new(|| {
        App::new()
            .route(
                "/animetitles.xml",
                web::get().to(|| async {
                    HttpResponse::Ok().content_type("application/xml").body(
                        r#"<?xml version="1.0" encoding="UTF-8"?>
<animetitles>
  <anime aid="17861">
    <title type="main" xml:lang="x-jat">Sousou no Frieren</title>
    <title type="official" xml:lang="en">Frieren: Beyond Journey's End</title>
    <title type="official" xml:lang="pt-BR">Frieren e a Jornada para o Além</title>
    <title type="syn" xml:lang="en">Frieren</title>
  </anime>
</animetitles>"#,
                    )
                }),
            )
            .route(
                "/anime-list-mini.json",
                web::get().to(|| async {
                    HttpResponse::Ok().json(serde_json::json!([
                        {
                            "type": "TV",
                            "anidb_id": 17861,
                            "anilist_id": 154587,
                            "mal_id": 52991,
                            "tvdb_id": 424536,
                            "themoviedb_id": { "tv": 209867 },
                            "imdb_id": ["tt22248376"],
                            "season": { "tvdb": 1 }
                        }
                    ]))
                }),
            )
            .route(
                "/anidb/httpapi",
                web::get().to(|| async {
                    HttpResponse::Ok().content_type("application/xml").body(
                        r#"<?xml version="1.0" encoding="UTF-8"?>
<anime id="17861">
  <type>TV Series</type>
  <episodecount>28</episodecount>
  <startdate>2023-09-29</startdate>
  <description>A história da maga elfa Frieren.</description>
  <picture>288010.jpg</picture>
  <ratings><permanent count="950">9.14</permanent></ratings>
  <creators><name id="721" type="Animation Work">Madhouse</name></creators>
  <episodes>
    <episode id="1">
      <epno type="1">1</epno>
      <title xml:lang="pt-BR">O fim da aventura</title>
      <title xml:lang="en">The Journey's End</title>
    </episode>
  </episodes>
</anime>"#,
                    )
                }),
            )
            .route(
                "/anilist/graphql",
                web::post().to(|| async {
                    HttpResponse::Ok().json(serde_json::json!({
                        "data": {
                            "Media": {
                                "id": 154587,
                                "idMal": 52991,
                                "format": "TV",
                                "episodes": 28,
                                "averageScore": 91,
                                "meanScore": 91,
                                "siteUrl": "https://anilist.co/anime/154587",
                                "title": {
                                    "romaji": "Sousou no Frieren",
                                    "english": "Frieren: Beyond Journey's End",
                                    "native": "葬送のフリーレン"
                                },
                                "synonyms": ["Frieren", "At once stylish and surreal, this overly long synopsis paragraph ends with a period and has way more than fourteen words so it must never become an alias."],
                                "description": "Após a jornada com seus companheiros, Frieren parte em busca de novas memórias.",
                                "genres": ["Adventure", "Drama", "Fantasy"],
                                "coverImage": {
                                    "extraLarge": "https://cdn.example/frieren_cover.jpg",
                                    "large": "https://cdn.example/frieren_cover.jpg"
                                },
                                "bannerImage": "https://cdn.example/frieren_banner.jpg",
                                "startDate": { "year": 2023, "month": 9, "day": 29 },
                                "studios": { "nodes": [{ "name": "Madhouse" }] },
                                "streamingEpisodes": [
                                    { "title": "Episode 1 - The Journey's End" },
                                    { "title": "Episode 2 - It Didn't Have to Be Magic..." }
                                ]
                            }
                        }
                    }))
                }),
            )
            .route(
                "/v4/anime/52991",
                web::get().to(|| async {
                    HttpResponse::Ok().json(serde_json::json!({
                        "data": {
                            "mal_id": 52991,
                            "rank": 1,
                            "title": "Sousou no Frieren",
                            "title_english": "Frieren: Beyond Journey's End",
                            "type": "TV",
                            "episodes": 28,
                            "score": 9.31,
                            "year": 2023,
                            "synopsis": "Após a jornada com seus companheiros, Frieren parte em busca de novas memórias.",
                            "images": { "jpg": { "large_image_url": "https://cdn.example/frieren_mal.jpg" } },
                            "studios": [{ "name": "Madhouse" }],
                            "genres": [{ "name": "Adventure" }, { "name": "Fantasy" }]
                        }
                    }))
                }),
            )
    })
    .listen(listener)
    .unwrap()
    .run();
    let server_handle = mock_server.handle();
    tokio::spawn(mock_server);

    let mut config = Config::load();
    config.api.anidb_titles_url = Some(format!("http://{mock_addr}/animetitles.xml"));
    config.api.anime_lists_url = Some(format!("http://{mock_addr}/anime-list-mini.json"));
    config.api.anidb_http_base_url = Some(format!("http://{mock_addr}/anidb/httpapi"));
    config.api.anidb_client = Some("arcadiatest".into());
    config.api.anidb_client_version = Some(1);
    config.api.anilist_graphql_url = Some(format!("http://{mock_addr}/anilist/graphql"));
    config.api.jikan_base_url = Some(format!("http://{mock_addr}/v4"));

    let arc_pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = crate::common::create_test_app_with_config(arc_pool, config).await;
    let user = login_as(&service, TestUser::Standard).await;

    // Seed a lower-ID sibling TitleGroup sharing TMDB/IMDb links (like Attack on Titan vs Kanketsu-hen)
    let sibling_tg_id: i32 = sqlx::query_scalar(
        "INSERT INTO title_groups (name, name_aliases, description, covers, external_links, trailers, content_type, screenshots, created_by_id) VALUES ('Sibling Special', ARRAY[]::text[], 'desc', ARRAY[]::text[], ARRAY['https://www.themoviedb.org/tv/209867','https://www.imdb.com/title/tt22248376'], ARRAY[]::text[], 'tv_show', ARRAY[]::text[], 100) RETURNING id",
    )
    .fetch_one(&raw_pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO nzb_title_anime_metadata (title_group_id, anidb_id, anilist_id, mal_id, format_kind) VALUES ($1, '99999', '999999', '999999', 'Especial')",
    )
    .bind(sibling_tg_id)
    .execute(&raw_pool)
    .await
    .unwrap();

    // 1. Built-in external source `/api/external-sources/anidb`
    let ext_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/anidb?url=https://anidb.net/anime/17861")
        .to_request();
    let ext_body: serde_json::Value = call_and_read_body_json(&service, ext_req).await;
    assert_eq!(
        ext_body["title_group"]["name"].as_str(),
        Some("Sousou no Frieren")
    );

    let special = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/resolve")
        .set_json(serde_json::json!({"query":"[SubsPlease] Sousou no Frieren SPECIAL - 01v2 (1080p Blu-ray HEVC Dual-Audio PT-BR) [DEADBEEF].nzb","import_to_catalog":true}))
        .to_request();
    let blocked: ResolvedAnimeMetadata = call_and_read_body_json(&service, special).await;
    assert_eq!(blocked.confidence, "conflict");
    assert!(!blocked.created_title_group);

    // 2. Unified resolve from broken `.nzb` release filename + auto-import into TitleGroup
    let resolve_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/resolve")
        .set_json(serde_json::json!({
            "query": "[SubsPlease] Sousou no Frieren - 01v2 (1080p Blu-ray HEVC Dual-Audio PT-BR) [DEADBEEF].nzb",
            "import_to_catalog": true
        }))
        .to_request();
    let resolved: ResolvedAnimeMetadata = call_and_read_body_json(&service, resolve_req).await;
    assert_eq!(resolved.canonical_title, "Sousou no Frieren");
    assert_eq!(
        resolved.display_title_pt.as_deref(),
        Some("Frieren e a Jornada para o Além")
    );
    assert_eq!(resolved.ids.anidb_id.as_deref(), Some("17861"));
    assert_eq!(resolved.ids.anilist_id.as_deref(), Some("154587"));
    assert_eq!(resolved.ids.mal_id.as_deref(), Some("52991"));
    assert_eq!(resolved.ids.tvdb_id.as_deref(), Some("424536"));
    assert_eq!(resolved.ids.tmdb_id.as_deref(), Some("209867"));
    assert_eq!(resolved.ids.imdb_id.as_deref(), Some("tt22248376"));
    assert_eq!(resolved.studios, vec!["Madhouse".to_owned()]);
    assert_eq!(
        resolved.episode_titles.get("1").map(String::as_str),
        Some("O fim da aventura")
    );
    assert!(resolved.aliases.iter().all(|a| a.len() <= 95));
    let tg_id = resolved.title_group_id.expect("title_group_id created");

    // 3. Stored anime metadata endpoint returns studio, scores, IDs, and episode titles
    let meta_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/anime/metadata/{tg_id}"))
        .to_request();
    let meta_row: NzbTitleAnimeMetadataRow = call_and_read_body_json(&service, meta_req).await;
    assert_eq!(meta_row.anidb_id.as_deref(), Some("17861"));
    assert_eq!(meta_row.studio_name.as_deref(), Some("Madhouse"));
    assert_eq!(
        meta_row.episode_titles.0["1"].as_str(),
        Some("O fim da aventura")
    );

    // 4. Upload NZB with no manual IDs -> auto-enriched with anidb_id/anilist_id/mal_id & queryable via Newznab `anidbid`
    let mut form = multipart::Form::default();
    form.add_reader_file(
        "nzb_file",
        Cursor::new(SAMPLE_NZB.as_bytes().to_vec()),
        "[SubsPlease] Sousou no Frieren - 12 (1080p).nzb",
    );
    form.add_text("category_id", "5070");
    let up_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .insert_header((header::CONTENT_TYPE, form.content_type()))
        .uri("/api/nzb")
        .set_payload(to_bytes(multipart::Body::from(form)).await.unwrap())
        .to_request();
    let uploaded: NzbReleaseSummary =
        call_and_read_body_json_with_status(&service, up_req, StatusCode::CREATED).await;
    assert_eq!(uploaded.anidb_id.as_deref(), Some("17861"));
    assert_eq!(uploaded.anilist_id.as_deref(), Some("154587"));
    assert_eq!(uploaded.mal_id.as_deref(), Some("52991"));
    assert_eq!(uploaded.title_group_id, Some(tg_id));

    let caps_req = test::TestRequest::get()
        .uri("/api/newznab?t=caps")
        .to_request();
    let caps_xml = String::from_utf8(
        to_bytes(test::call_service(&service, caps_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(caps_xml.contains("anidbid"));

    let key_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/api-keys")
        .set_json(UserCreatedAPIKey {
            name: "anidb_newznab".into(),
            scopes: vec![APIKeyScope::Nzb],
            daily_download_limit: None,
            daily_search_limit: None,
        })
        .to_request();
    let api_key: CreatedAPIKey =
        call_and_read_body_json_with_status(&service, key_req, StatusCode::CREATED).await;
    let tv_anidb_req = test::TestRequest::get()
        .uri(&format!(
            "/api/newznab?t=tvsearch&apikey={}&anidbid=17861",
            api_key.value
        ))
        .to_request();
    let tv_anidb_xml = String::from_utf8(
        to_bytes(test::call_service(&service, tv_anidb_req).await.into_body())
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(tv_anidb_xml.contains(r#"name="anidb" value="17861""#));

    // 5. Simulate legacy broken clean_title + unlinked release + polluted synopsis alias, then run `/api/nzb/anime/reconcile`
    sqlx::query(
        "UPDATE nzb_releases SET clean_title = 'Sousou no Frieren SPECIAL', title_group_id = NULL, anidb_id = NULL WHERE id = $1",
    )
    .bind(uploaded.id)
    .execute(&raw_pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE title_groups SET name_aliases = array_append(name_aliases, 'At once stylish and surreal, this overly long synopsis paragraph ends with a period and has way more than fourteen words.') WHERE id = $1",
    )
    .bind(tg_id)
    .execute(&raw_pool)
    .await
    .unwrap();

    let rec_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/reconcile")
        .to_request();
    let rec_res: ReconcileAnimeResponse = call_and_read_body_json(&service, rec_req).await;
    assert!(rec_res.updated_releases >= 1);
    assert!(rec_res.linked_releases >= 1);

    let after_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/{}", uploaded.id))
        .to_request();
    let after_detail: NzbReleaseDetail = call_and_read_body_json(&service, after_req).await;
    assert_eq!(
        after_detail.release.clean_title.as_deref(),
        Some("Sousou no Frieren")
    );
    assert_eq!(after_detail.release.anidb_id.as_deref(), Some("17861"));
    assert_eq!(after_detail.release.title_group_id, Some(tg_id));

    let cleaned_aliases: Vec<String> =
        sqlx::query_scalar("SELECT name_aliases FROM title_groups WHERE id = $1")
            .bind(tg_id)
            .fetch_one(&raw_pool)
            .await
            .unwrap();
    assert!(cleaned_aliases.iter().all(|a| a.len() <= 95));

    // 6. Sibling entry sharing TMDB/IMDb links must NOT have been matched or overwritten
    assert_ne!(tg_id, sibling_tg_id);
    let ro_req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/resolve")
        .set_json(serde_json::json!({
            "query": "https://anidb.net/anime/17861",
            "import_to_catalog": false
        }))
        .to_request();
    let ro_res: ResolvedAnimeMetadata = call_and_read_body_json(&service, ro_req).await;
    assert_eq!(ro_res.title_group_id, Some(tg_id));
    let untouched_mal: String =
        sqlx::query_scalar("SELECT mal_id FROM nzb_title_anime_metadata WHERE title_group_id = $1")
            .bind(sibling_tg_id)
            .fetch_one(&raw_pool)
            .await
            .unwrap();
    assert_eq!(untouched_mal, "999999");

    server_handle.stop(true).await;
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_title_group_catalog_completeness_and_gaps(pool: PgPool) {
    use arcadia_storage::models::nzb::{NzbCatalogGapsResponse, TitleCompletenessResponse};

    let raw_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;
    grant_nzb_permissions_to_user(&raw_pool, "user_basic").await;

    let user_id: i32 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'user_basic'")
        .fetch_one(&raw_pool)
        .await
        .unwrap();

    // 1. Create an episodic TV TitleGroup and a Movie TitleGroup
    let tv_tg_id: i32 = sqlx::query_scalar(
        r#"
        INSERT INTO title_groups (name, name_aliases, created_by_id, description, covers, external_links, trailers, content_type, screenshots)
        VALUES ('Crônicas de Sulmar', ARRAY[]::text[], $1, 'Série episódica de teste.', ARRAY['https://example.invalid/cover.jpg'], ARRAY[]::text[], ARRAY[]::text[], 'tv_show', ARRAY[]::text[])
        RETURNING id
        "#,
    )
    .bind(user_id)
    .fetch_one(&raw_pool)
    .await
    .unwrap();

    let movie_tg_id: i32 = sqlx::query_scalar(
        r#"
        INSERT INTO title_groups (name, name_aliases, created_by_id, description, covers, external_links, trailers, content_type, screenshots)
        VALUES ('Filme de Sulmar', ARRAY[]::text[], $1, 'Filme de teste.', ARRAY[]::text[], ARRAY[]::text[], ARRAY[]::text[], 'movie', ARRAY[]::text[])
        RETURNING id
        "#,
    )
    .bind(user_id)
    .fetch_one(&raw_pool)
    .await
    .unwrap();

    sqlx::query(
        r#"
        INSERT INTO nzb_title_anime_metadata (
            title_group_id, format_kind, total_episodes, primary_season, episode_titles
        )
        VALUES ($1, 'TV', 5, 1, '{"1": "O Início", "2": "A Jornada"}'::jsonb)
        "#,
    )
    .bind(tv_tg_id)
    .execute(&raw_pool)
    .await
    .unwrap();

    let insert_rel = |tg_id: i32,
                      name: &'static str,
                      status: &'static str,
                      season: i16,
                      ep: Option<i16>,
                      ep_end: Option<i16>,
                      is_batch: bool,
                      seed: u8| {
        let raw_pool = raw_pool.clone();
        async move {
            let hash = vec![seed; 32];
            let sem_hash = vec![seed.wrapping_add(100); 32];
            sqlx::query(
                r#"
                INSERT INTO nzb_releases (
                    title_group_id, uploaded_by_id, status, newznab_category_id, release_name,
                    binary_sha256, semantic_sha256, nzb_payload_gz, total_size_bytes, file_count, segment_count,
                    season, episode, episode_end, is_batch
                )
                VALUES ($1, $2, $3::nzb_release_status_enum, 5070, $4, $5, $6, $7, 1024, 1, 1, $8, $9, $10, $11)
                "#,
            )
            .bind(tg_id)
            .bind(user_id)
            .bind(status)
            .bind(name)
            .bind(hash)
            .bind(sem_hash)
            .bind(vec![1u8, 2u8])
            .bind(season)
            .bind(ep)
            .bind(ep_end)
            .bind(is_batch)
            .execute(&raw_pool)
            .await
            .unwrap();
        }
    };

    // Approved individual S01E01, S01E02
    insert_rel(
        tv_tg_id,
        "Cronicas.de.Sulmar.S01E01.1080p",
        "approved",
        1,
        Some(1),
        None,
        false,
        1,
    )
    .await;
    insert_rel(
        tv_tg_id,
        "Cronicas.de.Sulmar.S01E02.1080p",
        "approved",
        1,
        Some(2),
        None,
        false,
        2,
    )
    .await;
    // Approved partial batch S01E03-E04
    insert_rel(
        tv_tg_id,
        "Cronicas.de.Sulmar.S01E03-E04.Batch.1080p",
        "approved",
        1,
        Some(3),
        Some(4),
        true,
        3,
    )
    .await;
    // Pending S01E05 -> MUST count as missing!
    insert_rel(
        tv_tg_id,
        "Cronicas.de.Sulmar.S01E05.1080p",
        "pending",
        1,
        Some(5),
        None,
        false,
        4,
    )
    .await;
    // Movie release
    insert_rel(
        movie_tg_id,
        "Filme.de.Sulmar.2026.1080p",
        "approved",
        0,
        None,
        None,
        false,
        5,
    )
    .await;

    // 2. Completeness endpoint for episodic title
    let tv_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/title-groups/{tv_tg_id}/completeness"))
        .to_request();
    let tv_res: TitleCompletenessResponse = call_and_read_body_json(&service, tv_req).await;
    assert!(tv_res.is_episodic);
    assert_eq!(tv_res.title_group_id, tv_tg_id);
    assert_eq!(tv_res.total_loaded_releases, 3);
    assert_eq!(tv_res.covered_episodes, 4);
    assert_eq!(tv_res.expected_episodes, 5);
    assert_eq!(tv_res.completion_percent, 80);
    assert_eq!(tv_res.count_source, "official");
    assert_eq!(tv_res.seasons.len(), 1);
    let s1 = &tv_res.seasons[0];
    assert_eq!(s1.season_number, 1);
    assert_eq!(s1.status, "missing");
    assert!(s1.has_season_pack);
    assert_eq!(s1.individual_count, 2);
    assert_eq!(s1.pack_only_count, 2);
    assert_eq!(s1.covered_count, 4);
    assert_eq!(s1.episodes[0].title.as_deref(), Some("O Início"));
    let states: Vec<&str> = s1.episodes.iter().map(|e| e.state.as_str()).collect();
    assert_eq!(
        states,
        vec![
            "covered",
            "covered",
            "season_pack",
            "season_pack",
            "missing"
        ]
    );

    // 3. Completeness endpoint for movie title
    let movie_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/nzb/title-groups/{movie_tg_id}/completeness"))
        .to_request();
    let movie_res: TitleCompletenessResponse = call_and_read_body_json(&service, movie_req).await;
    assert!(!movie_res.is_episodic);
    assert!(movie_res.seasons.is_empty());

    let home: Vec<serde_json::Value> = call_and_read_body_json(
        &service,
        test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri("/api/nzb/anime/cards?home=true")
            .to_request(),
    )
    .await;
    assert!(home.iter().any(|item| item["id"] == tv_tg_id));
    let cards: Vec<serde_json::Value> = call_and_read_body_json(
        &service,
        test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri("/api/nzb/anime/cards")
            .to_request(),
    )
    .await;
    let card = cards.iter().find(|c| c["id"] == tv_tg_id).unwrap();
    assert_eq!(card["nzbCount"], 3);
    assert_eq!(card["hasPack"], true);
    assert_eq!(home.iter().find(|item| item["id"] == tv_tg_id), Some(card));
    let page: Vec<serde_json::Value> = call_and_read_body_json(
        &service,
        test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri("/api/nzb/anime/cards?offset=500")
            .to_request(),
    )
    .await;
    assert!(page.is_empty());
    let denied = test::call_service(
        &service,
        test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri("/api/nzb/staff-page?kind=badges")
            .to_request(),
    )
    .await;
    assert_eq!(denied.status().as_u16(), 403);

    let today = (chrono::Utc::now() - chrono::Duration::hours(3)).date_naive();
    let daily: Vec<serde_json::Value> = call_and_read_body_json(
        &service,
        test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri(&format!("/api/nzb/anime/cards?day={today}"))
            .to_request(),
    )
    .await;
    assert!(daily.len() >= 3);
    assert!(daily.iter().all(|row| row["created"].is_string()));

    let save = test::TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/preference")
        .set_json(serde_json::json!({"preference":"1080p"}))
        .to_request();
    let saved: String = call_and_read_body_json(&service, save).await;
    assert_eq!(saved, "1080p");
    let read = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/anime/preference")
        .to_request();
    let loaded: String = call_and_read_body_json(&service, read).await;
    assert_eq!(loaded, saved);
    // 4. Catalog gaps filtered by kind=missing_episode
    let gaps_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/catalog-gaps?kind=missing_episode")
        .to_request();
    let gaps: NzbCatalogGapsResponse = call_and_read_body_json(&service, gaps_req).await;
    assert_eq!(gaps.total_incomplete, 1);
    assert_eq!(gaps.items.len(), 1);
    let item = &gaps.items[0];
    assert_eq!(item.title_group_id, tv_tg_id);
    assert_eq!(item.covered_episodes, 4);
    assert_eq!(item.individual_episodes, 2);
    assert_eq!(item.expected_episodes, 5);
    assert_eq!(item.missing_episodes, 1);
    assert_eq!(item.completion_percent, 80);
    assert!(item.has_season_pack);
    assert_eq!(item.status, "missing");
    assert_eq!(item.sample_missing_codes, vec!["S01E05".to_owned()]);

    let beyond = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/catalog-gaps?kind=missing_episode&limit=1&offset=1")
        .to_request();
    let page: NzbCatalogGapsResponse = call_and_read_body_json(&service, beyond).await;
    assert_eq!(page.total_incomplete, 1);
    assert!(page.items.is_empty());

    // 5. Catalog gaps filtered by kind=pack_only excludes titles with missing episodes
    let pack_req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/nzb/catalog-gaps?kind=pack_only")
        .to_request();
    let pack_gaps: NzbCatalogGapsResponse = call_and_read_body_json(&service, pack_req).await;
    assert_eq!(pack_gaps.total_incomplete, 0);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_nzb_staff_pages_filter_before_pagination(pool: PgPool) {
    let (service, user) = create_test_app_and_login(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        TestUser::Standard,
    )
    .await;
    let uid:i32=sqlx::query_scalar("UPDATE users SET permissions=array_append(permissions,'create_user_badge') WHERE username='user_basic' RETURNING id").fetch_one(&pool).await.unwrap();
    let category:i32=sqlx::query_scalar("INSERT INTO user_badge_categories (name,created_by_id) VALUES ('Estúdio', $1) RETURNING id").bind(uid).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO user_badges (name,description,image_url,category_id,badge_type,created_by_id,is_secret,sort_order) SELECT 'Edição '||n,'QA','/test.svg',$1,'manual',$2,n=22,n FROM generate_series(1,22)n").bind(category).bind(uid).execute(&pool).await.unwrap();
    for (params, total, count) in [
        ("offset=0", 21, 20),
        ("offset=20", 21, 1),
        ("q=edicao%2021", 1, 1),
        ("q=edicao%2022", 0, 0),
        ("q=estudio&offset=40", 21, 0),
    ] {
        let data: serde_json::Value = call_and_read_body_json(
            &service,
            test::TestRequest::get()
                .insert_header(auth_header(&user.token))
                .uri(&format!("/api/nzb/staff-page?kind=badges&{params}"))
                .to_request(),
        )
        .await;
        assert_eq!(data["total"], total);
        let page = data["items"].as_array().unwrap();
        assert_eq!(page.len(), count);
        assert!(page.iter().all(|badge| badge["is_secret"] == false));
    }
}
