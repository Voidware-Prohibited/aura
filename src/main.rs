//! Boot Axum + Leptos for the authenticated-dashboard host.

use authenticated_dashboard::{shell, App};
use axum::routing::get;
use axum::Router;
use leptos::config::get_configuration;
use leptos::context::provide_context;
use leptos_axum::{generate_route_list, LeptosRoutes};
use migration::Migrator;
use sea_orm_migration::MigratorTrait;
use tower_http::services::ServeDir;

#[cfg(feature = "ssr")]
async fn orbital_baseline_css() -> impl axum::response::IntoResponse {
    use axum::http::{header, StatusCode};
    use orbital_theme::{default_first_paint_baseline_css, ROOT_THEME_SCOPE_ID};

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        default_first_paint_baseline_css(ROOT_THEME_SCOPE_ID),
    )
}

fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(8 * 1024 * 1024) // Increase worker stack from 2 MB to 8 MB
        .build()
        .expect("Failed to build Tokio runtime")
        .block_on(async_main());
}

async fn async_main() {
    let _ = dotenvy::dotenv();

    use orbital_theme::{
        default_first_paint_baseline_css, BASELINE_STYLESHEET_FILENAME, ROOT_THEME_SCOPE_ID,
    };
    use tower_http::services::ServeFile;
    use authenticated_dashboard::server::batcher::AddressBatcher;
    use authenticated_dashboard::server::scheduler::start_heartbeat_loop;

    simple_logger::init_with_level(log::Level::Info).expect("logger");
    any_spawner::Executor::init_tokio().expect("tokio executor");

    // Ensure public/ exists and write the CSS file on server startup
    let _ = std::fs::create_dir_all("public");
    let css = default_first_paint_baseline_css(ROOT_THEME_SCOPE_ID);
    std::fs::write(format!("public/{BASELINE_STYLESHEET_FILENAME}"), css)
        .expect("failed to write orbital baseline css");

    let conf = get_configuration(None).expect("leptos config");
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);


    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = sea_orm::Database::connect(&db_url)
        .await
        .expect("Failed to connect to database");

    // 1. Initialize batcher and spawn scheduler alongside your SeaORM `db` connection
    let batcher = AddressBatcher::new();
    tokio::spawn(start_heartbeat_loop(batcher.clone(), db.clone()));

    // 2. Inject both into Leptos server function context inside your Axum router setup
    let batcher_ctx = batcher.clone();
    let db_ctx = db.clone();

    Migrator::up(&db, None)
        .await
        .expect("Failed to run database migrations");

    authenticated_dashboard::server::bootstrap::init_admin_bootstrap(&db).await;

    let db_for_routes = db.clone();
    let db_for_server_fns = db.clone();

    let site_root = std::path::PathBuf::from(leptos_options.site_root.as_ref());
    let pkg_dir = site_root.join(leptos_options.site_pkg_dir.as_ref());
    let fonts_dir = site_root.join("fonts");
    let public_dir = site_root.join("public");

    let main_css_path = format!("{}/pkg/authenticated-dashboard.css", leptos_options.site_root);
    let db_fallback = db.clone();

    let app = Router::new()
        .merge(authenticated_dashboard::server::oauth::oauth_routes(db.clone()))
        .route(
            "/api/{*fn_name}",
            axum::routing::any(move |req| {
                let db = db_for_server_fns.clone();
                leptos_axum::handle_server_fns_with_context(
                    move || {
                        leptos::prelude::provide_context(db.clone());
                    },
                    req,
                )
            }),
        )
        .route_service("/main.css", ServeFile::new(main_css_path))
        .route("/orbital-theme-baseline.css", get(orbital_baseline_css))
        .nest_service("/pkg", ServeDir::new(pkg_dir))
        .nest_service("/fonts", ServeDir::new(fonts_dir))
        .nest_service("/public", ServeDir::new(public_dir))
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || {
                leptos::prelude::provide_context(db_for_routes.clone());
                provide_context(batcher_ctx.clone());
                provide_context(db_ctx.clone());
            },
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler_with_context(
            move || {
                leptos::prelude::provide_context(db_fallback.clone());
            },
            shell,
        ))
        .with_state(leptos_options);

    log::info!("authenticated-dashboard listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind authenticated-dashboard");
    axum::serve(listener, app.into_make_service())
        .await
        .expect("serve authenticated-dashboard");
}
