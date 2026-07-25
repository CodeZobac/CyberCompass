mod crypto;
mod db;
mod error;
mod handlers;
mod media_storage;
mod middleware;
mod models;

use axum::{
    routing::{get, post, put},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::error::ServerError;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::get_challenges,
        handlers::get_challenges_v1,
        handlers::get_challenge_catalog,
        handlers::submit_deepfake_verdict,
        handlers::get_deepfake_attempt_context,
        handlers::list_deepfake_packs,
        handlers::create_deepfake_pack,
        handlers::create_deepfake_case,
        handlers::create_media_upload,
        handlers::finalize_media_upload,
        handlers::publish_deepfake_pack,
        handlers::deepfake_media_playback,
        handlers::record_progress,
        handlers::submit_question,
        handlers::get_progress,
        handlers::get_progress_v1,
        handlers::record_progress_v1,
        handlers::sync_progress,
        handlers::get_analytics,
        handlers::get_achievements,
        handlers::create_achievement,
        handlers::create_share_link,
        handlers::get_share_links,
        handlers::delete_share_link,
        handlers::get_shared_profile,
        handlers::export_profile,
        handlers::check_admin,
        handlers::list_admins,
        handlers::add_admin,
        handlers::update_admin,
        handlers::delete_admin,
        handlers::admin_overview,
        handlers::list_categories,
        handlers::create_category,
        handlers::get_category,
        handlers::update_category,
        handlers::delete_category,
        handlers::list_admin_challenges,
        handlers::create_challenge,
        handlers::get_admin_challenge,
        handlers::update_challenge,
        handlers::delete_challenge,
        handlers::list_questions_v1,
        handlers::approve_question_v1,
        handlers::reject_question,
        handlers::create_simulation,
        handlers::complete_simulation,
        handlers::get_active_simulation,
        handlers::save_simulation_state,
        handlers::create_disinformation_simulation,
        handlers::record_disinformation_interaction,
        handlers::get_disinformation_results,
    ),
    components(schemas(
        models::challenge::ChallengeCategory,
        models::challenge::Challenge,
        models::challenge::ChallengeWithI18n,
        models::challenge::ChallengeCatalogItem,
        models::challenge::ChallengeCatalogResponse,
        models::challenge::ChallengeOptionWithI18n,
        models::challenge::RecordProgressRequest,
        models::challenge::RecordProgressResponse,
        models::challenge::SubmitQuestionRequest,
        models::challenge::SubmitQuestionResponse,
        models::deepfake::DeepfakeChallengeSet,
        models::deepfake::DeepfakeChallengeItem,
        models::deepfake::DeepfakeMediaDto,
        models::deepfake::DeepfakeOptionDto,
        models::deepfake::DeepfakeIndicatorPrompt,
        models::deepfake::SubmitDeepfakeVerdict,
        models::deepfake::DeepfakeVerdictResponse,
        models::deepfake::IndicatorBreakdown,
        models::deepfake::IndicatorResult,
        models::deepfake::DeepfakeAttemptContext,
        models::deepfake_admin::CreateDeepfakePackRequest,
        models::deepfake_admin::DeepfakePackSummary,
        models::deepfake_admin::CreateDeepfakeCaseRequest,
        models::deepfake_admin::DeepfakeCaseLocale,
        models::deepfake_admin::DeepfakeIndicatorInput,
        models::deepfake_admin::DeepfakeIndicatorLocale,
        models::deepfake_admin::DeepfakeProvenanceInput,
        models::deepfake_admin::CreatedDeepfakeCase,
        models::deepfake_admin::CreateMediaUploadRequest,
        models::deepfake_admin::CreateMediaUploadResponse,
        models::deepfake_admin::FinalizeMediaUploadRequest,
        models::user::User,
        models::user::Claims,
        models::progress::UserChallengeProgress,
        models::progress::AnonymousProgressRequest,
        models::progress::AnonymousProgressResponse,
        models::progress::MigrateProgressRequest,
        models::progress::MigrateProgressResponse,
        models::progress::BeaconSyncRequest,
        models::progress::BeaconSyncResponse,
        models::progress::RecordChoiceRequest,
        models::progress::ChoiceResult,
        models::progress::SyncProgressRequest,
        models::progress::SyncProgressResponse,
        models::progress::ChoiceHistoryItem,
        models::progress::ProgressV1Response,
        models::profile::ProfileAnalytics,
        models::profile::CategoryBreakdown,
        models::profile::RecentActivity,
        models::profile::SimulationSummary,
        models::profile::UserAchievement,
        models::profile::WeakArea,
        models::profile::StreakData,
        models::profile::PeerComparison,
        models::profile::CreateShareLinkRequest,
        models::profile::CreateShareLinkResponse,
        models::admin::AdminCheckResponse,
        models::admin::AdminUser,
        models::admin::AddAdminRequest,
        models::admin::UpdateAdminRequest,
        models::admin::PendingChallenge,
        models::admin::ApproveQuestionRequest,
        models::admin::CategoryRequest,
        models::admin::LocalizedChallengeContent,
        models::admin::LocalizedOptionContent,
        models::admin::AdminChallengeOptionRequest,
        models::admin::AdminChallengeRequest,
        models::admin::AdminOverviewResponse,
        models::progress::MigrateDetail,
        handlers::progress::ProgressItem,
        handlers::progress::ProgressWithChallenge,
        models::simulation::CreateSimulationRequest,
        models::simulation::SimulationSession,
        models::simulation::CompleteSimulationRequest,
        models::simulation::SaveSimulationStateRequest,
        models::simulation::ResumableSimulation,
        models::disinformation::CreateDisinformationSimulationRequest,
        models::disinformation::DisinformationSimulationSession,
        models::disinformation::RecordDisinformationInteractionRequest,
        models::disinformation::DisinformationInteraction,
        models::disinformation::DisinformationResult,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "challenges", description = "Challenge management"),
        (name = "progress", description = "User progress tracking"),
        (name = "profile", description = "Profile and analytics"),
        (name = "admin", description = "Admin operations"),
        (name = "simulations", description = "Adaptive cyberbullying simulations"),
    )
)]
struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let host = std::env::var("BACKEND_HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = std::env::var("BACKEND_PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse()?;

    let pool = db::init_pool(&database_url).await?;
    tracing::info!("Database connection pool established");

    db::run_migrations(&pool).await?;
    tracing::info!("Database migrations applied");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let public_routes = Router::new()
        .route(
            "/api/v1/challenges/catalog",
            get(handlers::get_challenge_catalog),
        )
        .route(
            "/api/progress/anonymous",
            post(handlers::record_anonymous_progress),
        )
        .route("/api/progress/beacon", post(handlers::beacon_sync));

    let internal_routes = Router::new().route(
        "/api/v1/internal/deepfakes/attempts/:id/context",
        get(handlers::get_deepfake_attempt_context),
    );

    let admin_routes = Router::new()
        .route(
            "/api/v1/admin/users",
            get(handlers::list_admins).post(handlers::add_admin),
        )
        .route(
            "/api/v1/admin/users/{id}",
            put(handlers::update_admin).delete(handlers::delete_admin),
        )
        .route("/api/v1/admin/overview", get(handlers::admin_overview))
        .route(
            "/api/v1/admin/categories",
            get(handlers::list_categories).post(handlers::create_category),
        )
        .route(
            "/api/v1/admin/categories/{id}",
            get(handlers::get_category)
                .put(handlers::update_category)
                .delete(handlers::delete_category),
        )
        .route(
            "/api/v1/admin/challenges",
            get(handlers::list_admin_challenges).post(handlers::create_challenge),
        )
        .route(
            "/api/v1/admin/challenges/{id}",
            get(handlers::get_admin_challenge)
                .put(handlers::update_challenge)
                .delete(handlers::delete_challenge),
        )
        .route("/api/v1/admin/questions", get(handlers::list_questions_v1))
        .route(
            "/api/v1/admin/deepfake-packs",
            get(handlers::list_deepfake_packs).post(handlers::create_deepfake_pack),
        )
        .route(
            "/api/v1/admin/deepfake-packs/cases",
            post(handlers::create_deepfake_case),
        )
        .route(
            "/api/v1/admin/deepfake-packs/uploads",
            post(handlers::create_media_upload),
        )
        .route(
            "/api/v1/admin/deepfake-packs/uploads/finalize",
            post(handlers::finalize_media_upload),
        )
        .route(
            "/api/v1/admin/deepfake-packs/:id/publish",
            post(handlers::publish_deepfake_pack),
        )
        .route(
            "/api/v1/admin/questions/{id}/approve",
            post(handlers::approve_question_v1),
        )
        .route(
            "/api/v1/admin/questions/{id}/reject",
            post(handlers::reject_question),
        )
        .route_layer(axum::middleware::from_fn(
            crate::middleware::admin_role_middleware,
        ));

    let authenticated_routes = Router::new()
        .route(
            "/api/challenges",
            get(handlers::get_challenges).post(handlers::record_progress),
        )
        .route(
            "/api/v1/challenges",
            get(handlers::get_challenges_v1).post(handlers::submit_deepfake_verdict),
        )
        .route("/api/challenges/submit", post(handlers::submit_question))
        .route("/api/progress", get(handlers::get_progress))
        .route(
            "/api/v1/progress",
            get(handlers::get_progress_v1).post(handlers::record_progress_v1),
        )
        .route("/api/v1/progress/sync", post(handlers::sync_progress))
        .route(
            "/api/progress/migrate",
            post(handlers::migrate_anonymous_progress),
        )
        .route("/api/profile/analytics", get(handlers::get_analytics))
        .route(
            "/api/profile/achievements",
            get(handlers::get_achievements).post(handlers::create_achievement),
        )
        .route(
            "/api/profile/share",
            post(handlers::create_share_link)
                .get(handlers::get_share_links)
                .delete(handlers::delete_share_link),
        )
        .route(
            "/api/profile/shared/{token}",
            get(handlers::get_shared_profile),
        )
        .route("/api/v1/admin/check", get(handlers::check_admin))
        .route("/api/profile/export", post(handlers::export_profile))
        .route("/api/v1/simulations", post(handlers::create_simulation))
        .route(
            "/api/v1/simulations/:id/complete",
            put(handlers::complete_simulation),
        )
        .route(
            "/api/v1/simulations/:id/state",
            put(handlers::save_simulation_state),
        )
        .route(
            "/api/v1/simulations/active",
            get(handlers::get_active_simulation),
        )
        .route(
            "/api/v1/simulations/disinformation",
            post(handlers::create_disinformation_simulation),
        )
        .route(
            "/api/v1/simulations/:id/interactions",
            post(handlers::record_disinformation_interaction),
        )
        .route(
            "/api/v1/simulations/:id/results",
            get(handlers::get_disinformation_results),
        )
        .route(
            "/api/v1/deepfake-media/:id",
            get(handlers::deepfake_media_playback),
        )
        .merge(admin_routes)
        .layer(axum::middleware::from_fn_with_state(
            pool.clone(),
            crate::middleware::auth_middleware,
        ));

    let app = Router::new()
        .merge(public_routes)
        .merge(internal_routes)
        .merge(authenticated_routes)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(cors)
        .with_state(pool);

    let addr = format!("{}:{}", host, port);
    tracing::info!("Backend service listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
