//! Mentions légales, confidentialité et page introuvable (texte commun aux sites d'arthurp.fr, adapté à ce site).

use crate::pages::gabarit::{gabarit, Page};
use crate::Langue;
use maud::{html, Markup};

#[allow(clippy::too_many_arguments)]
fn page(
    l: Langue,
    autre: &str,
    chemin: &str,
    titre: &str,
    description: &str,
    h1: &str,
    indexable: bool,
    corps: Markup,
) -> String {
    gabarit(
        Page {
            langue: l,
            autre,
            chemin,
            titre,
            description,
            image: "accueil",
            indexable,
            jsonld: None,
        },
        html! {
            article.sheet.fond-papier.legal {
                div.section-top { a.kicker.retour href=(l.t("/", "/en/")) { (l.t("← Tous les plugins", "← All plugins")) } span.kicker { (l.t("Informations du site", "About this site")) } }
                h1 { (h1) }
                (corps)
            }
        },
    )
}

pub fn mentions_legales(l: Langue) -> String {
    match l {
        Langue::Fr => page(
            l,
            "/en/legal-notice",
            "/mentions-legales",
            "Mentions légales — Plugins Omarchy d'Arthur Puechberty",
            "Mentions légales de plugins.arthurp.fr : éditeur, hébergement, crédits.",
            "Mentions légales",
            true,
            html! {
                h2 { "Éditeur du site" }
                p { "Arthur Puechberty" br; "Ce site présente les plugins Omarchy d'Arthur Puechberty." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
                h2 { "Hébergement et nom de domaine" }
                p { "Ce site est hébergé sur une infrastructure informatique personnelle (auto-hébergement), administrée par l'éditeur du site en France." }
                p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
                h2 { "Crédits" }
                p { "Omarchy est un projet de ses auteurs respectifs. UGREEN, WireGuard, Navidrome et Uptime Kuma sont des noms ou marques de leurs propriétaires. Ce site et ces plugins sont des projets personnels, sans lien avec eux." }
                h2 { "Propriété intellectuelle" }
                p { "Le code des plugins est publié sous licence MIT. Les textes et images propres à ce site sont réservés, sauf mention contraire." }
                h2 { "Liens externes" }
                p { "Le site propose des liens vers GitHub, vers le marketplace d'Omarchy et vers les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
            },
        ),
        Langue::En => page(
            l,
            "/mentions-legales",
            "/en/legal-notice",
            "Legal notice — Arthur Puechberty's Omarchy plugins",
            "Legal notice for plugins.arthurp.fr: publisher, hosting, credits.",
            "Legal notice",
            true,
            html! {
                h2 { "Publisher" }
                p { "Arthur Puechberty" br; "This site presents the Omarchy plugins published by Arthur Puechberty." br; "Contact: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
                h2 { "Hosting and domain name" }
                p { "This site is hosted on personal infrastructure (self-hosted), run by the publisher in France." }
                p { "The domain name " strong { "arthurp.fr" } " is registered with " strong { "OVHcloud" } " as registrar. OVHcloud does not host the pages of this site." }
                h2 { "Credits" }
                p { "Omarchy belongs to its respective authors. UGREEN, WireGuard, Navidrome and Uptime Kuma are names or trademarks of their owners. This site and these plugins are personal projects, not affiliated with them." }
                h2 { "Intellectual property" }
                p { "The plugins' code is released under the MIT licence. The texts and images of this site are reserved, unless stated otherwise." }
                h2 { "External links" }
                p { "This site links to GitHub, to the Omarchy marketplace and to the other arthurp.fr sites. Their content and privacy practices are their publishers' responsibility." }
            },
        ),
    }
}

pub fn confidentialite(l: Langue) -> String {
    match l {
        Langue::Fr => page(
            l,
            "/en/privacy",
            "/confidentialite",
            "Confidentialité — Plugins Omarchy d'Arthur Puechberty",
            "Confidentialité sur plugins.arthurp.fr : aucun cookie, mesure d'audience anonyme.",
            "Confidentialité",
            true,
            html! {
                h2 { "Cookies et publicité" }
                p { "Ce site ne dépose aucun cookie, ne contient aucune publicité, ne propose aucun formulaire et ne crée aucun compte." }
                h2 { "Mesure d'audience" }
                p { "Les visites sont comptées avec Umami, un outil libre hébergé sur mon propre serveur : sans cookie, sans publicité ni revente, et sans conserver votre adresse IP (elle sert seulement à déduire le pays, puis n'est pas enregistrée). Les statistiques sont anonymes et agrégées : pages vues, pays, navigateur, système, taille d'écran et site d'origine, ainsi que les clics sur les liens (seulement le domaine visé) et les envois de formulaire (sans leur contenu)." }
                h2 { "Choix de langue" }
                p { "Si vous fermez le bandeau qui propose la version anglaise, ce choix est enregistré dans votre navigateur (stockage local) pour ne plus l'afficher. Il n'est jamais envoyé au serveur." }
                h2 { "Journaux techniques" }
                p { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour assurer la sécurité et le bon fonctionnement du site. Ils ne sont ni revendus ni exploités à d'autres fins." }
                h2 { "Polices et images" }
                p { "Tout est servi depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
                h2 { "Contact" }
                p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
            },
        ),
        Langue::En => page(
            l,
            "/confidentialite",
            "/en/privacy",
            "Privacy — Arthur Puechberty's Omarchy plugins",
            "Privacy on plugins.arthurp.fr: no cookies, anonymous audience measurement.",
            "Privacy",
            true,
            html! {
                h2 { "Cookies and ads" }
                p { "This site sets no cookies, shows no ads, has no forms and creates no accounts." }
                h2 { "Audience measurement" }
                p { "Visits are counted with Umami, an open-source tool hosted on my own server: no cookies, no advertising or resale, and your IP address is not stored (it is only used to work out the country, then discarded). Statistics are anonymous and aggregated: pages viewed, country, browser, operating system, screen size and referring site, plus clicks on links (only the destination domain) and form submissions (without their content)." }
                h2 { "Language choice" }
                p { "If you close the banner suggesting the French version, this choice is stored in your browser (local storage) so it is not shown again. It is never sent to the server." }
                h2 { "Technical logs" }
                p { "Like any web server, the reverse proxy may briefly keep technical logs (IP address, date, requested page) for security and to keep the site running. They are neither sold nor used for anything else." }
                h2 { "Fonts and images" }
                p { "Everything is served from this site: no request is made to Google Fonts or any other third party." }
                h2 { "Contact" }
                p { "Any question: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
            },
        ),
    }
}

pub fn introuvable(l: Langue) -> String {
    page(
        l,
        l.t("/en/", "/"),
        l.t("/", "/en/"),
        l.t(
            "Page introuvable — Plugins Omarchy",
            "Page not found — Omarchy plugins",
        ),
        l.t("Cette page n'existe pas.", "This page does not exist."),
        l.t("Page introuvable", "Page not found"),
        false,
        html! {
            p { (l.t("Cette page n'existe pas. ", "This page does not exist. ")) a href=(l.t("/", "/en/")) { (l.t("Voir tous les plugins", "See all plugins")) } }
        },
    )
}
