#!/usr/bin/env bash
# Génère les images de partage 1200×630 (assets/og/) avec Chromium et ImageMagick, une par page et par langue.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
racine=$PWD

image() { # nom langue titre accroche capture
  cat > "$tmp/$1-$2.html" <<HTML
<!doctype html><meta charset="utf-8"><style>
@font-face{font-family:G;src:url(file://$racine/assets/fonts/space-grotesk.woff2);font-weight:300 700}
@font-face{font-family:M;src:url(file://$racine/assets/fonts/dm-mono-500.woff2)}
body{margin:0;width:1200px;height:630px;background:#f5f1e7;color:#1e252b;position:relative;overflow:hidden}
body:before{content:"";position:absolute;right:0;top:0;width:240px;height:10px;background:#2447d8}
.k{position:absolute;left:64px;top:56px;font:500 19px M;letter-spacing:.14em}
h1{position:absolute;left:60px;top:125px;width:700px;margin:0;font:700 112px/.86 G;letter-spacing:-.085em;text-transform:uppercase}
h1 b{color:#2447d8}
p{position:absolute;left:64px;bottom:62px;margin:0;font:italic 46px Georgia,serif;letter-spacing:-.04em}
img{position:absolute;right:75px;top:80px;width:350px;border:10px solid #fff;box-shadow:15px 20px 0 #cbd9e2;transform:rotate(4deg)}
</style><div class="k">PLUGINS.ARTHURP.FR</div><h1>$3</h1><p>$4</p><img src="file://$racine/assets/media/$5.webp">
HTML
  chromium --headless=new --user-data-dir="$tmp/profil-$1-$2" --allow-file-access-from-files --window-size=1200,800 \
    --hide-scrollbars --screenshot="$tmp/$1-$2.png" "file://$tmp/$1-$2.html" 2>/dev/null
  magick "$tmp/$1-$2.png" -crop 1200x630+0+0 +repage -strip -interlace Plane -quality 82 "assets/og/$1-$2.jpg"
}

image accueil fr "Mes <b>plugins</b> Omarchy." "tout tient dans la barre." ugreen-nas &
image accueil en "My <b>plugins</b> for Omarchy." "it all fits in the bar." ugreen-nas &
image ugreen-nas fr "UGREEN <b>NAS</b>" "le NAS, d’un coup d’œil." ugreen-nas &
image ugreen-nas en "UGREEN <b>NAS</b>" "the NAS, at a glance." ugreen-nas &
wait
image wireguard-homelab fr "Wire&shy;Guard <b>Homelab</b>" "le chemin de la maison." wireguard-homelab &
image wireguard-homelab en "Wire&shy;Guard <b>Homelab</b>" "the way back home." wireguard-homelab &
image navidrome fr "Navi&shy;drome <b>Player</b>" "ta musique, ton serveur." navidrome &
image navidrome en "Navi&shy;drome <b>Player</b>" "your music, your server." navidrome &
wait
image uptime-kuma fr "Uptime <b>Kuma</b>" "le pouls de tes services." uptime-kuma &
image uptime-kuma en "Uptime <b>Kuma</b>" "your services’ pulse." uptime-kuma &
wait
image touchscreen-toggle fr "Touch&shy;screen <b>Toggle</b>" "bas les pattes." touchscreen-toggle &
image touchscreen-toggle en "Touch&shy;screen <b>Toggle</b>" "hands off." touchscreen-toggle &
wait
