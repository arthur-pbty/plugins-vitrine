use axum::{body::Body, http::Request, response::Response};
use http_body_util::BodyExt;
use plugins::{app, pages::mes_sites::SITES, plugins::PLUGINS, Langue};
use tower::ServiceExt;

const SITE: &str = "https://plugins.arthurp.fr";

async fn get(path: &str) -> Response {
    app()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn corps(r: Response) -> String {
    String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

async fn texte(path: &str) -> String {
    let r = get(path).await;
    assert_eq!(r.status(), 200, "{path}");
    corps(r).await
}

/// Toutes les pages indexables : (adresse, langue, adresse dans l'autre langue).
fn pages() -> Vec<(String, &'static str, String)> {
    let mut paires = vec![
        ("/".to_string(), "/en/".to_string()),
        ("/mentions-legales".into(), "/en/legal-notice".into()),
        ("/confidentialite".into(), "/en/privacy".into()),
    ];
    paires.extend(
        PLUGINS
            .iter()
            .map(|p| (p.chemin(Langue::Fr), p.chemin(Langue::En))),
    );
    paires
        .into_iter()
        .flat_map(|(fr, en)| [(fr.clone(), "fr", en.clone()), (en, "en", fr)])
        .collect()
}

fn entre<'a>(html: &'a str, avant: &str, apres: &str) -> &'a str {
    html.split(avant)
        .nth(1)
        .unwrap()
        .split(apres)
        .next()
        .unwrap()
}

#[tokio::test]
async fn chaque_page_est_complete_pour_les_moteurs() {
    let (mut titres, mut descriptions) = (vec![], vec![]);
    for (chemin, langue, autre) in pages() {
        let r = get(&chemin).await;
        assert_eq!(r.status(), 200, "{chemin}");
        assert_eq!(r.headers()["content-language"], langue, "{chemin}");
        let html = corps(r).await;
        assert!(html.contains(&format!("<html lang=\"{langue}\">")));
        assert!(html.contains(&format!("rel=\"canonical\" href=\"{SITE}{chemin}\"")));
        let l_autre = if langue == "fr" { "en" } else { "fr" };
        assert!(html.contains(&format!("hreflang=\"{l_autre}\" href=\"{SITE}{autre}\"")));
        assert_eq!(html.matches("<h1").count(), 1, "{chemin} : un seul h1");
        let titre = entre(&html, "<title>", "</title>").replace("&amp;", "&");
        let desc = entre(&html, "name=\"description\" content=\"", "\"").to_string();
        assert!(titre.chars().count() <= 70, "{chemin} : titre trop long");
        assert!(
            desc.chars().count() <= 160,
            "{chemin} : description de {}",
            desc.chars().count()
        );
        assert!(!titres.contains(&titre), "titre en double : {titre}");
        assert!(
            !descriptions.contains(&desc),
            "description en double : {desc}"
        );
        titres.push(titre);
        descriptions.push(desc);
    }
}

#[tokio::test]
async fn les_fichiers_et_liens_internes_existent() {
    for (page, ..) in pages() {
        let html = texte(&page).await;
        assert!(!html.contains("src=\"http"), "{page} : ressource externe");
        for morceau in html.split("=\"/").skip(1) {
            let chemin = format!("/{}", morceau.split(['"', '?', '#']).next().unwrap());
            // Le script d'Audience est servi par Caddy, devant le site.
            if chemin == "/_a/v.js" {
                continue;
            }
            assert_eq!(get(&chemin).await.status(), 200, "{page} cite {chemin}");
        }
        for morceau in html.split("property=\"og:image\" content=\"").skip(1) {
            let url = morceau.split(['"', '?']).next().unwrap();
            let r = get(url.strip_prefix(SITE).unwrap()).await;
            assert_eq!(r.status(), 200, "{url}");
            assert_eq!(r.headers()["content-type"], "image/jpeg");
        }
    }
}

#[tokio::test]
async fn pages_des_plugins() {
    for p in &PLUGINS {
        let html = texte(&p.chemin(Langue::Fr)).await;
        assert!(html.contains(&p.installation()), "{}", p.slug);
        assert!(html.contains(&format!("omarchy plugin remove {}", p.id)));
        assert!(html.contains(&format!("href=\"{}\"", p.depot)));
        assert_eq!(
            html.contains("plugins.omarchy.org/plugin.html"),
            p.marketplace
        );
        assert!(html.contains("\"@type\":\"SoftwareApplication\""));
        // L'accueil mène à chaque plugin, et chaque plugin mène aux autres.
        assert!(texte("/").await.contains(&format!("href=\"/{}\"", p.slug)));
        for autre in PLUGINS.iter().filter(|a| a.slug != p.slug) {
            assert!(html.contains(&format!("href=\"/{}\"", autre.slug)));
        }
    }
    assert!(!texte("/en/ugreen-nas").await.contains("ton-compte"));
}

#[tokio::test]
async fn le_bloc_mes_sites_garde_son_ordre() {
    let html = texte("/").await;
    let mut depuis = html.find("id=\"mes-sites\"").unwrap();
    for (url, ..) in SITES.iter().filter(|s| s.0 != "https://plugins.arthurp.fr") {
        let lien = format!("href=\"{url}\"");
        depuis += html[depuis..]
            .find(&lien)
            .unwrap_or_else(|| panic!("{url} absent ou dans le désordre"))
            + lien.len();
    }
}

#[tokio::test]
async fn sitemap_robots_sante() {
    let s = texte("/sitemap.xml").await;
    assert_eq!(s.matches("<url>").count(), pages().len());
    for (chemin, ..) in pages() {
        assert!(
            s.contains(&format!("<loc>{SITE}{chemin}</loc>")),
            "{chemin}"
        );
    }
    for morceau in s.split("<image:loc>").skip(1) {
        let url = morceau.split('<').next().unwrap();
        assert_eq!(get(url.strip_prefix(SITE).unwrap()).await.status(), 200);
    }
    assert!(texte("/robots.txt")
        .await
        .contains(&format!("Sitemap: {SITE}/sitemap.xml")));
    assert_eq!(texte("/healthz").await, "ok\n");
    assert_eq!(get("/favicon.ico").await.status(), 200);
}

#[tokio::test]
async fn erreurs_redirections_et_securite() {
    for (chemin, langue) in [("/rien", "fr"), ("/en/rien", "en"), ("/a/b/c", "fr")] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 404, "{chemin}");
        assert_eq!(r.headers()["content-language"], langue);
        assert!(corps(r).await.contains("noindex"));
    }
    for (de, vers) in [("/en", "/en/"), ("/index.html", "/")] {
        let r = get(de).await;
        assert_eq!(r.status(), 308);
        assert_eq!(r.headers()["location"], vers);
    }
    let r = get("/").await;
    assert_eq!(r.headers()["content-security-policy"], plugins::CSP);
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
    assert_eq!(r.headers()["x-frame-options"], "DENY");
}
