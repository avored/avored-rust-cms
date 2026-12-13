#![allow(clippy::unwrap_used, clippy::expect_used)]

use avored_api::{
    avored_state::{test_avored_state, AppState},
    core::domain::entities::user::TokenClaims,
    infrastructure::middleware::auth_middleware,
    interfaces::api::{
        asset::{
            asset_upload_body_limit, create_asset_folder_handler, create_asset_handler,
            delete_asset_folder_handler, delete_asset_handler, download_asset_handler,
            fetch_asset_folder_handler, fetch_asset_handler, list_asset_folders_handler,
            list_assets_handler,
        },
        setting::{fetch_settings_handler, update_settings_handler},
    },
};
use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    middleware,
    routing::get,
    Router,
};
use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde_json::Value;
use std::path::Path;
use tower::ServiceExt;

fn token(state: &AppState) -> String {
    let now = Utc::now().timestamp() as usize;
    encode(
        &Header::default(),
        &TokenClaims {
            sub: "users:test-user".to_string(),
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
            iat: now,
            exp: now + 3600,
        },
        &EncodingKey::from_secret(state.config.jwt_secret_key.as_bytes()),
    )
    .expect("test token should encode")
}

fn app(state: AppState) -> Router {
    let admin = Router::new()
        .route(
            "/assets",
            get(list_assets_handler)
                .post(create_asset_handler)
                .layer(asset_upload_body_limit()),
        )
        .route(
            "/assets/{id}",
            get(fetch_asset_handler).delete(delete_asset_handler),
        )
        .route("/assets/{id}/file", get(download_asset_handler))
        .route(
            "/asset-folders",
            get(list_asset_folders_handler).post(create_asset_folder_handler),
        )
        .route(
            "/asset-folders/{id}",
            get(fetch_asset_folder_handler).delete(delete_asset_folder_handler),
        )
        .route(
            "/settings",
            get(fetch_settings_handler).put(update_settings_handler),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware::check_auth,
        ));
    admin.with_state(state)
}

fn authorized_request(method: &str, uri: &str, token: &str, body: Body) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"))
        .body(body)
        .expect("request should build")
}

fn upload_body(
    boundary: &str,
    filename: &str,
    mime_type: &str,
    bytes: &[u8],
    folder_id: Option<&str>,
) -> Vec<u8> {
    let mut body = Vec::new();
    if let Some(folder_id) = folder_id {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"folder_id\"\r\n\r\n{folder_id}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {mime_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

fn upload_request(token: &str, body: Vec<u8>, boundary: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/assets")
        .header("authorization", format!("Bearer {token}"))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .expect("multipart request should build")
}

async fn json_body(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body should be readable");
    serde_json::from_slice(&body).expect("response should contain JSON")
}

async fn create_folder(app: &Router, token: &str, name: &str, parent_id: Option<&str>) -> Value {
    let body = serde_json::json!({
        "name": name,
        "parent_id": parent_id
    });
    let response = app
        .clone()
        .oneshot(authorized_json_request(
            "POST",
            "/asset-folders",
            token,
            body,
        ))
        .await
        .expect("folder request should complete");
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

fn authorized_json_request(method: &str, uri: &str, token: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("JSON request should build")
}

#[tokio::test]
async fn authenticated_asset_api_supports_nested_folders_and_safe_file_storage() {
    let state = test_avored_state().await;
    let auth_token = token(&state);
    let app = app(state.clone());

    let root_folder = create_folder(&app, &auth_token, "campaigns", None).await;
    let root_id = root_folder["id"].as_str().unwrap();
    let child_folder = create_folder(&app, &auth_token, "summer", Some(root_id)).await;
    let child_id = child_folder["id"].as_str().unwrap();
    assert_eq!(child_folder["path"], "campaigns/summer");

    let root_list = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            "/asset-folders",
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(json_body(root_list).await.as_array().unwrap().len(), 1);
    let child_list = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            &format!("/asset-folders?parent_id={root_id}"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(json_body(child_list).await.as_array().unwrap().len(), 1);

    let boundary = "asset-upload-boundary";
    let file_bytes = b"%PDF-1.7\nasset fixture";
    let response = app
        .clone()
        .oneshot(upload_request(
            &auth_token,
            upload_body(
                boundary,
                "../../escape.pdf",
                "application/pdf",
                file_bytes,
                Some(child_id),
            ),
            boundary,
        ))
        .await
        .expect("upload request should complete");
    assert_eq!(response.status(), StatusCode::CREATED);
    let uploaded = json_body(response).await;
    let asset = &uploaded["asset"];
    let asset_id = asset["id"].as_str().unwrap();
    assert_eq!(asset["original_filename"], "escape.pdf");
    assert_eq!(asset["folder_id"], child_id);
    assert_eq!(asset["mime_type"], "application/pdf");
    assert_eq!(asset["size_bytes"], file_bytes.len() as u64);

    let fetch_response = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            &format!("/assets/{asset_id}"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(fetch_response.status(), StatusCode::OK);
    assert_eq!(json_body(fetch_response).await["id"], asset_id);

    let storage_root = Path::new(&state.config.asset_storage_dir)
        .canonicalize()
        .expect("test storage root should exist");
    let stored_file = storage_root.join(asset["storage_key"].as_str().unwrap());
    assert_eq!(
        stored_file
            .canonicalize()
            .expect("uploaded file should exist")
            .parent(),
        Some(storage_root.as_path())
    );

    let list_response = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            &format!("/assets?folder_id={child_id}"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .expect("asset list request should complete");
    assert_eq!(list_response.status(), StatusCode::OK);
    let list = json_body(list_response).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], asset_id);

    let download_response = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            &format!("/assets/{asset_id}/file"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .expect("asset download request should complete");
    assert_eq!(download_response.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(download_response.into_body(), usize::MAX)
            .await
            .unwrap()
            .as_ref(),
        file_bytes
    );

    let nonempty_root_delete = app
        .clone()
        .oneshot(authorized_request(
            "DELETE",
            &format!("/asset-folders/{root_id}"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(nonempty_root_delete.status(), StatusCode::BAD_REQUEST);

    let nonempty_child_delete = app
        .clone()
        .oneshot(authorized_request(
            "DELETE",
            &format!("/asset-folders/{child_id}"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(nonempty_child_delete.status(), StatusCode::BAD_REQUEST);

    let delete_response = app
        .clone()
        .oneshot(authorized_request(
            "DELETE",
            &format!("/assets/{asset_id}"),
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(delete_response.status(), StatusCode::OK);
    assert!(!stored_file.exists());

    for folder_id in [child_id, root_id] {
        let response = app
            .clone()
            .oneshot(authorized_request(
                "DELETE",
                &format!("/asset-folders/{folder_id}"),
                &auth_token,
                Body::empty(),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    tokio::fs::remove_dir_all(&state.config.asset_storage_dir)
        .await
        .expect("test storage should be cleaned up");
}

#[tokio::test]
async fn asset_upload_enforces_mime_and_configured_size_settings() {
    let state = test_avored_state().await;
    let auth_token = token(&state);
    let app = app(state.clone());

    let defaults = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            "/settings",
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    let defaults = json_body(defaults).await;
    assert_eq!(
        defaults["assets"]["allowed_mime_types"],
        "image/*,application/pdf,audio/*,video/*,text/plain"
    );
    assert_eq!(defaults["assets"]["max_upload_size_mib"], "50");

    let settings = serde_json::json!({
        "general": {
            "site_name": "AvoRed CMS",
            "logo_url": "",
            "support_email": "admin@avored.local",
            "timezone": "UTC",
            "default_language": "en"
        },
        "seo": {
            "meta_title": "",
            "meta_description": "",
            "og_image_url": ""
        },
        "email": {
            "smtp_host": "",
            "smtp_port": "587",
            "sender_name": "",
            "default_reply_to": ""
        },
        "assets": {
            "allowed_mime_types": "text/plain",
            "max_upload_size_mib": "1"
        }
    });
    let settings_response = app
        .clone()
        .oneshot(authorized_json_request(
            "PUT",
            "/settings",
            &auth_token,
            settings.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(settings_response.status(), StatusCode::OK);

    let mut invalid_settings = settings.clone();
    invalid_settings["assets"]["allowed_mime_types"] = Value::String("not-a-mime-type".to_string());
    let invalid_settings_response = app
        .clone()
        .oneshot(authorized_json_request(
            "PUT",
            "/settings",
            &auth_token,
            invalid_settings,
        ))
        .await
        .unwrap();
    assert_eq!(invalid_settings_response.status(), StatusCode::BAD_REQUEST);

    let boundary = "asset-validation-boundary";
    let unsupported_response = app
        .clone()
        .oneshot(upload_request(
            &auth_token,
            upload_body(
                boundary,
                "program.bin",
                "application/octet-stream",
                b"x",
                None,
            ),
            boundary,
        ))
        .await
        .unwrap();
    assert_eq!(unsupported_response.status(), StatusCode::BAD_REQUEST);

    let too_large = vec![b'x'; 1024 * 1024 + 1];
    let oversized_response = app
        .clone()
        .oneshot(upload_request(
            &auth_token,
            upload_body(boundary, "large.txt", "text/plain", &too_large, None),
            boundary,
        ))
        .await
        .unwrap();
    assert_eq!(oversized_response.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let list = app
        .clone()
        .oneshot(authorized_request(
            "GET",
            "/assets",
            &auth_token,
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(json_body(list).await.as_array().unwrap().len(), 0);

    tokio::fs::remove_dir_all(&state.config.asset_storage_dir)
        .await
        .expect("test storage should be cleaned up");
}

#[tokio::test]
async fn asset_routes_require_admin_authentication() {
    let state = test_avored_state().await;
    let root = state.config.asset_storage_dir.clone();
    let response = app(state)
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/assets")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    tokio::fs::remove_dir_all(root)
        .await
        .expect("test storage should be cleaned up");
}
