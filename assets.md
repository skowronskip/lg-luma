# Luma assets and references

- `assets/mark.svg`, `assets/app-icon.svg`, and the Midnight SVG wallpaper:
  original Luma artwork, MIT. webOS supplies the app icon panel using `iconColor`.
- Inter variable font (Latin, Latin Extended-A, Vietnamese + Cyrillic subset, `opsz` pinned at 14): Rasmus Andersson, SIL Open Font License 1.1, `assets/fonts/ofl.txt`.
- Noto Sans SC: copyright 2014–2021 Adobe, SIL OFL 1.1. Source/license in `assets/fonts/`;
  `tools/font-assets.mjs` pins the Google Fonts revision and checksums. Generated regular/medium
  subsets are renamed Luma CJK and retain copyright/license tables.
- Noto Sans KR: copyright 2014–2021 Adobe, SIL OFL 1.1 (same license text as Noto Sans SC,
  `assets/fonts/noto-ofl.txt`). Pinned the same way. Google Fonts ships Hangul only in this family,
  not in Noto Sans SC; generated Hangul-only regular/medium subsets are renamed Luma KR.
- Aerial screen saver list: `assets/screensaver/aerials.tsv` (the 1080p H.264 entries and
  localized place names) and `assets/screensaver/aerial-captions.tsv` (localized shot names and
  timed points of interest) from [OrangeJedi/Aerial](https://github.com/OrangeJedi/Aerial) at
  commit `d9e379d`, MIT, bundled at `assets/licenses/aerial.txt`. `node tools/aerial-catalog.mjs`
  regenerates both files from that commit; normal builds do not contact GitHub. The videos are streamed from Apple
  and belong to Apple; they are not bundled.
- Lucide interface icons: exported standalone SVG sources in `assets/ui-icons/`, ISC license
  bundled at `assets/licenses/lucide.txt`. `sunrise.svg` and `sunset.svg` are Lucide icons
  restyled to the shared 1.65 stroke. `screen-off.svg` (Lucide `monitor-off`) and `timer.svg`
  (Lucide `timer`) are Lucide icons with the same stroke. The eight `moon-*.svg` phase icons are original Luma
  artwork, MIT.
- Polish name days: `assets/day/name-days-pl.tsv`, converted from
  [panpepson/imieniny](https://github.com/panpepson/imieniny) at commit `ceb262e`, MIT license by
  Piotr Trochymiak, bundled at `assets/licenses/imieniny.txt`. The Luma upload icon and the small `luma-mark.svg` reuse
  original project artwork under MIT. PlayStation/Apple TV input paths were supplied by the user;
  the brand marks belong to Sony/Apple. The Shield and Xbox input icons are the NVIDIA eye and Xbox logo from Simple
  Icons (CC0); the marks belong to NVIDIA and Microsoft. The Steam input icon is from
  [Simple Icons](https://github.com/simple-icons/simple-icons/blob/develop/icons/steam.svg)
  (CC0); the mark belongs to Valve. The Switch and Switch 2 input icons are the
  Wikimedia Commons logo files `Nintendo_Switch_Logo.svg` and
  `Nintendo_Switch_2_logo_transparent_black.svg`, recoloured to `currentColor`; the marks belong to
  Nintendo. Spotify/Kodi symbol treatments use the original native
  artwork. Logos identify third-party apps; Luma is unaffiliated with their owners.
- SDL-webOS 2.30.12 (`release-2.30.12-webos.5`, standard SDL ABI), zlib license.
  `tools/webos-runtime.mjs` records archive/library SHA-256. Notice at `assets/licenses/sdl2.txt`.
- QR Code generator (`qrcodegen`): Project Nayuki, MIT; `assets/licenses/qrcodegen.txt`.
- Local interface discovery (`if-addrs`): MaidSafe.net limited and messense, MIT;
  `assets/licenses/if-addrs.txt`.
- `assets/ui-icons/upload.svg`, `assets/ui-icons/input-disk.svg` and `assets/wallpaper-upload/`: original Luma artwork/UI, MIT.
- `assets/ui-icons/volume.svg` and the synthesized UI cues in `src/feedback.rs`: original Luma
  artwork/audio, MIT. No Apple/tvOS sound recordings are included.
- `assets/ui-icons/market-up.svg` and `market-down.svg`: original Luma direction arrows, MIT.
- Weather icon choices retain separate asset licenses: Breezy Weather (LGPL-3.0-only with
  upstream additional terms), Lucide (ISC/MIT), KickstandApps WeatherIcons (SIL OFL 1.1), and
  kuankuan2007/weather-icon (MPL-2.0). See `assets/weather/README.md` for pinned sources,
  adaptations, copyright notices and the included editable source artwork. No Icons8 assets are bundled.
- `assets/attributions.txt` is the offline, read-only text shown in System → Attributions.

The bundled icon/logo SVG sources are compiled into derived `.lvec` triangles with the same
source licenses. Apple TV, Disney+, Prime Video and Das Erste retain the white display treatment.
YouTube's wordmark is white and its play mark red. Jellyfin retains its gradient and in-file
CC BY-SA attribution. Source licence notices and this document travel inside the IPK.

Generated `.build/assets/thumbnails/` are cropped/resized derivatives of the same wallpaper
sources. Original sources remain in `assets/`; no artwork service is contacted on the TV.
Generated `wallpapers/*.glass.png` files are lossless two-level filtered derivatives of
the final wallpapers, prepared offline for Liquid Glass and covered by the same licenses.

## Brand SVGs

| Asset             | Source                                                                                                | License / attribution                                                                  |
| ----------------- | ----------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `apple-tv.svg`    | [Apple TV](https://commons.wikimedia.org/wiki/File:Apple_TV_logo.svg)                                 | Apple Inc.; public-domain logo artwork                                                 |
| `prime-video.svg` | [Prime Video](https://commons.wikimedia.org/wiki/File:Amazon_Prime_Video_logo.svg)                    | Amazon; public-domain logo artwork                                                     |
| `disney-plus.svg` | [Disney+](https://commons.wikimedia.org/wiki/File:Disney%2B_logo.svg)                                 | Disney Enterprises; public-domain logo artwork                                         |
| `jellyfin.svg`    | [Jellyfin branding](https://github.com/jellyfin/jellyfin-ux/blob/master/branding/SVG/banner-dark.svg) | Jellyfin contributors; [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |
| `netflix.svg`     | [Netflix](https://commons.wikimedia.org/wiki/File:Netflix_2015_logo.svg)                              | Netflix Inc.; public-domain logo artwork                                               |
| `youtube.svg`     | [YouTube](https://commons.wikimedia.org/wiki/File:YouTube_2024.svg)                                   | Google Inc.; public-domain logo artwork                                                |
| `arte.svg`        | [ARTE](https://commons.wikimedia.org/wiki/File:Arte_Logo_2026.svg)                                    | ARTE; public-domain logo artwork                                                       |
| `zdf.svg`         | [ZDF](https://commons.wikimedia.org/wiki/File:ZDF_logo.svg)                                           | ZDF; public-domain logo artwork                                                        |
| `das-erste.svg`   | [Das Erste](https://commons.wikimedia.org/wiki/File:Das_Erste_2014.svg)                               | ARD; public-domain logo artwork                                                        |

### Expanded streaming and music artwork

`tools/brand-assets.mjs` records each upstream URL and SHA-256. The SVGs are checked in, so
ordinary builds and TV rendering remain offline. `pnpm assets:brands` is an optional source
restoration command. The mesh compiler tightly fits these logos and applies white/dark-card ink
treatments while retaining selected brand colours. Peacock and Watcha have redundant rectangular
clips removed. Coupang Play's static SVG paths are extracted from its source component.
Player's two clipped, translucent gradient copies are flattened to one solid cyan outline, and
Polsat Box Go's source glyphs and mark are
recoloured white and repositioned into the current stacked layout. TVP Sport's and Canal+'s full-bleed background rectangles are removed in favour of the card surface. TVP VOD has
no vector source upstream, so it is redrawn as geometric paths from the referenced bitmap.
TOYA keeps only the wordmark path of its 35th-anniversary lockup. Xbox, PlayStation, RetroPie and
TOYA are shown on HDMI input cards rather than matched to installed apps.

| SVG asset            | Source / attribution                                                                                                                                                                        | Licence                                         |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| `spotify.svg`        | [Spotify](https://commons.wikimedia.org/wiki/File:Spotify_logo_with_text.svg)                                                                                                               | Public domain logo                              |
| `plex.svg`           | [Plex via Simple Icons](https://simpleicons.org/?q=plex)                                                                                                                                    | CC0 contribution                                |
| `hbo-max.svg`        | [HBO Max 2025](<https://commons.wikimedia.org/wiki/File:HBO_Max_(2025).svg>), Warner Bros. Discovery, LucasJance2006 and Lee6597                                                            | Public domain logo                              |
| `paramount-plus.svg` | [Paramount+ via Simple Icons](https://simpleicons.org/?q=paramount)                                                                                                                         | CC0 contribution                                |
| `peacock.svg`        | [Peacock 2026](<https://commons.wikimedia.org/wiki/File:NBCUniversal_Peacock_Logo_(2026).svg>), NBCUniversal                                                                                | Public domain logo                              |
| `hulu.svg`           | [Hulu](<https://commons.wikimedia.org/wiki/File:Hulu_logo_(2018).svg>)                                                                                                                      | Public domain logo                              |
| `crunchyroll.svg`    | [Crunchyroll via Simple Icons](https://simpleicons.org/?q=crunchyroll)                                                                                                                      | CC0 contribution                                |
| `twitch.svg`         | [Twitch via Simple Icons](https://simpleicons.org/?q=twitch)                                                                                                                                | CC0 contribution                                |
| `dazn.svg`           | [DAZN via Simple Icons](https://simpleicons.org/?q=dazn)                                                                                                                                    | CC0 contribution                                |
| `rakuten-tv.svg`     | [Rakuten TV](https://commons.wikimedia.org/wiki/File:Rakuten_TV_logo.svg), Kashiwa Satō                                                                                                     | Public domain logo                              |
| `apple-music.svg`    | [Apple Music 2026 wordmark](<https://commons.wikimedia.org/wiki/File:Apple_Music_Logo_(2026).svg>), Apple Inc.                                                                              | Public domain logo                              |
| `amazon-music.svg`   | [Amazon Music](https://commons.wikimedia.org/wiki/File:Amazon_Music_logo.svg), Amazon.com LLC                                                                                               | Public domain logo                              |
| `bbc-iplayer.svg`    | [BBC iPlayer](<https://commons.wikimedia.org/wiki/File:BBC_iPlayer_2021_(Alt).svg>), BBC                                                                                                    | Public domain logo                              |
| `itvx.svg`           | [ITVX via Simple Icons](https://simpleicons.org/?q=itvx)                                                                                                                                    | CC0 contribution                                |
| `channel-4.svg`      | [Channel 4 via Simple Icons](https://simpleicons.org/?q=channel4)                                                                                                                           | CC0 contribution                                |
| `now-tv.svg`         | [NOW / Now TV via Simple Icons](https://simpleicons.org/?q=now), Sky                                                                                                                        | CC0 contribution                                |
| `rtl-plus.svg`       | [RTL+](https://commons.wikimedia.org/wiki/File:RTL%2B_Logo_2021.svg), RTL Group                                                                                                             | Public domain logo                              |
| `joyn.svg`           | [Joyn](https://commons.wikimedia.org/wiki/File:Joyn_logo.svg), Joyn GmbH, vector by Daniel FR                                                                                               | Public domain logo                              |
| `waipu-tv.svg`       | [waipu.tv](https://commons.wikimedia.org/wiki/File:Waipu_TV_Logo_2016.svg), Exaring AG                                                                                                      | Public domain logo                              |
| `zattoo.svg`         | [Zattoo](https://commons.wikimedia.org/wiki/File:Logo_Zattoo.svg)                                                                                                                           | Public domain logo                              |
| `skyshowtime.svg`    | [SkyShowtime](https://commons.wikimedia.org/wiki/File:SkyShowtime_Logo.svg), Comcast / Paramount                                                                                            | Public domain logo                              |
| `coupang-play.svg`   | Coupang Play, [SVG source preserved by SinJungho](https://github.com/SinJungho/Damoa_Team-Project/blob/db1955f0f6f09d9329518120afe42af375632de0/src/svg/CoupangPlayLogo.jsx)                | Coupang brand artwork, used to identify the app |
| `tving.svg`          | [TVING](https://commons.wikimedia.org/wiki/File:TVING_logo.svg)                                                                                                                             | Public domain logo                              |
| `wavve.svg`          | [Official Wavve artwork](https://www.wavve.com/static/element-icons-tag-ic-brand-wavve-b343dcb2.svg)                                                                                        | Wavve brand artwork, used to identify the app   |
| `watcha.svg`         | [Watcha](https://commons.wikimedia.org/wiki/File:Watcha_logo.svg), xixi pictures                                                                                                            | Public domain logo                              |
| `movistar-plus.svg`  | [Movistar Plus+](https://commons.wikimedia.org/wiki/File:Movistar_Plus%2B_2022_logo.svg)                                                                                                    | Public domain logo                              |
| `filmin.svg`         | Filmin, [SVG source preserved by DCueto](https://github.com/DCueto/filmin-svelte-clone/blob/36c977e31ec76abb42473b243584acbaed23579f/src/assets/filmin_logo.svg), originally Brandlogos.net | Filmin brand artwork, used to identify the app  |
| `nrk-tv.svg`         | [Official NRK TV wordmark](https://tv.nrk.no)                                                                                                                                               | NRK brand artwork, used to identify the app     |
| `tv2-play.svg`       | [Official TV 2 Play logo](https://play.tv2.no)                                                                                                                                              | TV 2 brand artwork, used to identify the app    |
| `player.svg`         | [Player](<https://commons.wikimedia.org/wiki/File:Player_(TVN).svg>), TVN                                                                                                                   | Public domain logo                              |
| `polsat-box-go.svg`  | [Polsat Box Go](https://commons.wikimedia.org/wiki/File:Polsat_Box_Go.svg), Cyfrowy Polsat                                                                                                  | Public domain logo                              |
| `tvp-sport.svg`      | [TVP Sport 2021](<https://commons.wikimedia.org/wiki/File:TVP_Sport_(2021).svg>), Telewizja Polska                                                                                          | Public domain logo                              |
| `tvp-vod.svg`        | Redrawn from [TVP VOD](https://commons.wikimedia.org/wiki/File:Logo_TVP_VOD.png), Telewizja Polska                                                                                          | CC BY-SA 4.0 bitmap; redraw shared alike        |
| `canal-plus.svg`     | [Canal+](https://commons.wikimedia.org/wiki/File:Logo_Canal%2B_1995.svg), Canal+ Group                                                                                                      | Public domain logo                              |
| `xbox.svg`           | [Xbox 2019](<https://commons.wikimedia.org/wiki/File:Xbox_logo_(2019).svg>), Microsoft; HDMI input card                                                                                     | Public domain logo                              |
| `playstation.svg`    | [PlayStation](https://commons.wikimedia.org/wiki/File:PlayStation_logo_and_wordmark.svg), Sony Interactive Entertainment; HDMI input card                                                   | Public domain logo                              |
| `retropie.svg`       | [RetroPie](https://commons.wikimedia.org/wiki/File:RetroPie-Logo.svg), RetroPie Team; HDMI input card                                                                                       | GPL-3.0, text in `assets/licenses/gpl-3.0.txt`  |
| `toya.svg`           | TOYA wordmark from the [official TOYA logo](https://toya.net.pl/public/images/toya-logo-35lat.svg); HDMI input card                                                                         | TOYA brand artwork, used to identify the device |

Simple Icons contributions use [CC0](https://creativecommons.org/publicdomain/zero/1.0/), with
the notice bundled in `assets/licenses/simple-icons.txt`. Trademark and other underlying brand
rights remain with the respective owners. The source artwork's attribution and terms also apply
to compiled `.lvec` derivatives.

### Live TV, browser and app store cards

`live-tv.svg` and `browser.svg` are original Luma artwork, MIT. Both share a blue/cyan material
with a light rim and white details. Live TV uses a centered rounded display without a stand,
with a play symbol and live indicator. Browser uses a globe with a navigation pointer. The gradients and highlights are vector
geometry, with no embedded images, runtime fonts, filters or raster effects. Each utility card
uses its native app's exact ID.

`lg-store.svg` is original Luma artwork, MIT: three rounded white sticks crossing as an asterisk
on a bright blue card for LG's app store. It evokes a typical app-store look without using
Apple's App Store mark or LG's store artwork.

On TV, installed-app PNG/JPEG/WebP artwork is read from that TV's installed applications at runtime.
Desktop previews use curated vector logos or generic/category fallbacks, with no dumped TV artwork
or collected icon maps in the repository. Names and marks remain the property of the respective
app owners. Luma's folded-light L logo is original artwork; its SVG geometry produces the
small/large webOS installation icons.

Weather data: [Open-Meteo](https://open-meteo.com/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

The provided Apple design guidance informed focus, motion and materials. This is not an Apple
or LG product.
