//! La page d'un plugin.

use crate::assets::url;
use crate::pages::gabarit::{commande, feuille, gabarit, Page, SITE};
use crate::plugins::{Plugin, PLUGINS};
use crate::Langue;
use maud::{html, Markup};

const FEUILLES: usize = 3;

pub fn page(l: Langue, p: &Plugin) -> String {
    let autre_langue = match l {
        Langue::Fr => Langue::En,
        Langue::En => Langue::Fr,
    };
    let (chemin, autre) = (p.chemin(l), p.chemin(autre_langue));
    let adresse = format!("{SITE}{chemin}");
    let accueil = format!("{SITE}{}", l.t("/", "/en/"));
    let jsonld = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "SoftwareApplication",
                "name": p.nom,
                "description": l.t(p.description.0, p.description.1),
                "url": adresse,
                "inLanguage": l.code(),
                "applicationCategory": "UtilitiesApplication",
                "operatingSystem": "Linux (Omarchy)",
                "license": "https://opensource.org/license/mit",
                "isAccessibleForFree": true,
                "offers": { "@type": "Offer", "price": "0", "priceCurrency": "EUR" },
                "screenshot": format!("{SITE}{}", url(&p.capture())),
                "downloadUrl": p.depot,
                "sameAs": p.depot,
                "dateModified": p.modifie,
                "author": { "@type": "Person", "name": "Arthur Puechberty", "url": l.site("https://portfolio.arthurp.fr") }
            },
            { "@type": "BreadcrumbList", "itemListElement": [
                { "@type": "ListItem", "position": 1, "name": l.t("Plugins Omarchy", "Omarchy plugins"), "item": accueil },
                { "@type": "ListItem", "position": 2, "name": p.nom, "item": adresse }
            ] }
        ]
    });
    gabarit(
        Page {
            langue: l,
            autre: &autre,
            chemin: &chemin,
            titre: l.t(p.titre.0, p.titre.1),
            description: l.t(p.description.0, p.description.1),
            image: p.slug,
            indexable: true,
            jsonld: Some(jsonld),
        },
        html! { (couverture(l, p)) (details(l, p)) (installer(l, p)) (autres(l, p)) },
    )
}

fn couverture(l: Langue, p: &Plugin) -> Markup {
    html! {
        section.sheet.cover.cover-plugin #couverture aria-labelledby="couverture-titre" {
            div.cover-left {
                nav.cover-issue aria-label=(l.t("Fil d'Ariane", "Breadcrumb")) { a.retour href=(l.t("/", "/en/")) { (l.t("← Tous les plugins", "← All plugins")) } span.slash {} span { (l.t(p.categorie.0, p.categorie.1)) } }
                div.cover-title {
                    h1 #couverture-titre { @for mot in p.nom.split(' ') { span { (mot) " " } } }
                    span.turn { (l.t(p.accroche.0, p.accroche.1)) }
                }
                div.cover-desc {
                    span.star aria-hidden="true" { "✳" }
                    div {
                        @for t in p.pourquoi { p { (l.t(t.0, t.1)) } }
                        div.actions {
                            a.bouton href="#installer" { (l.t("Installer ↓", "Install ↓")) }
                            a.bouton.secondaire href=(p.depot) { "GitHub ↗" }
                            @if let Some(f) = p.fiche_marketplace() { a.bouton.secondaire href=(f) { "Marketplace ↗" } }
                        }
                    }
                }
            }
            div.cover-right {
                figure.capture.zoom.large[p.taille.0 > p.taille.1] {
                    img src=(url(&p.capture())) alt=(l.t(p.alt.0, p.alt.1)) width=(p.taille.0) height=(p.taille.1) fetchpriority="high";
                }
            }
        }
    }
}

fn details(l: Langue, p: &Plugin) -> Markup {
    feuille(
        "details",
        "fond-menthe",
        l.t(
            "Chapitre 01 · Ce qu'il sait faire",
            "Chapter 01 · What it does",
        ),
        (2, FEUILLES),
        p.nom,
        html! {
            div.title-row { h2.heading #details-titre { (l.t("En détail", "In detail")) span.point { "." } } }
            div.deux {
                ol.etapes {
                    @for (i, (titre, texte)) in p.points.iter().enumerate() {
                        li { span.n { (format!("{:02}", i + 1)) } div { h3 { (l.t(titre.0, titre.1)) } p { (l.t(texte.0, texte.1)) } } }
                    }
                }
                div.savoir {
                    h3 { (l.t("Bon à savoir", "Good to know")) }
                    ul { @for t in p.bon_a_savoir { li { (l.t(t.0, t.1)) } } }
                }
            }
        },
    )
}

fn installer(l: Langue, p: &Plugin) -> Markup {
    let ensuite = p
        .ensuite
        .replace("ton-compte", l.t("ton-compte", "yourname"));
    feuille(
        "installer",
        "fond-papier",
        l.t("Chapitre 02 · L'installation", "Chapter 02 · Installing"),
        (3, FEUILLES),
        p.nom,
        html! {
            div.title-row { h2.heading #installer-titre { (l.t("Installer", "Install")) span.point { "." } } }
            div.installation {
                (commande(l, &p.installation()))
                p { (l.t(p.apres.0, p.apres.1)) }
                @if !ensuite.is_empty() { (commande(l, &ensuite)) }
                p.note { (l.t("Réglages, raccourcis et dépannage sont dans le ", "Settings, shortcuts and troubleshooting are in the ")) a href={ (p.depot) "#readme" } { (l.t("README sur GitHub", "README on GitHub")) } (l.t(". Un problème, une idée ? ", ". A problem, an idea? ")) a href={ (p.depot) "/issues" } { (l.t("Ouvre un ticket", "Open an issue")) } "." }
                h3 { (l.t("Le retirer", "Remove it")) }
                (commande(l, &format!("omarchy plugin remove {}", p.id)))
            }
        },
    )
}

/// Les autres plugins, en bas de page.
fn autres(l: Langue, p: &Plugin) -> Markup {
    html! {
        nav.sheet.autres aria-labelledby="autres-titre" {
            h2 #autres-titre { (l.t("Les autres plugins", "The other plugins")) }
            ul.contributions {
                @for a in PLUGINS.iter().filter(|a| a.slug != p.slug) {
                    li { a href=(a.chemin(l)) { b { (a.nom) } span { (l.t(a.phrase.0, a.phrase.1)) } em { (l.t(a.categorie.0, a.categorie.1)) " →" } } }
                }
            }
        }
    }
}
