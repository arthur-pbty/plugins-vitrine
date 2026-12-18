//! L'accueil : la couverture, le catalogue, l'installation et les contributions.

use crate::assets::url;
use crate::pages::gabarit::{commande, feuille, gabarit, Page, GITHUB, SITE};
use crate::plugins::PLUGINS;
use crate::Langue;
use maud::{html, Markup, PreEscaped};

const FEUILLES: usize = 4;

const DESCRIPTION_FR: &str = "Les plugins Omarchy d'Arthur Puechberty : NAS UGREEN, VPN WireGuard, lecteur Navidrome, Uptime Kuma et écran tactile, dans la barre. Libres et gratuits.";
const DESCRIPTION_EN: &str = "Omarchy plugins by Arthur Puechberty: UGREEN NAS, WireGuard VPN, Navidrome player, Uptime Kuma and touchscreen, right in the bar. Free, open source.";

pub fn page(l: Langue) -> String {
    let (chemin, autre) = (l.t("/", "/en/"), l.t("/en/", "/"));
    let auteur = serde_json::json!({ "@type": "Person", "name": "Arthur Puechberty", "url": l.site("https://portfolio.arthurp.fr") });
    let jsonld = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            { "@type": "WebSite", "name": l.t("Les plugins Omarchy d'Arthur Puechberty", "Arthur Puechberty's Omarchy plugins"), "url": format!("{SITE}{chemin}"), "inLanguage": l.code(), "author": auteur },
            { "@type": "CollectionPage", "name": l.t("Mes plugins Omarchy", "My Omarchy plugins"), "description": l.t(DESCRIPTION_FR, DESCRIPTION_EN), "url": format!("{SITE}{chemin}"), "inLanguage": l.code(),
              "mainEntity": { "@type": "ItemList", "numberOfItems": PLUGINS.len(), "itemListElement": PLUGINS.iter().enumerate().map(|(i, p)| serde_json::json!({
                  "@type": "ListItem", "position": i + 1, "name": p.nom, "url": format!("{SITE}{}", p.chemin(l)) })).collect::<Vec<_>>() } }
        ]
    });
    gabarit(
        Page {
            langue: l,
            autre,
            chemin,
            titre: l.t(
                "Plugins Omarchy : NAS, WireGuard, Navidrome — Arthur Puechberty",
                "Omarchy plugins: NAS, WireGuard, Navidrome — Arthur Puechberty",
            ),
            description: l.t(DESCRIPTION_FR, DESCRIPTION_EN),
            image: "accueil",
            indexable: true,
            jsonld: Some(jsonld),
        },
        html! { (couverture(l)) (catalogue(l)) (installer(l)) (contributions(l)) },
    )
}

fn couverture(l: Langue) -> Markup {
    let [nas, wg, musique, ..] = &PLUGINS;
    html! {
        section.sheet.cover #couverture aria-labelledby="couverture-titre" {
            div.cover-left {
                div.cover-issue { span { "Omarchy" } span.slash {} span { "Linux" } span.slash {} span { (l.t("Logiciel libre", "Open source")) } }
                div.cover-title {
                    h1 #couverture-titre aria-label=(l.t("Mes plugins Omarchy.", "My Omarchy plugins.")) {
                        span aria-hidden="true" { (l.t("Mes", "My")) }
                        span aria-hidden="true" { "plugins" }
                        span.petit aria-hidden="true" { "Omarchy." }
                    }
                    span.turn { (l.t("tout tient dans la barre.", "it all fits in the bar.")) }
                }
                div.cover-desc {
                    span.star aria-hidden="true" { "✳" }
                    div {
                        p { (PreEscaped(l.t(
                            "Mon NAS, mon VPN, ma musique, mes services : <b>ce que j'utilise tous les jours, à un clic</b>. J'ai écrit ces plugins pour mon propre bureau Omarchy, puis je les ai nettoyés pour que n'importe qui puisse s'en servir.",
                            "My NAS, my VPN, my music, my services: <b>the things I use every day, one click away</b>. I wrote these plugins for my own Omarchy desktop, then cleaned them up so anyone can use them.",
                        ))) }
                        div.actions {
                            a.bouton href="#plugins" { (l.t("Voir les plugins ↓", "See the plugins ↓")) }
                            a.bouton.secondaire href=(GITHUB) { "GitHub ↗" }
                        }
                    }
                }
            }
            div.cover-right.eventail aria-hidden="true" {
                @for p in [musique, nas, wg] {
                    img src=(url(&p.capture())) alt="" width=(p.taille.0) height=(p.taille.1);
                }
                div.pastille { b { (PLUGINS.len()) } (l.t("plugins", "plugins")) br; (l.t("gratuits", "for free")) }
            }
        }
    }
}

fn catalogue(l: Langue) -> Markup {
    feuille(
        "plugins",
        "fond-menthe",
        l.t("Chapitre 01 · Le catalogue", "Chapter 01 · The catalogue"),
        (2, FEUILLES),
        l.t("le catalogue", "the catalogue"),
        html! {
            div.title-row {
                h2.heading #plugins-titre { (l.t("Au menu", "On the bar")) span.point { "." } }
                p { (l.t("Chacun règle un seul problème, que j'avais vraiment.", "Each one solves a single problem, one I really had.")) }
            }
            ul.catalogue {
                @for (i, p) in PLUGINS.iter().enumerate() {
                    li.fiche {
                        div.fiche-image.entiere[p.taille.0 > p.taille.1] {
                            img src=(url(&p.capture())) alt=(l.t(p.alt.0, p.alt.1)) width=(p.taille.0) height=(p.taille.1) loading="lazy" decoding="async";
                        }
                        div.fiche-texte {
                            span.fiche-categorie { (format!("{:02} / ", i + 1)) (l.t(p.categorie.0, p.categorie.1)) }
                            h3 { a href=(p.chemin(l)) { (p.nom) } }
                            p { (l.t(p.phrase.0, p.phrase.1)) }
                            span.fiche-suite aria-hidden="true" { (l.t("Découvrir →", "Discover →")) }
                        }
                    }
                }
            }
        },
    )
}

fn installer(l: Langue) -> Markup {
    let communs = [
        (
            l.t("Aux couleurs du thème", "Themed"),
            l.t(
                "Ils suivent le thème d'Omarchy et changent avec lui.",
                "They follow your Omarchy theme and change with it.",
            ),
        ),
        (
            l.t("Français et anglais", "English and French"),
            l.t(
                "Dans la langue du système, sans réglage.",
                "In your system's language, nothing to set.",
            ),
        ),
        (
            l.t("Sans root", "No root"),
            l.t(
                "Aucun ne demande les droits administrateur sur ton ordinateur.",
                "None of them asks for administrator rights on your computer.",
            ),
        ),
        (
            l.t("Licence MIT", "MIT licence"),
            l.t(
                "Le code est sur GitHub : lis-le, modifie-le, reprends-le.",
                "The code is on GitHub: read it, change it, reuse it.",
            ),
        ),
    ];
    feuille(
        "installer",
        "fond-papier",
        l.t("Chapitre 02 · L'installation", "Chapter 02 · Installing"),
        (3, FEUILLES),
        l.t("l'installation", "installing"),
        html! {
            div.title-row {
                h2.heading #installer-titre { (l.t("Une ligne", "One line")) span.point { "." } }
                p { (l.t("Une commande dans le terminal, et l'icône apparaît dans la barre.", "One command in the terminal, and the icon shows up in the bar.")) }
            }
            ul.commandes {
                @for p in &PLUGINS { li { h3 { a href=(p.chemin(l)) { (p.nom) } } (commande(l, &p.installation())) } }
            }
            p.note { (l.t("Ou depuis le ", "Or from the ")) a href="https://plugins.omarchy.org" { (l.t("marketplace d'Omarchy", "Omarchy marketplace")) } (l.t(", où quatre sont validés. Uptime Kuma Control est en cours d'examen.", ", where four are approved. Uptime Kuma Control is under review.")) }
            dl.faits.communs { @for (t, d) in communs { div { dt { (t) } dd { (d) } } } }
        },
    )
}

fn contributions(l: Langue) -> Markup {
    let liste = [
        ("Omaplug", "https://github.com/fross100/omaplug/pull/56", l.t("Intégré", "Merged"),
         l.t("Le gestionnaire de plugins affiche l'icône propre à chaque plugin.", "The plugin manager shows each plugin's own icon.")),
        ("Omaprox", "https://github.com/AndresSM415/omaprox/pull/10", l.t("Intégré", "Merged"),
         l.t("Le tableau de bord Proxmox fonctionne aussi sur un système qui n'est pas en anglais.", "The Proxmox dashboard also works on a system that isn't in English.")),
        ("Omaprox", "https://github.com/AndresSM415/omaprox/pull/11", l.t("Proposé", "Proposed"),
         l.t("Démarrer, arrêter et redémarrer les machines depuis la barre.", "Start, stop and reboot guests from the bar.")),
        ("OmaConnect", "https://github.com/jitendradara12/omaconnect/pull/35", l.t("Intégré", "Merged"),
         l.t("Compatibilité avec Qt 6.12. La même correction est proposée à une vingtaine de plugins.", "Qt 6.12 compatibility. The same fix is proposed to about twenty plugins.")),
    ];
    feuille(
        "contributions",
        "fond-brume",
        l.t(
            "Chapitre 03 · Chez les autres",
            "Chapter 03 · Other people's plugins",
        ),
        (4, FEUILLES),
        l.t("les contributions", "contributions"),
        html! {
            div.title-row {
                h2.heading #contributions-titre { (l.t("Coups", "Helping")) br; (l.t("de main", "hands")) span.point { "." } }
                p { (l.t("J'utilise aussi les plugins des autres. Quand quelque chose coince, j'essaie de le réparer à la source.", "I use other people's plugins too. When something breaks, I try to fix it at the source.")) }
            }
            ul.contributions {
                @for (nom, lien, etat, texte) in liste {
                    li { a href=(lien) { b { (nom) } span { (texte) } em { (etat) " ↗" } } }
                }
            }
        },
    )
}
