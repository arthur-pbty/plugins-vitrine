//! Les plugins présentés. En ajouter un : une entrée ici, sa capture dans assets/media/<slug>.webp
//! et ses deux images de partage (scripts/images-partage.sh).

use crate::Langue;

/// Un texte en français et en anglais.
pub type Texte = (&'static str, &'static str);

pub struct Plugin {
    /// Adresse de la page (`/<slug>` et `/en/<slug>`) et nom des fichiers.
    pub slug: &'static str,
    /// Identifiant Omarchy.
    pub id: &'static str,
    pub nom: &'static str,
    pub depot: &'static str,
    /// Validé et listé sur plugins.omarchy.org.
    pub marketplace: bool,
    pub categorie: Texte,
    /// Titre de l'onglet.
    pub titre: Texte,
    /// Description pour les moteurs de recherche (160 caractères au plus).
    pub description: Texte,
    /// Une phrase, sur la carte de l'accueil.
    pub phrase: Texte,
    /// Le sous-titre manuscrit.
    pub accroche: Texte,
    pub pourquoi: &'static [Texte],
    /// (titre, texte)
    pub points: &'static [(Texte, Texte)],
    pub bon_a_savoir: &'static [Texte],
    /// Commandes à taper après l'installation (vide : rien à faire).
    pub ensuite: &'static str,
    pub apres: Texte,
    /// Capture : texte alternatif, largeur et hauteur.
    pub alt: Texte,
    pub taille: (u32, u32),
    pub modifie: &'static str,
}

impl Plugin {
    pub fn chemin(&self, l: Langue) -> String {
        format!("{}/{}", l.prefixe(), self.slug)
    }
    pub fn installation(&self) -> String {
        format!("omarchy plugin add {} --enable", self.depot)
    }
    pub fn fiche_marketplace(&self) -> Option<String> {
        self.marketplace
            .then(|| format!("https://plugins.omarchy.org/plugin.html?id={}", self.id))
    }
    pub fn capture(&self) -> String {
        format!("media/{}.webp", self.slug)
    }
}

pub static PLUGINS: [Plugin; 5] = [
    Plugin {
        slug: "ugreen-nas",
        id: "arthur-pbty.ugreen-nas",
        nom: "UGREEN NAS",
        depot: "https://github.com/arthur-pbty/omarchy-ugreen-nas",
        marketplace: true,
        categorie: ("Système", "System"),
        titre: (
            "UGREEN NAS pour Omarchy : RAID, disques et Docker dans la barre",
            "UGREEN NAS for Omarchy: RAID, disks and Docker in the bar",
        ),
        description: (
            "Plugin Omarchy pour surveiller un NAS UGREEN depuis la barre : volumes, RAID, SMART, températures, conteneurs Docker et redémarrage, par SSH.",
            "Omarchy plugin to watch a UGREEN NAS from the bar: volumes, RAID, SMART, temperatures, Docker containers and power actions, over SSH.",
        ),
        phrase: (
            "Volumes, RAID, disques, conteneurs Docker et alimentation du NAS, par SSH.",
            "Volumes, RAID, disks, Docker containers and power for your NAS, over SSH.",
        ),
        accroche: ("le NAS, d'un coup d'œil.", "the NAS, at a glance."),
        pourquoi: &[
            (
                "L'espace utilisé reste affiché dans la barre. Un clic ouvre le reste : processeur, mémoire, réseau, grappes RAID, état de chaque disque, conteneurs et dossiers partagés.",
                "Used space stays visible in the bar. One click opens the rest: CPU, memory, network, RAID arrays, the state of each disk, containers and shared folders.",
            ),
            (
                "Rien à installer sur le NAS pour commencer : le plugin envoie un petit script de lecture par SSH, avec ta clé, et ne stocke aucun mot de passe.",
                "Nothing to install on the NAS to get started: the plugin sends a small read-only script over SSH, with your key, and never stores a password.",
            ),
        ],
        points: &[
            (("Alertes", "Alerts"), ("Une notification si le RAID se dégrade, si un disque chauffe ou échoue au test SMART, si le volume se remplit ou si le NAS ne répond plus.", "A notification when the RAID degrades, a disk runs hot or fails SMART, the volume fills up or the NAS stops answering.")),
            (("Docker", "Docker"), ("Les conteneurs avec leur état : démarrer, arrêter, redémarrer.", "Containers and their state: start, stop, restart.")),
            (("Alimentation", "Power"), ("Redémarrer ou éteindre, avec un second clic pour confirmer, et réveil par le réseau (Wake-on-LAN).", "Reboot or shut down, with a second click to confirm, and Wake-on-LAN.")),
            (("Dossiers partagés", "Shared folders"), ("Ouvrir un terminal SSH dans le dossier ou copier son adresse smb://.", "Open an SSH terminal in the folder or copy its smb:// address.")),
        ],
        bon_a_savoir: &[
            ("SMART, Docker et les boutons d'alimentation demandent un petit script facultatif à installer sur le NAS. Il n'accepte qu'une liste fixe de commandes.", "SMART, Docker and the power buttons need a small optional script on the NAS. It only accepts a fixed list of commands."),
            ("Conçu pour UGOS Pro. Il ne lit que des interfaces Linux standard, donc la plupart des NAS sous Linux devraient convenir aussi.", "Built for UGOS Pro. It only reads standard Linux interfaces, so most Linux NAS boxes should work too."),
            ("Projet personnel, sans lien avec UGREEN.", "A personal project, not affiliated with UGREEN."),
        ],
        ensuite: "omarchy bar set arthur-pbty.ugreen-nas host 192.168.1.20\nomarchy bar set arthur-pbty.ugreen-nas user ton-compte\nssh-copy-id ton-compte@192.168.1.20",
        apres: ("Indique ensuite l'adresse du NAS et ton compte, puis copie ta clé SSH (SSH doit être activé dans UGOS) :", "Then set the NAS address and your account, and copy your SSH key (SSH must be on in UGOS):"),
        alt: ("La carte UGREEN NAS : processeur, mémoire, volume, RAID, disques, conteneurs et actions", "The UGREEN NAS card, in French: CPU, memory, volume, RAID, disks, containers and actions"),
        taille: (412, 660),
        modifie: "2026-12-18",
    },
    Plugin {
        slug: "wireguard-homelab",
        id: "arthur-pbty.wireguard",
        nom: "WireGuard Homelab",
        depot: "https://github.com/arthur-pbty/omarchy-wireguard-homelab",
        marketplace: true,
        categorie: ("Réseau", "Network"),
        titre: (
            "WireGuard Homelab pour Omarchy : le VPN de la maison dans la barre",
            "WireGuard Homelab for Omarchy: your home VPN in the bar",
        ),
        description: (
            "Plugin WireGuard pour Omarchy : connexion automatique une fois le Wi-Fi prêt, test du homelab, relance d'un tunnel mort, import de .conf. Sans root.",
            "WireGuard plugin for Omarchy: connects once Wi-Fi is up, checks your homelab answers, restarts a dead tunnel, imports .conf files. No root.",
        ),
        phrase: (
            "Le tunnel vers la maison, connecté tout seul et relancé quand il meurt.",
            "The tunnel home, connected on its own and restarted when it dies.",
        ),
        accroche: ("le chemin de la maison.", "the way back home."),
        pourquoi: &[
            (
                "Un tunnel WireGuard peut s'afficher « connecté » alors que plus rien ne passe : l'adresse du serveur n'est résolue qu'au démarrage. Après un changement d'IP à la maison, il reste collé à l'ancienne.",
                "A WireGuard tunnel can look “connected” while nothing gets through: the server address is only resolved at start-up. After your home IP changes, it stays stuck on the old one.",
            ),
            (
                "Ce plugin vérifie que le homelab répond vraiment, et relance le tunnel quand ce n'est plus le cas. Le bouclier de la barre dit la vérité.",
                "This plugin checks that the homelab really answers, and restarts the tunnel when it doesn't. The shield in the bar tells the truth.",
            ),
        ],
        points: &[
            (("Connexion automatique", "Auto-connect"), ("Dès que le Wi-Fi ou l'Ethernet est là, jamais avant. Si tu coupes toi-même le tunnel, il reste coupé.", "As soon as Wi-Fi or Ethernet is up, never before. If you disconnect it yourself, it stays off.")),
            (("Relance du tunnel", "Tunnel recovery"), ("Après 90 secondes sans réponse (réglable), avec des essais de plus en plus espacés.", "After 90 seconds without an answer (configurable), with retries spaced further and further apart.")),
            (("Débit en direct", "Live traffic"), ("Un graphique des cinq dernières minutes, la latence, l'adresse et les réseaux routés.", "A graph of the last five minutes, latency, address and routed networks.")),
            (("Import de .conf", ".conf import"), ("Les fichiers trouvés dans Téléchargements s'importent en un clic.", "Files found in Downloads are imported in one click.")),
        ],
        bon_a_savoir: &[
            ("Tout passe par NetworkManager : ni root, ni démon, ni wg-quick.", "Everything goes through NetworkManager: no root, no daemon, no wg-quick."),
            ("L'import désactive la connexion automatique de NetworkManager. Lancée avant le Wi-Fi, elle peut couper toute résolution DNS ; c'est le plugin qui s'en charge, au bon moment.", "Importing turns off NetworkManager's own autoconnect. Started before Wi-Fi, it can break all DNS lookups; the plugin handles it instead, at the right time."),
        ],
        ensuite: "",
        apres: ("Dépose ton fichier .conf dans Téléchargements, ouvre la carte depuis la barre et clique sur Importer.", "Drop your .conf file in Downloads, open the card from the bar and click Import."),
        alt: ("La carte WireGuard Homelab : latence, adresse, serveur, réseaux, graphique du débit et autres profils", "The WireGuard Homelab card: ping, address, server, networks, traffic graph and other profiles"),
        taille: (338, 482),
        modifie: "2026-12-18",
    },
    Plugin {
        slug: "navidrome",
        id: "arthur-pbty.navidrome",
        nom: "Navidrome Player",
        depot: "https://github.com/arthur-pbty/omarchy-navidrome",
        marketplace: true,
        categorie: ("Musique", "Music"),
        titre: (
            "Navidrome Player pour Omarchy : ta musique dans la barre",
            "Navidrome Player for Omarchy: your music in the bar",
        ),
        description: (
            "Lecteur Navidrome et Subsonic pour la barre d'Omarchy : recherche, albums, playlists, favoris, radio, scrobbling et touches multimédias.",
            "Navidrome and Subsonic player for the Omarchy bar: search, albums, playlists, favourites, radio, scrobbling and media keys.",
        ),
        phrase: (
            "Toute ta bibliothèque Navidrome ou Subsonic, sans ouvrir de navigateur.",
            "Your whole Navidrome or Subsonic library, without opening a browser.",
        ),
        accroche: ("ta musique, ton serveur.", "your music, your server."),
        pourquoi: &[
            (
                "Le titre en cours s'affiche dans la barre. Un clic ouvre le lecteur et toute la bibliothèque ; clic droit pour la pause, clic du milieu pour la suite, molette pour le volume.",
                "The current song shows in the bar. One click opens the player and the whole library; right click to pause, middle click to skip, scroll for volume.",
            ),
            (
                "Il est construit pour ne jamais figer la barre ni perdre un clic : un seul petit processus fait le travail, et une commande envoyée pendant une autre attend son tour.",
                "It is built to never freeze the bar and never lose a click: one small process does the work, and a command sent during another one waits its turn.",
            ),
        ],
        points: &[
            (("Bibliothèque", "Library"), ("Albums, artistes, playlists, favoris, file d'attente, et une recherche au fil de la frappe.", "Albums, artists, playlists, favourites, queue, and search as you type.")),
            (("Mélange et radio", "Shuffle and radio"), ("Un mix au hasard de toute la bibliothèque, ou une radio à partir d'un titre ou d'un artiste.", "A random mix of the whole library, or a radio from a song or an artist.")),
            (("Scrobbling", "Scrobbling"), ("Navidrome reçoit les écoutes, donc ses statistiques, Last.fm et ListenBrainz suivent.", "Navidrome gets your plays, so its stats, Last.fm and ListenBrainz keep up.")),
            (("Au clavier", "Keyboard driven"), ("Tout se pilote sans souris, et les touches multimédias marchent grâce à mpv.", "Everything works without a mouse, and media keys work through mpv.")),
        ],
        bon_a_savoir: &[
            ("Compatible avec les serveurs à l'API Subsonic : Navidrome, Gonic, Airsonic, Ampache…", "Works with Subsonic-API servers: Navidrome, Gonic, Airsonic, Ampache…"),
            ("Le mot de passe reste dans le trousseau du bureau, jamais dans un fichier.", "The password stays in your desktop keyring, never in a file."),
            ("La lecture continue quand la barre redémarre, et la file d'attente est retrouvée après un redémarrage.", "Playback continues when the bar restarts, and the queue is still there after a reboot."),
            ("Les touches multimédias demandent le paquet mpv-mpris.", "Media keys need the mpv-mpris package."),
        ],
        ensuite: "",
        apres: ("Clique sur la note de musique dans la barre et connecte-toi avec l'adresse de ton serveur.", "Click the music note in the bar and sign in with your server address."),
        alt: ("Le lecteur Navidrome : titre en cours, commandes, recherche et derniers albums", "The Navidrome player: current song, controls, search and latest albums"),
        taille: (390, 536),
        modifie: "2026-12-18",
    },
    Plugin {
        slug: "uptime-kuma",
        id: "arthur-pbty.uptime-kuma",
        nom: "Uptime Kuma Control",
        depot: "https://github.com/arthur-pbty/omarchy-uptime-kuma",
        marketplace: false,
        categorie: ("Surveillance", "Monitoring"),
        titre: (
            "Uptime Kuma pour Omarchy : tes services dans la barre",
            "Uptime Kuma for Omarchy: your services in the bar",
        ),
        description: (
            "Plugin Uptime Kuma pour la barre d'Omarchy : état en direct, alertes regroupées, pannes connues ignorées, pause, maintenance et temps de réponse.",
            "Uptime Kuma plugin for the Omarchy bar: live status, grouped alerts, known outages ignored, pause, maintenance and response times.",
        ),
        phrase: (
            "L'état de tous tes services en direct, et une alerte seulement quand il le faut.",
            "The live state of all your services, and an alert only when it matters.",
        ),
        accroche: ("le pouls de tes services.", "your services' pulse."),
        pourquoi: &[
            (
                "Un petit cœur dans la barre, avec le nombre de services qui répondent. Il ne passe au rouge que si quelque chose demande ton attention.",
                "A small heart in the bar, with how many services answer. It only turns red when something needs your attention.",
            ),
            (
                "Un service éteint exprès ne doit pas laisser la barre en alerte pendant des jours. Un clic l'ignore, et il revient tout seul dans le décompte dès qu'il répond à nouveau.",
                "A service that is off on purpose should not keep the bar alarmed for days. One click ignores it, and it counts again by itself as soon as it answers.",
            ),
        ],
        points: &[
            (("Alertes regroupées", "Grouped alerts"), ("Si dix services tombent ensemble, une seule notification. Puis une autre au retour, avec la durée de la panne.", "If ten services go down together, you get a single notification. Then another when they are back, with how long it lasted.")),
            (("Fiche détaillée", "Details"), ("Temps de réponse sur 24 heures ou 30 jours, disponibilité, certificat et dernières pannes avec leur erreur.", "Response time over 24 hours or 30 days, uptime, certificate and past outages with their error.")),
            (("Actions", "Actions"), ("Ouvrir le service, le mettre en pause ou en maintenance pour une heure, avec un second clic pour confirmer.", "Open the service, pause it or put it in maintenance for an hour, with a second click to confirm.")),
            (("Rangé comme chez toi", "Sorted your way"), ("Par groupes ou étiquettes d'Uptime Kuma, sinon par type, avec une recherche au clavier.", "By your Uptime Kuma groups or tags, else by kind, with keyboard search.")),
        ],
        bon_a_savoir: &[
            ("Prévu pour Uptime Kuma 2. La double authentification est acceptée.", "Made for Uptime Kuma 2. Two-factor authentication works."),
            ("Le mot de passe n'est jamais enregistré : seul le jeton de session reste dans le trousseau du bureau.", "The password is never stored: only the session token stays in your desktop keyring."),
            ("Ignorer une panne ne vaut que sur cet ordinateur. Pour faire taire aussi Uptime Kuma, utilise la maintenance.", "Ignoring an outage only applies to this computer. To silence Uptime Kuma too, use a maintenance."),
            ("Projet personnel, sans lien avec Uptime Kuma.", "A personal project, not affiliated with Uptime Kuma."),
        ],
        ensuite: "",
        apres: ("Clique sur le cœur dans la barre et connecte-toi avec l'adresse de ton Uptime Kuma.", "Click the heart in the bar and sign in with your Uptime Kuma address."),
        alt: ("Le plugin Uptime Kuma, en anglais : pannes, sondes par groupe, puis la fiche d'un service avec ses temps de réponse", "The Uptime Kuma plugin: outages, monitors by group, then the details of a service with its response times"),
        taille: (525, 912),
        modifie: "2026-12-19",
    },
    Plugin {
        slug: "touchscreen-toggle",
        id: "arthur-pbty.touchscreen-toggle",
        nom: "Touchscreen Toggle",
        depot: "https://github.com/arthur-pbty/omarchy-touchscreen-toggle",
        marketplace: true,
        categorie: ("Matériel", "Hardware"),
        titre: (
            "Touchscreen Toggle : couper l'écran tactile sous Omarchy",
            "Touchscreen Toggle: turn the touchscreen off on Omarchy",
        ),
        description: (
            "Un bouton dans la barre d'Omarchy pour activer ou couper l'écran tactile. L'icône suit l'état réel et le choix survit au redémarrage.",
            "A button in the Omarchy bar to turn the touchscreen on or off. The icon follows the real state and your choice survives a restart.",
        ),
        phrase: (
            "Un bouton pour activer ou couper l'écran tactile. Rien de plus.",
            "One button to turn the touchscreen on or off. Nothing more.",
        ),
        accroche: ("bas les pattes.", "hands off."),
        pourquoi: &[
            (
                "Pour nettoyer l'écran, montrer quelque chose du doigt ou dessiner au stylet sans que la paume s'en mêle : un clic, et l'écran tactile ne répond plus.",
                "To clean the screen, point at something or draw with a pen without your palm getting in the way: one click, and the touchscreen stops responding.",
            ),
            (
                "C'est mon plus petit plugin, et il se contente d'appeler la commande d'Omarchy prévue pour ça.",
                "It is my smallest plugin, and it simply calls the Omarchy command made for this.",
            ),
        ],
        points: &[
            (("Toujours juste", "Always right"), ("L'icône reste exacte même si tu passes par le menu d'Omarchy ou un raccourci.", "The icon stays right even when you use the Omarchy menu or a keybinding.")),
            (("Mémorisé", "Remembered"), ("Ton choix survit au rechargement de la barre et au redémarrage.", "Your choice survives a bar reload and a restart.")),
        ],
        bon_a_savoir: &[
            ("Une fois l'écran tactile coupé, le doigt ne peut plus le rallumer : utilise le pavé tactile, une souris ou un stylet.", "Once the touchscreen is off, a finger can't turn it back on: use the touchpad, a mouse or a pen."),
            ("Au clavier : omarchy device touchscreen on.", "From the keyboard: omarchy device touchscreen on."),
        ],
        ensuite: "",
        apres: ("C'est tout : le bouton est dans la barre.", "That's it: the button is in the bar."),
        alt: ("Les deux icônes du plugin : écran tactile activé, et désactivé", "The plugin's two icons: touchscreen on, and off"),
        taille: (800, 600),
        modifie: "2026-12-15",
    },
];

pub fn trouver(slug: &str) -> Option<&'static Plugin> {
    PLUGINS.iter().find(|p| p.slug == slug)
}
