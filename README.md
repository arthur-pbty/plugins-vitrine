# plugins-vitrine

The showcase site of my [Omarchy](https://omarchy.org) plugins: what each one does, how to install it, and my contributions to other people's plugins.

Live at **https://plugins.arthurp.fr** (French) and **https://plugins.arthurp.fr/en/** (English).

![My plugins for Omarchy](assets/og/accueil-en.jpg)

## The plugins

| Plugin | What it does | Code |
| --- | --- | --- |
| [UGREEN NAS](https://plugins.arthurp.fr/en/ugreen-nas) | Volumes, RAID, disks, Docker and power, over SSH | [omarchy-ugreen-nas](https://github.com/arthur-pbty/omarchy-ugreen-nas) |
| [WireGuard Homelab](https://plugins.arthurp.fr/en/wireguard-homelab) | A home VPN that connects and recovers on its own | [omarchy-wireguard-homelab](https://github.com/arthur-pbty/omarchy-wireguard-homelab) |
| [Navidrome Player](https://plugins.arthurp.fr/en/navidrome) | Navidrome / Subsonic player | [omarchy-navidrome](https://github.com/arthur-pbty/omarchy-navidrome) |
| [Uptime Kuma Control](https://plugins.arthurp.fr/en/uptime-kuma) | Live status, grouped alerts, pause and maintenance | [omarchy-uptime-kuma](https://github.com/arthur-pbty/omarchy-uptime-kuma) |
| [Touchscreen Toggle](https://plugins.arthurp.fr/en/touchscreen-toggle) | Turn the touchscreen on and off | [omarchy-touchscreen-toggle](https://github.com/arthur-pbty/omarchy-touchscreen-toggle) |

## What's inside

- One Rust binary ([axum](https://github.com/tokio-rs/axum) + [maud](https://maud.lambda.xyz/)): pages, CSS, fonts and images are embedded at compile time.
- Same look as the rest of [arthurp.fr](https://portfolio.arthurp.fr), in French and English (`hreflang` links, language hint).
- Structured data, a sitemap and a share image for each plugin and language.
- Strict security headers, no cookies, no analytics, no third-party requests.

```
src/
  plugins.rs        the plugins: every text, in both languages
  lib.rs            routes, security headers, sitemap
  assets.rs         embedded files, cache busting
  pages/            home, plugin page, legal pages, shared layout
assets/             css, js, fonts, screenshots (media), share images (og)
scripts/            share image generator
tests/site.rs       pages, SEO, links, sitemap, headers
```

## Add a plugin

1. Add an entry to `src/plugins.rs` (and update the array length).
2. Put its screenshot in `assets/media/<slug>.webp`.
3. Add its two lines to `scripts/images-partage.sh` and run it (needs Chromium and ImageMagick).

The home page, the sitemap and the links between plugins follow.

## Run it

```sh
cargo run                 # http://127.0.0.1:8080
cargo test
docker compose up -d      # container on port 8091
```

`BIND_ADDR` sets the listening address (default `127.0.0.1:8080`).

## Credits

A personal project, not affiliated with Omarchy, UGREEN, WireGuard, Navidrome or Uptime Kuma.
