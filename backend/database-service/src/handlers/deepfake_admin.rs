use axum::{
    extract::{Path, State},
    response::Redirect,
    Json,
};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    db::Db, media_storage::MediaStorage, middleware::Auth, models::deepfake_admin::*, ServerError,
};

async fn require_admin(auth: &Auth, db: &Db) -> Result<(), ServerError> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM admin_users WHERE user_id = $1)",
    )
    .bind(&auth.0.user_id)
    .fetch_one(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    if !exists {
        return Err(ServerError::Forbidden(
            "Administrator access required".into(),
        ));
    }
    Ok(())
}

#[utoipa::path(get, path = "/api/v1/admin/deepfake-packs", tag = "admin", security(("bearer_auth" = [])), responses((status = 200, body = [DeepfakePackSummary])))]
pub async fn list_deepfake_packs(
    auth: Auth,
    State(db): State<Db>,
) -> Result<Json<Vec<DeepfakePackSummary>>, ServerError> {
    require_admin(&auth, &db).await?;
    let rows = sqlx::query(
        r#"SELECT pack.id, pack.name, pack.status,
                  COUNT(DISTINCT challenge.id) AS case_count,
                  COUNT(DISTINCT variant.asset_id) FILTER (WHERE asset.status = 'ready') AS ready_variant_count
           FROM deepfake_content_packs pack
           LEFT JOIN challenges challenge ON challenge.deepfake_pack_id = pack.id
           LEFT JOIN deepfake_media_variants variant ON variant.challenge_id = challenge.id
           LEFT JOIN deepfake_media_assets asset ON asset.id = variant.asset_id
           GROUP BY pack.id ORDER BY pack.created_at DESC"#,
    )
    .fetch_all(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok(Json(
        rows.into_iter()
            .map(|row| DeepfakePackSummary {
                id: row.get("id"),
                name: row.get("name"),
                status: row.get("status"),
                case_count: row.get("case_count"),
                ready_variant_count: row.get("ready_variant_count"),
            })
            .collect(),
    ))
}

#[utoipa::path(post, path = "/api/v1/admin/deepfake-packs", tag = "admin", security(("bearer_auth" = [])), request_body = CreateDeepfakePackRequest, responses((status = 200, body = DeepfakePackSummary)))]
pub async fn create_deepfake_pack(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<CreateDeepfakePackRequest>,
) -> Result<Json<DeepfakePackSummary>, ServerError> {
    require_admin(&auth, &db).await?;
    let name = body.name.trim();
    if name.len() < 3 || name.len() > 120 {
        return Err(ServerError::BadRequest(
            "Pack name must be 3-120 characters".into(),
        ));
    }
    let id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO deepfake_content_packs (name, created_by_user_id) VALUES ($1,$2) RETURNING id",
    )
    .bind(name)
    .bind(&auth.0.user_id)
    .fetch_one(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok(Json(DeepfakePackSummary {
        id,
        name: name.into(),
        status: "draft".into(),
        case_count: 0,
        ready_variant_count: 0,
    }))
}

fn validate_case(body: &CreateDeepfakeCaseRequest) -> Result<(), ServerError> {
    if !(1..=5).contains(&body.difficulty)
        || !matches!(body.media_kind.as_str(), "audio" | "video")
        || !matches!(body.correct_verdict.as_str(), "real" | "deepfake")
        || !matches!(
            body.provenance.source_kind.as_str(),
            "authentic" | "externally_generated"
        )
        || body.indicators.len() < 3
        || !body.provenance.admin_attested
    {
        return Err(ServerError::BadRequest(
            "Incomplete or invalid deepfake case".into(),
        ));
    }
    if body.indicators.iter().any(|indicator| {
        !matches!(indicator.supports_verdict.as_str(), "real" | "deepfake")
            || indicator.en.label.trim().is_empty()
            || indicator.pt.label.trim().is_empty()
    }) {
        return Err(ServerError::BadRequest(
            "Every indicator requires a verdict and bilingual label".into(),
        ));
    }
    for value in [
        &body.en.title,
        &body.pt.title,
        &body.en.transcript,
        &body.pt.transcript,
    ] {
        if value.trim().is_empty() {
            return Err(ServerError::BadRequest(
                "English and Portuguese content is required".into(),
            ));
        }
    }
    if body.provenance.source_kind == "externally_generated"
        && (body
            .provenance
            .generation_tool
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
            || body
                .provenance
                .generation_model
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty())
    {
        return Err(ServerError::BadRequest(
            "Generated content requires tool and model details".into(),
        ));
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/admin/deepfake-packs/cases", tag = "admin", security(("bearer_auth" = [])), request_body = CreateDeepfakeCaseRequest, responses((status = 200, body = CreatedDeepfakeCase)))]
pub async fn create_deepfake_case(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<CreateDeepfakeCaseRequest>,
) -> Result<Json<CreatedDeepfakeCase>, ServerError> {
    require_admin(&auth, &db).await?;
    validate_case(&body)?;
    let mut tx = db
        .begin()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    let pack_status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM deepfake_content_packs WHERE id = $1 FOR UPDATE",
    )
    .bind(body.pack_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .ok_or_else(|| ServerError::NotFound("Pack not found".into()))?;
    if pack_status != "draft" {
        return Err(ServerError::Conflict(
            "Published packs cannot be edited".into(),
        ));
    }
    let category_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM challenge_categories WHERE slug = 'deepfakes'",
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    let challenge_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO challenges
           (id, category_id, title, description, difficulty, order_index, is_published, deepfake_pack_id)
           VALUES ($1,$2,$3,$4,$5,$6,false,$7)"#,
    ).bind(challenge_id).bind(category_id).bind(body.en.title.trim()).bind(body.en.description.trim())
      .bind(body.difficulty).bind(body.order_index).bind(body.pack_id)
      .execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    for (locale, localized) in [("en", &body.en), ("pt", &body.pt)] {
        sqlx::query(
            "INSERT INTO challenges_i18n (challenge_id, locale, title, description) VALUES ($1,$2,$3,$4)",
        ).bind(challenge_id).bind(locale).bind(localized.title.trim()).bind(localized.description.trim())
          .execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    for verdict in ["real", "deepfake"] {
        let label = if verdict == "real" {
            "Real"
        } else {
            "Deepfake"
        };
        let option_id = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO challenge_options (challenge_id, content, is_correct) VALUES ($1,$2,$3) RETURNING id",
        ).bind(challenge_id).bind(label).bind(verdict == body.correct_verdict)
          .fetch_one(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
        sqlx::query(
            "INSERT INTO challenge_options_i18n (option_id, locale, content) VALUES ($1,'en',$2),($1,'pt',$2)",
        ).bind(option_id).bind(label).execute(&mut *tx).await
          .map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    let time_limit = [60, 60, 50, 40, 30][(body.difficulty - 1) as usize];
    sqlx::query(
        r#"INSERT INTO deepfake_media
           (challenge_id, media_kind, asset_path, mime_type, duration_ms, time_limit_seconds, creation_method)
           VALUES ($1,$2,NULL,'pending',1,$3,$4)"#,
    ).bind(challenge_id).bind(&body.media_kind).bind(time_limit).bind(body.creation_method.trim())
      .execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    for (locale, localized) in [("en", &body.en), ("pt", &body.pt)] {
        sqlx::query(
            "INSERT INTO deepfake_media_i18n (challenge_id, locale, transcript) VALUES ($1,$2,$3)",
        )
        .bind(challenge_id)
        .bind(locale)
        .bind(localized.transcript.trim())
        .execute(&mut *tx)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    for (index, indicator) in body.indicators.iter().enumerate() {
        let id = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO deepfake_indicators (challenge_id, supports_verdict, is_present, order_index) VALUES ($1,$2,$3,$4) RETURNING id",
        ).bind(challenge_id).bind(&indicator.supports_verdict).bind(indicator.is_present).bind(index as i32)
          .fetch_one(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
        for (locale, text) in [("en", &indicator.en), ("pt", &indicator.pt)] {
            sqlx::query(
                "INSERT INTO deepfake_indicators_i18n (indicator_id, locale, label, tooltip, explanation) VALUES ($1,$2,$3,$4,$5)",
            ).bind(id).bind(locale).bind(&text.label).bind(&text.tooltip).bind(&text.explanation)
              .execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
        }
    }
    let provenance = &body.provenance;
    sqlx::query(
        r#"INSERT INTO deepfake_content_provenance
           (challenge_id, contributor_alias, consent_date, consent_reference, allowed_uses,
            admin_attested, source_kind, generation_tool, generation_model)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"#,
    )
    .bind(challenge_id)
    .bind(provenance.contributor_alias.trim())
    .bind(provenance.consent_date)
    .bind(provenance.consent_reference.trim())
    .bind(provenance.allowed_uses.trim())
    .bind(provenance.admin_attested)
    .bind(&provenance.source_kind)
    .bind(&provenance.generation_tool)
    .bind(&provenance.generation_model)
    .execute(&mut *tx)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    tx.commit()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok(Json(CreatedDeepfakeCase { challenge_id }))
}

#[utoipa::path(post, path = "/api/v1/admin/deepfake-packs/uploads", tag = "admin", security(("bearer_auth" = [])), request_body = CreateMediaUploadRequest, responses((status = 200, body = CreateMediaUploadResponse)))]
pub async fn create_media_upload(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<CreateMediaUploadRequest>,
) -> Result<Json<CreateMediaUploadResponse>, ServerError> {
    require_admin(&auth, &db).await?;
    if !matches!(body.locale.as_str(), "en" | "pt") {
        return Err(ServerError::BadRequest("Unsupported locale".into()));
    }
    let row = sqlx::query(
        r#"SELECT media.media_kind, challenge.deepfake_pack_id
           FROM deepfake_media media JOIN challenges challenge ON challenge.id = media.challenge_id
           JOIN deepfake_content_packs pack ON pack.id = challenge.deepfake_pack_id
           WHERE challenge.id = $1 AND pack.status = 'draft'"#,
    )
    .bind(body.challenge_id)
    .fetch_optional(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .ok_or_else(|| ServerError::BadRequest("Challenge is not editable".into()))?;
    let media_kind: String = row.get("media_kind");
    let allowed = match media_kind.as_str() {
        "audio" => body.mime_type == "audio/mpeg" && body.size_bytes <= 25 * 1024 * 1024,
        "video" => body.mime_type == "video/mp4" && body.size_bytes <= 100 * 1024 * 1024,
        _ => false,
    };
    if !allowed || body.size_bytes <= 0 {
        return Err(ServerError::BadRequest(
            "Unsupported media type or size".into(),
        ));
    }
    let asset_id = Uuid::new_v4();
    let pack_id: Uuid = row.get("deepfake_pack_id");
    let extension = if media_kind == "audio" { "mp3" } else { "mp4" };
    let object_key = format!(
        "deepfake-packs/{pack_id}/{}/{}/{asset_id}.{extension}",
        body.challenge_id, body.locale
    );
    sqlx::query(
        r#"INSERT INTO deepfake_media_assets
           (id, object_key, original_filename, media_kind, mime_type, size_bytes, created_by_user_id)
           VALUES ($1,$2,$3,$4,$5,$6,$7)"#,
    ).bind(asset_id).bind(&object_key).bind(body.original_filename.trim()).bind(&media_kind)
      .bind(&body.mime_type).bind(body.size_bytes).bind(&auth.0.user_id)
      .execute(&db).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    let upload_url = MediaStorage::from_env()
        .await?
        .presigned_put(&object_key, &body.mime_type)
        .await?;
    Ok(Json(CreateMediaUploadResponse {
        asset_id,
        upload_url,
        content_type: body.mime_type,
    }))
}

#[utoipa::path(post, path = "/api/v1/admin/deepfake-packs/uploads/finalize", tag = "admin", security(("bearer_auth" = [])), request_body = FinalizeMediaUploadRequest, responses((status = 200, description = "Media verified")))]
pub async fn finalize_media_upload(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<FinalizeMediaUploadRequest>,
) -> Result<Json<serde_json::Value>, ServerError> {
    require_admin(&auth, &db).await?;
    if !matches!(body.locale.as_str(), "en" | "pt") {
        return Err(ServerError::BadRequest("Unsupported locale".into()));
    }
    let asset = sqlx::query(
        r#"SELECT asset.object_key, asset.media_kind, asset.mime_type, asset.size_bytes
           FROM deepfake_media_assets asset
           JOIN challenges challenge
             ON asset.object_key LIKE concat('deepfake-packs/', challenge.deepfake_pack_id::text, '/', challenge.id::text, '/', $3, '/%')
           JOIN deepfake_content_packs pack ON pack.id=challenge.deepfake_pack_id
           WHERE asset.id=$1 AND challenge.id=$2 AND asset.status='pending'
             AND asset.created_by_user_id=$4 AND pack.status='draft'"#,
    ).bind(body.asset_id).bind(body.challenge_id).bind(&body.locale).bind(&auth.0.user_id).fetch_optional(&db).await
      .map_err(|error| ServerError::Internal(error.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Pending upload not found".into()))?;
    let object_key: String = asset.get("object_key");
    let media_kind: String = asset.get("media_kind");
    let storage = MediaStorage::from_env().await?;
    let maximum = if media_kind == "audio" {
        25 * 1024 * 1024
    } else {
        100 * 1024 * 1024
    };
    let probed = match storage.probe(&object_key, maximum).await {
        Ok(value) => value,
        Err(error) => {
            storage.delete(&object_key).await;
            sqlx::query("UPDATE deepfake_media_assets SET status='rejected' WHERE id=$1")
                .bind(body.asset_id)
                .execute(&db)
                .await
                .ok();
            return Err(error);
        }
    };
    let duration_valid = if media_kind == "audio" {
        (5_000..=60_000).contains(&probed.duration_ms)
    } else {
        (5_000..=90_000).contains(&probed.duration_ms)
            && probed.width.unwrap_or(0) <= 1920
            && probed.height.unwrap_or(0) <= 1080
    };
    if !duration_valid {
        storage.delete(&object_key).await;
        return Err(ServerError::BadRequest(
            "Media duration or dimensions are outside allowed bounds".into(),
        ));
    }
    let checksum = hex::encode(Sha256::digest(&probed.bytes));
    let transcript = sqlx::query_scalar::<_, Option<String>>(
        "SELECT transcript FROM deepfake_media_i18n WHERE challenge_id=$1 AND locale=$2",
    )
    .bind(body.challenge_id)
    .bind(&body.locale)
    .fetch_one(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .unwrap_or_default();
    let mut tx = db
        .begin()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    sqlx::query(
        "UPDATE deepfake_media_assets SET status='ready',sha256=$1,duration_ms=$2,width=$3,height=$4,codec=$5,finalized_at=NOW() WHERE id=$6",
    ).bind(checksum).bind(probed.duration_ms).bind(probed.width).bind(probed.height).bind(probed.codec)
      .bind(body.asset_id).execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    sqlx::query(
        r#"INSERT INTO deepfake_media_variants (challenge_id, locale, asset_id, transcript)
           VALUES ($1,$2,$3,$4)
           ON CONFLICT (challenge_id, locale) DO UPDATE SET asset_id=EXCLUDED.asset_id, transcript=EXCLUDED.transcript"#,
    ).bind(body.challenge_id).bind(&body.locale).bind(body.asset_id).bind(transcript)
      .execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    tx.commit()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok(Json(serde_json::json!({"ready":true})))
}

#[utoipa::path(post, path = "/api/v1/admin/deepfake-packs/{pack_id}/publish", tag = "admin", security(("bearer_auth" = [])), params(("pack_id" = Uuid, Path)), responses((status = 200, description = "Pack published")))]
pub async fn publish_deepfake_pack(
    auth: Auth,
    State(db): State<Db>,
    Path(pack_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ServerError> {
    require_admin(&auth, &db).await?;
    let rows = sqlx::query(
        r#"SELECT challenge.id, challenge.difficulty, media.media_kind,
                  (SELECT content FROM challenge_options WHERE challenge_id=challenge.id AND is_correct=true LIMIT 1) AS truth,
                  provenance.admin_attested,
                  COUNT(variant.asset_id) FILTER (WHERE asset.status='ready') AS ready_variants
           FROM challenges challenge
           JOIN deepfake_media media ON media.challenge_id=challenge.id
           JOIN deepfake_content_provenance provenance ON provenance.challenge_id=challenge.id
           LEFT JOIN deepfake_media_variants variant ON variant.challenge_id=challenge.id
           LEFT JOIN deepfake_media_assets asset ON asset.id=variant.asset_id
           WHERE challenge.deepfake_pack_id=$1
           GROUP BY challenge.id, media.media_kind, provenance.admin_attested"#,
    ).bind(pack_id).fetch_all(&db).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    if rows.len() != 10 {
        return Err(ServerError::BadRequest(
            "A pack must contain exactly ten cases".into(),
        ));
    }
    let real_count = rows
        .iter()
        .filter(|row| row.get::<String, _>("truth") == "Real")
        .count();
    for difficulty in 1..=5 {
        let level: Vec<_> = rows
            .iter()
            .filter(|row| row.get::<i32, _>("difficulty") == difficulty)
            .collect();
        if level.len() != 2
            || !level
                .iter()
                .any(|row| row.get::<String, _>("media_kind") == "audio")
            || !level
                .iter()
                .any(|row| row.get::<String, _>("media_kind") == "video")
        {
            return Err(ServerError::BadRequest(
                "Each difficulty requires one audio and one video case".into(),
            ));
        }
    }
    if real_count != 5
        || rows.iter().any(|row| {
            !row.get::<bool, _>("admin_attested") || row.get::<i64, _>("ready_variants") != 2
        })
    {
        return Err(ServerError::BadRequest(
            "Pack must be balanced, attested, and have EN/PT media".into(),
        ));
    }
    let mut tx = db
        .begin()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    sqlx::query("UPDATE challenges SET is_published=true,published_at=NOW(),updated_at=NOW() WHERE deepfake_pack_id=$1")
        .bind(pack_id).execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    sqlx::query("UPDATE deepfake_content_packs SET status='published',published_by_user_id=$1,published_at=NOW(),updated_at=NOW() WHERE id=$2 AND status='draft'")
        .bind(&auth.0.user_id).bind(pack_id).execute(&mut *tx).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    tx.commit()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok(Json(serde_json::json!({"published":true})))
}

#[utoipa::path(get, path = "/api/v1/deepfake-media/{asset_id}", tag = "challenges", security(("bearer_auth" = [])), params(("asset_id" = Uuid, Path)), responses((status = 307, description = "Short-lived signed media redirect")))]
pub async fn deepfake_media_playback(
    _auth: Auth,
    State(db): State<Db>,
    Path(asset_id): Path<Uuid>,
) -> Result<Redirect, ServerError> {
    let object_key = sqlx::query_scalar::<_, String>(
        r#"SELECT asset.object_key FROM deepfake_media_assets asset
           JOIN deepfake_media_variants variant ON variant.asset_id=asset.id
           JOIN challenges challenge ON challenge.id=variant.challenge_id
           WHERE asset.id=$1 AND asset.status='ready' AND challenge.is_published=true"#,
    )
    .bind(asset_id)
    .fetch_optional(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .ok_or_else(|| ServerError::NotFound("Media not found".into()))?;
    Ok(Redirect::temporary(
        &MediaStorage::from_env()
            .await?
            .presigned_get(&object_key)
            .await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_case() -> CreateDeepfakeCaseRequest {
        let localized = || DeepfakeCaseLocale {
            title: "Title".into(),
            description: "Description".into(),
            transcript: "Transcript".into(),
        };
        let indicator_locale = || DeepfakeIndicatorLocale {
            label: "Clue".into(),
            tooltip: "Tip".into(),
            explanation: "Why".into(),
        };
        CreateDeepfakeCaseRequest {
            pack_id: Uuid::new_v4(),
            difficulty: 1,
            order_index: 1,
            media_kind: "audio".into(),
            correct_verdict: "real".into(),
            creation_method: "authentic recording".into(),
            en: localized(),
            pt: localized(),
            indicators: (0..3)
                .map(|_| DeepfakeIndicatorInput {
                    supports_verdict: "real".into(),
                    is_present: true,
                    en: indicator_locale(),
                    pt: indicator_locale(),
                })
                .collect(),
            provenance: DeepfakeProvenanceInput {
                contributor_alias: "Contributor A".into(),
                consent_date: chrono::Utc::now().date_naive(),
                consent_reference: "CONSENT-1".into(),
                allowed_uses: "Training".into(),
                admin_attested: true,
                source_kind: "authentic".into(),
                generation_tool: None,
                generation_model: None,
            },
        }
    }

    #[test]
    fn validates_complete_case() {
        assert!(validate_case(&valid_case()).is_ok());
    }

    #[test]
    fn generated_case_requires_tool_details() {
        let mut case = valid_case();
        case.provenance.source_kind = "externally_generated".into();
        assert!(validate_case(&case).is_err());
    }
}
