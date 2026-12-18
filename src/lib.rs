//! plugins.arthurp.fr : les plugins Omarchy d'Arthur Puechberty.

pub mod assets;
pub mod langue;
pub mod pages;
pub mod plugins;

pub use langue::Langue;

use axum::{
    extract::{Path, Request},
    http::{header, HeaderValue, StatusCode, Uri},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use pages::gabarit::SITE;
use plugins::PLUGINS;

/// Tout vient du site lui-même.
pub const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; font-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'none'";

async fn securite(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("content-security-policy", HeaderValue::from_static(CSP));
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    r
}

/// Page HTML avec son en-tête Content-Language.
fn html(l: Langue, code: StatusCode, corps: String) -> Response {
    let mut r = (code, Html(corps)).into_response();
    let h = r.headers_mut();
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=600"),
    );
    h.insert(header::CONTENT_LANGUAGE, HeaderValue::from_static(l.code()));
    r
}

fn redirection(vers: &'static str) -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, vers)]).into_response()
}

/// Date de la dernière modification du contenu de l'accueil et des pages légales.
const MISE_A_JOUR: &str = "2026-12-18";

async fn sitemap() -> Response {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">"#,
    );
    let mut ajouter = |fr: &str, en: &str, date: &str, image: Option<String>| {
        let alternes = format!(
            r#"<xhtml:link rel="alternate" hreflang="fr" href="{SITE}{fr}"/><xhtml:link rel="alternate" hreflang="en" href="{SITE}{en}"/><xhtml:link rel="alternate" hreflang="x-default" href="{SITE}{fr}"/>"#
        );
        let image = image
            .map(|i| {
                format!(
                    "<image:image><image:loc>{SITE}{}</image:loc></image:image>",
                    assets::url(&i)
                )
            })
            .unwrap_or_default();
        for chemin in [fr, en] {
            s += &format!(
                "<url><loc>{SITE}{chemin}</loc><lastmod>{date}</lastmod>{alternes}{image}</url>"
            );
        }
    };
    ajouter("/", "/en/", MISE_A_JOUR, None);
    for p in &PLUGINS {
        ajouter(
            &p.chemin(Langue::Fr),
            &p.chemin(Langue::En),
            MISE_A_JOUR.max(p.modifie),
            Some(p.capture()),
        );
    }
    ajouter("/mentions-legales", "/en/legal-notice", MISE_A_JOUR, None);
    ajouter("/confidentialite", "/en/privacy", MISE_A_JOUR, None);
    s += "</urlset>";
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        s,
    )
        .into_response()
}

fn page_plugin(l: Langue, slug: &str) -> Response {
    match plugins::trouver(slug) {
        Some(p) => html(l, StatusCode::OK, pages::plugin::page(l, p)),
        None => html(l, StatusCode::NOT_FOUND, pages::legal::introuvable(l)),
    }
}

async fn robots() -> Response {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!("User-agent: *\nAllow: /\nDisallow: /healthz\nSitemap: {SITE}/sitemap.xml\n"),
    )
        .into_response()
}

async fn introuvable(uri: Uri) -> Response {
    let l = if uri.path().starts_with("/en/") {
        Langue::En
    } else {
        Langue::Fr
    };
    html(l, StatusCode::NOT_FOUND, pages::legal::introuvable(l))
}

pub fn app() -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { html(Langue::Fr, StatusCode::OK, pages::accueil::page(Langue::Fr)) }),
        )
        .route(
            "/en/",
            get(|| async { html(Langue::En, StatusCode::OK, pages::accueil::page(Langue::En)) }),
        )
        .route("/en", get(|| async { redirection("/en/") }))
        .route("/index.html", get(|| async { redirection("/") }))
        .route(
            "/mentions-legales",
            get(|| async {
                html(
                    Langue::Fr,
                    StatusCode::OK,
                    pages::legal::mentions_legales(Langue::Fr),
                )
            }),
        )
        .route(
            "/confidentialite",
            get(|| async {
                html(
                    Langue::Fr,
                    StatusCode::OK,
                    pages::legal::confidentialite(Langue::Fr),
                )
            }),
        )
        .route(
            "/en/legal-notice",
            get(|| async {
                html(
                    Langue::En,
                    StatusCode::OK,
                    pages::legal::mentions_legales(Langue::En),
                )
            }),
        )
        .route(
            "/en/privacy",
            get(|| async {
                html(
                    Langue::En,
                    StatusCode::OK,
                    pages::legal::confidentialite(Langue::En),
                )
            }),
        )
        .route(
            "/{slug}",
            get(|Path(s): Path<String>| async move { page_plugin(Langue::Fr, &s) }),
        )
        .route(
            "/en/{slug}",
            get(|Path(s): Path<String>| async move { page_plugin(Langue::En, &s) }),
        )
        .route("/sitemap.xml", get(sitemap))
        .route("/robots.txt", get(robots))
        .route(
            "/healthz",
            get(|| async { ([(header::CACHE_CONTROL, "no-store")], "ok\n") }),
        )
        .route(
            "/favicon.ico",
            get(|| assets::servir(Path("favicon.ico".to_string()))),
        )
        .route("/assets/{*path}", get(assets::servir))
        .fallback(introuvable)
        .layer(middleware::from_fn(securite))
}
