mod smtp;

use axum::http::HeaderValue;
use tower_http::set_header::SetResponseHeaderLayer;
use axum::Router;
use leptos::prelude::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use leptos_meta::{MetaTags, Stylesheet};
use cortel_web::App;
use cortel_core::state::AppState;
use tokio::time::{self, Duration};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    let max_inboxes = std::env::var("MAX_INBOXES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    
    let domains = cortel_core::get_configured_domains();

    let _site_name = cortel_core::get_site_name();

    tracing::info!("Configured domains: {:?}", domains);
    let state = AppState::new(max_inboxes, domains);
    
    let cleanup_state = state.clone();
    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(60));
        loop {
            interval.tick().await;
            cleanup_state.cleanup();
        }
    });

    let smtp_state = state.clone();
    let smtp_port = std::env::var("SMTP_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(2525);
    tokio::spawn(async move {
        smtp::serve(smtp_port, smtp_state).await;
    });

    let connect_src = std::env::var("CSP_CONNECT_SRC")
        .unwrap_or_else(|_| "'self' ws://127.0.0.1:3001".to_string());

    let csp = format!("default-src 'self'; \
               script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
               style-src 'self' 'unsafe-inline'; \
               img-src 'self' data:; \
               connect-src {}; \
               frame-src 'self'; \
               object-src 'none'; \
               base-uri 'self';", connect_src);

    let app = Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .layer(SetResponseHeaderLayer::if_not_present(
            axum::http::header::CONTENT_SECURITY_POLICY,
            HeaderValue::try_from(csp).unwrap(),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            axum::http::header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            axum::http::header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            axum::http::header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            axum::http::header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            axum::http::header::HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
        ))
        .with_state(leptos_options)
        .layer(axum::Extension(state));

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on http://{}", addr);
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .await
        .unwrap();
}

fn shell(options: LeptosOptions) -> impl IntoView {
    let site_name = cortel_core::get_site_name();
    let description = cortel_core::get_meta_description();
    let brand_color = cortel_core::get_brand_color();

    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options=options.clone() />
                <title>{site_name}</title>
                <meta name="description" content=description/>
                <style>
                    {format!(":root {{ --brand-color: {}; }}", brand_color)}
                </style>
                <Stylesheet id="leptos" href="/pkg/cortel-web.css"/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}
