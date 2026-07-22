use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{Postgres, QueryBuilder, Row, Transaction};
use uuid::Uuid;

use crate::db::Db;
use crate::middleware::Auth;
use crate::models::admin::{
    AdminChallengeRequest, AdminOverviewResponse, ApproveQuestionRequest, CategoryRequest,
};
use crate::ServerError;

fn internal(error: sqlx::Error) -> ServerError {
    ServerError::Internal(error.to_string())
}

async fn require_admin(auth: &Auth, db: &Db) -> Result<Uuid, ServerError> {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM admin_users WHERE user_id = $1")
        .bind(&auth.0.user_id)
        .fetch_optional(db)
        .await
        .map_err(internal)?
        .ok_or_else(|| ServerError::Forbidden("Administrator access required".into()))
}

fn validate_category(body: &CategoryRequest) -> Result<(), ServerError> {
    if body.name.trim().is_empty() || body.slug.trim().is_empty() {
        return Err(ServerError::BadRequest(
            "Category name and slug are required".into(),
        ));
    }
    if !body.slug.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
    }) {
        return Err(ServerError::BadRequest(
            "Category slug may contain lowercase letters, numbers, and hyphens only".into(),
        ));
    }
    Ok(())
}

fn validate_challenge(body: &AdminChallengeRequest) -> Result<(), ServerError> {
    if !(1..=5).contains(&body.difficulty) {
        return Err(ServerError::BadRequest(
            "Difficulty must be between 1 and 5".into(),
        ));
    }
    if body.order_index < 0 {
        return Err(ServerError::BadRequest(
            "Order index cannot be negative".into(),
        ));
    }
    if body.en.title.trim().is_empty() || body.pt.title.trim().is_empty() {
        return Err(ServerError::BadRequest(
            "English and Portuguese titles are required".into(),
        ));
    }
    if body.options.len() < 2 {
        return Err(ServerError::BadRequest(
            "At least two options are required".into(),
        ));
    }
    if body
        .options
        .iter()
        .filter(|option| option.is_correct)
        .count()
        != 1
    {
        return Err(ServerError::BadRequest(
            "Exactly one option must be correct".into(),
        ));
    }
    if body.options.iter().any(|option| {
        option.translations.en.trim().is_empty() || option.translations.pt.trim().is_empty()
    }) {
        return Err(ServerError::BadRequest(
            "Every option requires English and Portuguese content".into(),
        ));
    }
    Ok(())
}

async fn write_challenge_children(
    transaction: &mut Transaction<'_, Postgres>,
    challenge_id: Uuid,
    body: &AdminChallengeRequest,
) -> Result<(), ServerError> {
    for (locale, content) in [("en", &body.en), ("pt", &body.pt)] {
        sqlx::query(
            r#"INSERT INTO challenges_i18n (challenge_id, locale, title, description)
               VALUES ($1, $2, $3, $4)
               ON CONFLICT (challenge_id, locale) DO UPDATE SET
                 title = EXCLUDED.title,
                 description = EXCLUDED.description,
                 updated_at = NOW()"#,
        )
        .bind(challenge_id)
        .bind(locale)
        .bind(content.title.trim())
        .bind(content.description.as_deref().map(str::trim))
        .execute(&mut **transaction)
        .await
        .map_err(internal)?;
    }

    for option in &body.options {
        let option_id = sqlx::query_scalar::<_, Uuid>(
            r#"INSERT INTO challenge_options (challenge_id, content, is_correct)
               VALUES ($1, $2, $3) RETURNING id"#,
        )
        .bind(challenge_id)
        .bind(option.translations.en.trim())
        .bind(option.is_correct)
        .fetch_one(&mut **transaction)
        .await
        .map_err(internal)?;

        for (locale, content) in [
            ("en", option.translations.en.trim()),
            ("pt", option.translations.pt.trim()),
        ] {
            sqlx::query(
                "INSERT INTO challenge_options_i18n (option_id, locale, content) VALUES ($1, $2, $3)",
            )
            .bind(option_id)
            .bind(locale)
            .bind(content)
            .execute(&mut **transaction)
            .await
            .map_err(internal)?;
        }
    }
    Ok(())
}

async fn challenge_json(db: &Db, id: Uuid) -> Result<Value, ServerError> {
    let challenge = sqlx::query(
        r#"SELECT id, category_id, difficulty, order_index, is_published, published_at,
                  created_at, updated_at
           FROM challenges WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    .map_err(internal)?
    .ok_or_else(|| ServerError::NotFound("Challenge not found".into()))?;

    let translations = sqlx::query(
        "SELECT locale, title, description FROM challenges_i18n WHERE challenge_id = $1",
    )
    .bind(id)
    .fetch_all(db)
    .await
    .map_err(internal)?;
    let mut localized = json!({"en": null, "pt": null});
    for row in translations {
        localized[row.get::<String, _>("locale")] = json!({
            "title": row.get::<String, _>("title"),
            "description": row.get::<Option<String>, _>("description")
        });
    }

    let options = sqlx::query(
        r#"SELECT o.id, o.is_correct,
                  MAX(CASE WHEN oi.locale = 'en' THEN oi.content END) AS content_en,
                  MAX(CASE WHEN oi.locale = 'pt' THEN oi.content END) AS content_pt
           FROM challenge_options o
           LEFT JOIN challenge_options_i18n oi ON oi.option_id = o.id
           WHERE o.challenge_id = $1
           GROUP BY o.id, o.is_correct, o.created_at
           ORDER BY o.created_at"#,
    )
    .bind(id)
    .fetch_all(db)
    .await
    .map_err(internal)?
    .into_iter()
    .map(|row| {
        json!({
            "id": row.get::<Uuid, _>("id"),
            "is_correct": row.get::<bool, _>("is_correct"),
            "translations": {
                "en": row.get::<Option<String>, _>("content_en").unwrap_or_default(),
                "pt": row.get::<Option<String>, _>("content_pt").unwrap_or_default()
            }
        })
    })
    .collect::<Vec<_>>();

    Ok(json!({
        "id": challenge.get::<Uuid, _>("id"),
        "category_id": challenge.get::<Uuid, _>("category_id"),
        "difficulty": challenge.get::<i32, _>("difficulty"),
        "order_index": challenge.get::<i32, _>("order_index"),
        "is_published": challenge.get::<bool, _>("is_published"),
        "published_at": challenge.get::<Option<chrono::DateTime<chrono::Utc>>, _>("published_at"),
        "created_at": challenge.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": challenge.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
        "translations": localized,
        "options": options
    }))
}

#[utoipa::path(
    get, path = "/api/v1/admin/overview",
    responses((status = 200, body = AdminOverviewResponse), (status = 403)),
    security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn admin_overview(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let row = sqlx::query(
        r#"SELECT
          (SELECT COUNT(*) FROM pending_challenges WHERE status = 'pending') AS pending_questions,
          (SELECT COUNT(*) FROM pending_challenges WHERE status = 'rejected') AS rejected_questions,
          (SELECT COUNT(*) FROM challenges WHERE is_published = false) AS draft_challenges,
          (SELECT COUNT(*) FROM challenges WHERE is_published = true) AS published_challenges,
          (SELECT COUNT(*) FROM challenge_categories) AS categories,
          (SELECT COUNT(*) FROM admin_users) AS administrators"#,
    )
    .fetch_one(&db)
    .await
    .map_err(internal)?;
    Ok(Json(AdminOverviewResponse {
        pending_questions: row.get("pending_questions"),
        rejected_questions: row.get("rejected_questions"),
        draft_challenges: row.get("draft_challenges"),
        published_challenges: row.get("published_challenges"),
        categories: row.get("categories"),
        administrators: row.get("administrators"),
    }))
}

#[utoipa::path(
    get, path = "/api/v1/admin/categories",
    responses((status = 200), (status = 403)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn list_categories(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let categories = sqlx::query(
        "SELECT id, name, slug, description, created_at, updated_at FROM challenge_categories ORDER BY name",
    )
    .fetch_all(&db)
    .await
    .map_err(internal)?
    .into_iter()
    .map(|row| json!({
        "id": row.get::<Uuid, _>("id"), "name": row.get::<String, _>("name"),
        "slug": row.get::<String, _>("slug"), "description": row.get::<Option<String>, _>("description"),
        "created_at": row.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": row.get::<chrono::DateTime<chrono::Utc>, _>("updated_at")
    })).collect::<Vec<_>>();
    Ok(Json(json!({"categories": categories})))
}

#[utoipa::path(
    post, path = "/api/v1/admin/categories", request_body = CategoryRequest,
    responses((status = 201), (status = 400), (status = 403), (status = 409)),
    security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn create_category(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<CategoryRequest>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    validate_category(&body)?;
    let id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO challenge_categories (name, slug, description) VALUES ($1, $2, $3) RETURNING id",
    ).bind(body.name.trim()).bind(body.slug.trim()).bind(body.description.as_deref().map(str::trim))
      .fetch_one(&db).await.map_err(|error| match error {
          sqlx::Error::Database(ref db_error) if db_error.is_unique_violation() => ServerError::Conflict("Category name or slug already exists".into()),
          other => internal(other),
      })?;
    Ok((axum::http::StatusCode::CREATED, Json(json!({"id": id}))))
}

#[utoipa::path(
    get, path = "/api/v1/admin/categories/{id}", params(("id" = Uuid, Path)),
    responses((status = 200), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn get_category(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let row =
        sqlx::query("SELECT id, name, slug, description FROM challenge_categories WHERE id = $1")
            .bind(id)
            .fetch_optional(&db)
            .await
            .map_err(internal)?
            .ok_or_else(|| ServerError::NotFound("Category not found".into()))?;
    Ok(Json(
        json!({"id": row.get::<Uuid,_>("id"), "name": row.get::<String,_>("name"), "slug": row.get::<String,_>("slug"), "description": row.get::<Option<String>,_>("description")}),
    ))
}

#[utoipa::path(
    put, path = "/api/v1/admin/categories/{id}", params(("id" = Uuid, Path)), request_body = CategoryRequest,
    responses((status = 200), (status = 400), (status = 404), (status = 409)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn update_category(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
    Json(body): Json<CategoryRequest>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    validate_category(&body)?;
    let result = sqlx::query("UPDATE challenge_categories SET name=$1, slug=$2, description=$3, updated_at=NOW() WHERE id=$4")
        .bind(body.name.trim()).bind(body.slug.trim()).bind(body.description.as_deref().map(str::trim)).bind(id)
        .execute(&db).await.map_err(|error| match error {
            sqlx::Error::Database(ref db_error) if db_error.is_unique_violation() => ServerError::Conflict("Category name or slug already exists".into()),
            other => internal(other),
        })?;
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound("Category not found".into()));
    }
    Ok(Json(json!({"success": true})))
}

#[utoipa::path(
    delete, path = "/api/v1/admin/categories/{id}", params(("id" = Uuid, Path)),
    responses((status = 200), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn delete_category(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let result = sqlx::query("DELETE FROM challenge_categories WHERE id=$1")
        .bind(id)
        .execute(&db)
        .await
        .map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound("Category not found".into()));
    }
    Ok(Json(json!({"success": true})))
}

#[derive(Debug, Deserialize)]
pub struct ChallengeQuery {
    pub category_id: Option<Uuid>,
    pub status: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/admin/challenges",
    params(("category_id" = Option<Uuid>, Query), ("status" = Option<String>, Query)),
    responses((status = 200), (status = 403)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn list_admin_challenges(
    auth: Auth,
    State(db): State<Db>,
    Query(params): Query<ChallengeQuery>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let mut builder = QueryBuilder::<Postgres>::new("SELECT id FROM challenges WHERE TRUE");
    if let Some(category_id) = params.category_id {
        builder.push(" AND category_id = ").push_bind(category_id);
    }
    match params.status.as_deref() {
        Some("published") => {
            builder.push(" AND is_published = true");
        }
        Some("draft") => {
            builder.push(" AND is_published = false");
        }
        Some(_) => {
            return Err(ServerError::BadRequest(
                "Status must be draft or published".into(),
            ))
        }
        None => {}
    }
    builder.push(" ORDER BY order_index, created_at");
    let ids = builder
        .build()
        .fetch_all(&db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|row| row.get::<Uuid, _>("id"))
        .collect::<Vec<_>>();
    let mut challenges = Vec::with_capacity(ids.len());
    for id in ids {
        challenges.push(challenge_json(&db, id).await?);
    }
    Ok(Json(json!({"challenges": challenges})))
}

#[utoipa::path(
    post, path = "/api/v1/admin/challenges", request_body = AdminChallengeRequest,
    responses((status = 201), (status = 400), (status = 403)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn create_challenge(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<AdminChallengeRequest>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    validate_challenge(&body)?;
    let mut transaction = db.begin().await.map_err(internal)?;
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"INSERT INTO challenges (category_id, title, description, difficulty, order_index, is_published, published_at)
           VALUES ($1,$2,$3,$4,$5,$6,CASE WHEN $6 THEN NOW() ELSE NULL END) RETURNING id"#,
    ).bind(body.category_id).bind(body.en.title.trim()).bind(body.en.description.as_deref().map(str::trim))
      .bind(body.difficulty).bind(body.order_index).bind(body.is_published)
      .fetch_one(&mut *transaction).await.map_err(internal)?;
    write_challenge_children(&mut transaction, id, &body).await?;
    transaction.commit().await.map_err(internal)?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(challenge_json(&db, id).await?),
    ))
}

#[utoipa::path(
    get, path = "/api/v1/admin/challenges/{id}", params(("id" = Uuid, Path)),
    responses((status = 200), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn get_admin_challenge(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    Ok(Json(challenge_json(&db, id).await?))
}

#[utoipa::path(
    put, path = "/api/v1/admin/challenges/{id}", params(("id" = Uuid, Path)), request_body = AdminChallengeRequest,
    responses((status = 200), (status = 400), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn update_challenge(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
    Json(body): Json<AdminChallengeRequest>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    validate_challenge(&body)?;
    let mut transaction = db.begin().await.map_err(internal)?;
    let result = sqlx::query(
        r#"UPDATE challenges SET category_id=$1, title=$2, description=$3, difficulty=$4, order_index=$5,
             is_published=$6, published_at=CASE WHEN $6 THEN COALESCE(published_at, NOW()) ELSE NULL END, updated_at=NOW()
           WHERE id=$7"#,
    ).bind(body.category_id).bind(body.en.title.trim()).bind(body.en.description.as_deref().map(str::trim))
      .bind(body.difficulty).bind(body.order_index).bind(body.is_published).bind(id)
      .execute(&mut *transaction).await.map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound("Challenge not found".into()));
    }
    sqlx::query("DELETE FROM challenge_options WHERE challenge_id=$1")
        .bind(id)
        .execute(&mut *transaction)
        .await
        .map_err(internal)?;
    write_challenge_children(&mut transaction, id, &body).await?;
    transaction.commit().await.map_err(internal)?;
    Ok(Json(challenge_json(&db, id).await?))
}

#[utoipa::path(
    delete, path = "/api/v1/admin/challenges/{id}", params(("id" = Uuid, Path)),
    responses((status = 200), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn delete_challenge(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let result = sqlx::query("DELETE FROM challenges WHERE id=$1")
        .bind(id)
        .execute(&db)
        .await
        .map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound("Challenge not found".into()));
    }
    Ok(Json(json!({"success": true})))
}

#[derive(Debug, Deserialize)]
pub struct QuestionsQueryV1 {
    pub status: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/admin/questions", params(("status" = Option<String>, Query)),
    responses((status = 200), (status = 403)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn list_questions_v1(
    auth: Auth,
    State(db): State<Db>,
    Query(params): Query<QuestionsQueryV1>,
) -> Result<impl IntoResponse, ServerError> {
    require_admin(&auth, &db).await?;
    let status = params.status.as_deref().unwrap_or("pending");
    if !matches!(status, "pending" | "rejected") {
        return Err(ServerError::BadRequest(
            "Status must be pending or rejected".into(),
        ));
    }
    let questions = sqlx::query(
        r#"SELECT pc.id, pc.title, pc.description, pc.submitted_language, pc.options, pc.assigned_category_id,
                  pc.status, pc.submitted_at, pc.reviewed_at, u.name AS submitter_name, u.email AS submitter_email,
                  cc.name AS category_name, cc.slug AS category_slug
           FROM pending_challenges pc
           LEFT JOIN users u ON u.id=pc.submitted_by_user_id
           LEFT JOIN challenge_categories cc ON cc.id=pc.assigned_category_id
           WHERE pc.status=$1 ORDER BY pc.submitted_at DESC"#,
    ).bind(status).fetch_all(&db).await.map_err(internal)?
      .into_iter().map(|row| json!({
          "id": row.get::<Uuid,_>("id"), "title": row.get::<String,_>("title"),
          "description": row.get::<Option<String>,_>("description"), "submitted_language": row.get::<Option<String>,_>("submitted_language"),
          "options": row.get::<Value,_>("options"), "assigned_category_id": row.get::<Option<Uuid>,_>("assigned_category_id"),
          "status": row.get::<Option<String>,_>("status"), "submitted_at": row.get::<chrono::DateTime<chrono::Utc>,_>("submitted_at"),
          "reviewed_at": row.get::<Option<chrono::DateTime<chrono::Utc>>,_>("reviewed_at"),
          "submitted_by_user": {"name": row.get::<Option<String>,_>("submitter_name"), "email": row.get::<Option<String>,_>("submitter_email")},
          "assigned_category": {"name": row.get::<Option<String>,_>("category_name"), "slug": row.get::<Option<String>,_>("category_slug")}
      })).collect::<Vec<_>>();
    Ok(Json(json!({"questions": questions})))
}

fn translated_option(translations: &Value, locale: &str, index: usize) -> Option<String> {
    translations
        .get(locale)?
        .as_array()?
        .get(index)?
        .as_str()
        .map(str::to_owned)
}

#[utoipa::path(
    post, path = "/api/v1/admin/questions/{id}/approve", params(("id" = Uuid, Path)), request_body = ApproveQuestionRequest,
    responses((status = 200), (status = 400), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn approve_question_v1(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
    Json(body): Json<ApproveQuestionRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let admin_id = require_admin(&auth, &db).await?;
    let mut transaction = db.begin().await.map_err(internal)?;
    let pending = sqlx::query(
        "SELECT title, description, submitted_language, options, assigned_category_id FROM pending_challenges WHERE id=$1 AND status='pending' FOR UPDATE",
    ).bind(id).fetch_optional(&mut *transaction).await.map_err(internal)?
      .ok_or_else(|| ServerError::NotFound("Pending question not found".into()))?;
    let language = pending
        .get::<Option<String>, _>("submitted_language")
        .unwrap_or_else(|| "en".into());
    let original_title = pending.get::<String, _>("title");
    let original_description = pending.get::<Option<String>, _>("description");
    let title_en = if language == "en" {
        original_title.clone()
    } else {
        body.translated_title_en.clone().unwrap_or_default()
    };
    let title_pt = if language == "pt" {
        original_title.clone()
    } else {
        body.translated_title_pt.clone().unwrap_or_default()
    };
    if title_en.trim().is_empty() || title_pt.trim().is_empty() {
        return Err(ServerError::BadRequest(
            "English and Portuguese titles are required".into(),
        ));
    }
    let description_en = if language == "en" {
        original_description.clone()
    } else {
        body.translated_description_en.clone()
    };
    let description_pt = if language == "pt" {
        original_description
    } else {
        body.translated_description_pt.clone()
    };
    let category_id = body
        .category_id
        .or(pending.get::<Option<Uuid>, _>("assigned_category_id"))
        .ok_or_else(|| ServerError::BadRequest("Category is required".into()))?;
    let difficulty = body.difficulty.unwrap_or(1);
    if !(1..=5).contains(&difficulty) {
        return Err(ServerError::BadRequest(
            "Difficulty must be between 1 and 5".into(),
        ));
    }
    let original_options = pending.get::<Value, _>("options");
    let original_options = original_options
        .as_array()
        .ok_or_else(|| ServerError::BadRequest("Invalid pending options".into()))?;
    let translations = body.translated_options.unwrap_or_else(|| json!({}));
    if original_options.len() < 2
        || original_options
            .iter()
            .filter(|option| {
                option
                    .get("is_correct")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
            })
            .count()
            != 1
    {
        return Err(ServerError::BadRequest(
            "Pending question must have at least two options and one correct answer".into(),
        ));
    }
    let challenge_id = sqlx::query_scalar::<_,Uuid>(
        r#"INSERT INTO challenges (category_id,title,description,difficulty,order_index,is_published,published_at)
           VALUES ($1,$2,$3,$4,0,true,NOW()) RETURNING id"#,
    ).bind(category_id).bind(title_en.trim()).bind(description_en.as_deref().map(str::trim)).bind(difficulty)
      .fetch_one(&mut *transaction).await.map_err(internal)?;
    for (locale, title, description) in [
        ("en", &title_en, &description_en),
        ("pt", &title_pt, &description_pt),
    ] {
        sqlx::query("INSERT INTO challenges_i18n (challenge_id,locale,title,description) VALUES ($1,$2,$3,$4)")
            .bind(challenge_id).bind(locale).bind(title.trim()).bind(description.as_deref().map(str::trim))
            .execute(&mut *transaction).await.map_err(internal)?;
    }
    for (index, option) in original_options.iter().enumerate() {
        let source = option
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let content_en = if language == "en" {
            source.clone()
        } else {
            translated_option(&translations, "en", index).unwrap_or_default()
        };
        let content_pt = if language == "pt" {
            source
        } else {
            translated_option(&translations, "pt", index).unwrap_or_default()
        };
        if content_en.trim().is_empty() || content_pt.trim().is_empty() {
            return Err(ServerError::BadRequest(
                "Every option requires English and Portuguese content".into(),
            ));
        }
        let is_correct = option
            .get("is_correct")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let option_id = sqlx::query_scalar::<_,Uuid>("INSERT INTO challenge_options (challenge_id,content,is_correct) VALUES ($1,$2,$3) RETURNING id")
            .bind(challenge_id).bind(content_en.trim()).bind(is_correct).fetch_one(&mut *transaction).await.map_err(internal)?;
        for (locale, content) in [("en", content_en.as_str()), ("pt", content_pt.as_str())] {
            sqlx::query(
                "INSERT INTO challenge_options_i18n (option_id,locale,content) VALUES ($1,$2,$3)",
            )
            .bind(option_id)
            .bind(locale)
            .bind(content.trim())
            .execute(&mut *transaction)
            .await
            .map_err(internal)?;
        }
    }
    let result = sqlx::query("DELETE FROM pending_challenges WHERE id=$1 AND status='pending'")
        .bind(id)
        .execute(&mut *transaction)
        .await
        .map_err(internal)?;
    if result.rows_affected() != 1 {
        return Err(ServerError::Conflict(
            "Question was already reviewed".into(),
        ));
    }
    transaction.commit().await.map_err(internal)?;
    Ok(Json(
        json!({"success":true,"challenge_id":challenge_id,"reviewed_by":admin_id}),
    ))
}

#[utoipa::path(
    post, path = "/api/v1/admin/questions/{id}/reject", params(("id" = Uuid, Path)),
    responses((status = 200), (status = 404)), security(("bearer_auth" = [])), tag = "admin"
)]
pub async fn reject_question(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ServerError> {
    let admin_id = require_admin(&auth, &db).await?;
    let result = sqlx::query("UPDATE pending_challenges SET status='rejected',reviewed_by_admin_id=$1,reviewed_at=NOW() WHERE id=$2 AND status='pending'")
        .bind(admin_id).bind(id).execute(&db).await.map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound("Pending question not found".into()));
    }
    Ok(Json(json!({"success":true})))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_challenge() -> AdminChallengeRequest {
        AdminChallengeRequest {
            category_id: Uuid::nil(),
            difficulty: 3,
            order_index: 0,
            is_published: false,
            en: crate::models::admin::LocalizedChallengeContent {
                title: "Title".into(),
                description: None,
            },
            pt: crate::models::admin::LocalizedChallengeContent {
                title: "Título".into(),
                description: None,
            },
            options: vec![
                crate::models::admin::AdminChallengeOptionRequest {
                    is_correct: true,
                    translations: crate::models::admin::LocalizedOptionContent {
                        en: "Yes".into(),
                        pt: "Sim".into(),
                    },
                },
                crate::models::admin::AdminChallengeOptionRequest {
                    is_correct: false,
                    translations: crate::models::admin::LocalizedOptionContent {
                        en: "No".into(),
                        pt: "Não".into(),
                    },
                },
            ],
        }
    }

    #[test]
    fn accepts_valid_bilingual_challenge() {
        assert!(validate_challenge(&valid_challenge()).is_ok());
    }

    #[test]
    fn rejects_multiple_correct_options() {
        let mut challenge = valid_challenge();
        challenge.options[1].is_correct = true;
        assert!(validate_challenge(&challenge).is_err());
    }

    #[test]
    fn rejects_missing_translation_and_invalid_difficulty() {
        let mut challenge = valid_challenge();
        challenge.difficulty = 6;
        challenge.options[0].translations.pt.clear();
        assert!(validate_challenge(&challenge).is_err());
    }
}
