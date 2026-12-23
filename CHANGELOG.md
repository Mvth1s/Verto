# Changelog

All notable changes to Verto are documented here.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
Versioning: [Semantic Versioning](https://semver.org/spec/v2.0.0.html)

## [1.13.1](https://github.com/Mvth1s/Verto/compare/v1.13.0...v1.13.1) (2026-12-23)


### Bug Fixes

* ne coupe plus les longs tableaux en PDF ([#95](https://github.com/Mvth1s/Verto/issues/95)) ([7f222a0](https://github.com/Mvth1s/Verto/commit/7f222a0844b6edd112c8b6698b8b30e4f6d6bdcb)), closes [#76](https://github.com/Mvth1s/Verto/issues/76)

# [1.13.0](https://github.com/Mvth1s/Verto/compare/v1.12.0...v1.13.0) (2026-12-23)


### Features

* crée les PDF sans LaTeX et convertit les SVG ([#94](https://github.com/Mvth1s/Verto/issues/94)) ([b039db7](https://github.com/Mvth1s/Verto/commit/b039db7864c779a36968da548b1711f69568c773)), closes [#76](https://github.com/Mvth1s/Verto/issues/76)

# [1.12.0](https://github.com/Mvth1s/Verto/compare/v1.11.5...v1.12.0) (2026-12-23)


### Features

* ajoute des formats et corrige ceux qui échouent ([#93](https://github.com/Mvth1s/Verto/issues/93)) ([4d04b38](https://github.com/Mvth1s/Verto/commit/4d04b385a09b1b7e69570959eeef59bb3c61c981)), closes [#76](https://github.com/Mvth1s/Verto/issues/76)

## [1.11.5](https://github.com/Mvth1s/Verto/compare/v1.11.4...v1.11.5) (2026-12-23)


### Bug Fixes

* retire le H.265 où il échoue et signale que le PDF demande LaTeX ([#92](https://github.com/Mvth1s/Verto/issues/92)) ([a979723](https://github.com/Mvth1s/Verto/commit/a979723337c36bcb66dd67be4ffaf62920b4031e)), closes [#76](https://github.com/Mvth1s/Verto/issues/76)

## [1.11.4](https://github.com/Mvth1s/Verto/compare/v1.11.3...v1.11.4) (2026-12-23)


### Bug Fixes

* publie de nouveau les installateurs ([#91](https://github.com/Mvth1s/Verto/issues/91)) ([adfa6ab](https://github.com/Mvth1s/Verto/commit/adfa6ab1698a56362f8a892c0288ec67d1fc97c1)), closes [#75](https://github.com/Mvth1s/Verto/issues/75)

## [1.11.3](https://github.com/Mvth1s/Verto/compare/v1.11.2...v1.11.3) (2026-12-23)


### Bug Fixes

* n'écrase plus les fichiers et répare les chemins Windows ([#82](https://github.com/Mvth1s/Verto/issues/82)) ([b54e0dc](https://github.com/Mvth1s/Verto/commit/b54e0dca5011d0a464de4597cb86df370a9ae9aa)), closes [#73](https://github.com/Mvth1s/Verto/issues/73) [#74](https://github.com/Mvth1s/Verto/issues/74) [#77](https://github.com/Mvth1s/Verto/issues/77) [#78](https://github.com/Mvth1s/Verto/issues/78) [#75](https://github.com/Mvth1s/Verto/issues/75) [#76](https://github.com/Mvth1s/Verto/issues/76) [#79](https://github.com/Mvth1s/Verto/issues/79) [#80](https://github.com/Mvth1s/Verto/issues/80) [#81](https://github.com/Mvth1s/Verto/issues/81)

## [1.11.2](https://github.com/Mvth1s/Verto/compare/v1.11.1...v1.11.2) (2026-10-29)


### Bug Fixes

* **web:** compléter les mentions légales ([#72](https://github.com/Mvth1s/Verto/issues/72)) ([db41269](https://github.com/Mvth1s/Verto/commit/db41269132c29f909bd775d97f85476099871f54))

## [1.11.1](https://github.com/Mvth1s/Verto/compare/v1.11.0...v1.11.1) (2026-10-29)


### Bug Fixes

* **web:** ajouter mentions légales et charger Google Analytics après consentement ([#69](https://github.com/Mvth1s/Verto/issues/69)) ([#70](https://github.com/Mvth1s/Verto/issues/70)) ([29ecd3e](https://github.com/Mvth1s/Verto/commit/29ecd3e032599125f2406cb6d8c8d6f0b55eb35b))

# [1.11.0](https://github.com/Mvth1s/Verto/compare/v1.10.0...v1.11.0) (2026-10-03)


### Features

* **web:** load the Google tag on every page with consent mode ([d9acc08](https://github.com/Mvth1s/Verto/commit/d9acc08e1484ea42f44fbe8796c837859e290a24))

# [1.10.0](https://github.com/Mvth1s/Verto/compare/v1.9.0...v1.10.0) (2026-10-03)


### Features

* **web:** add Google Analytics behind a cookie consent banner ([7d72117](https://github.com/Mvth1s/Verto/commit/7d72117978fa30772612df38d0f3f7b20c96c412))

# [1.9.0](https://github.com/Mvth1s/Verto/compare/v1.8.0...v1.9.0) (2026-06-04)


### Bug Fixes

* **backend:** convert to RGBA and cap to 256x256 for ICO output ([7b73022](https://github.com/Mvth1s/Verto/commit/7b73022aa58cf0f511c2457f48e0018d6e3166c1))
* **backend:** route ICO through image crate instead of FFmpeg ([08d271c](https://github.com/Mvth1s/Verto/commit/08d271c35205c313bc0b8d89bd24119ff8fcaace))
* **backend:** use Path::is_absolute() instead of starts_with('/') for cross-platform path validation ([76efee9](https://github.com/Mvth1s/Verto/commit/76efee9d6128a4a9c00c5118b1a26d454bde7409))
* **frontend:** extend isLossless check to cover AIFF, WV in audio conversion ([298a753](https://github.com/Mvth1s/Verto/commit/298a753439bb6c21ecf83c83d17896bc3fd021f1))
* **frontend:** remove hardcoded v0.4.0 version pill from sidebar footer ([97ba9d7](https://github.com/Mvth1s/Verto/commit/97ba9d7226b7891c95216195e56a7dacb7845271))


### Features

* **backend:** exhaustive FFmpeg audio/video and Pandoc document output formats ([370e48e](https://github.com/Mvth1s/Verto/commit/370e48e9ecb52cae7919ead544e99ec11a4f001f))
* **backend:** extend supported input/output formats across all categories ([6c60ecc](https://github.com/Mvth1s/Verto/commit/6c60ecc709a4cca65f52148f1e3db075aff88ef3))
* **desktop:** update app logo and icons with new verto.png ([93ab9ff](https://github.com/Mvth1s/Verto/commit/93ab9ff89d5de9a2e1187b84372aaef2e0d964fe))
* **web:** responsive landing page — 3 breakpoints ([4a64ec2](https://github.com/Mvth1s/Verto/commit/4a64ec2eb0ff6a20bf53f0fade21bbccf1d2ae89))

## [Unreleased]

### Added

* **backend:** extended image input formats: ICO, PSD, DDS, EXR, QOI (FFmpeg decode path); ICO added as output format
* **backend:** extended audio output formats: AIFF, AIF, MKA, WV; lossless detection covers AIFF/WV in bitrate selector
* **backend:** extended video output formats: 3GP (H.264/H.265 + AAC)
* **backend:** extended document output formats: TEX (LaTeX), ORG (Emacs Org-mode), TXT (plain text)
* **frontend:** image file picker now includes AVIF/HEIC/HEIF (was missing), ICO, PSD, DDS, EXR, QOI
* **frontend:** document input: TEX, ORG, TXT, CSV, WIKI, ADOC, ASCIIDOC; output selector adds TEX, ORG, TXT
* **frontend:** audio input: WMA, AMR, APE, WV, MKA, AIFF, AIF, CAF; output selector adds AIFF, MKA, WV
* **frontend:** video input: TS, MTS, M2TS, VOB, 3GP, OGV, RM, RMVB, DIVX, F4V; output selector adds 3GP
* **web:** format chips updated; category descriptions updated in EN and FR
* **backend:** exhaustive Pandoc output formats (25+ formats): `output_format_flag()` maps extension to Pandoc `-t` flag; new formats include RTF, PPTX, IPYNB, DOCBOOK, JSON, XML, WIKI, FB2, REVEALJS, ADOC, MUSE, TEXTILE, MAN and more
* **backend:** exhaustive FFmpeg audio output formats: explicit `-c:a <codec>` added; new formats include AC3, EAC3, DTS, MKA, APE, TTA, CAF, AU, SPX, WMA, AMR, GSM, MP2, RA; `audio_codec_for_format(Result<>)` introduced, renamed video function to `audio_codec_for_video_container`
* **backend:** exhaustive FFmpeg video output formats (20+ formats): AVI, M4V, OGV, GIF, TS, FLV, 3G2, MTS, MXF, MPG, VOB, WMV, ASF, DIVX, RM, APNG; `video_codec_override()` handles fixed-encoder formats; GIF/APNG use `-an`
* **frontend:** format selectors with grouped `<optgroup>` for audio (Lossy/Lossless/Broadcast), video (Modern/Common/Mobile/Broadcast/Legacy), documents (Core/Text/Presentations/Data/Wiki)
* **frontend:** codec selector hidden for fixed-encoder video formats (GIF, OGV, MPG, WMV, etc.); lossless guard extended to APE, TTA, CAF, AU

# [1.8.0](https://github.com/Mvth1s/Verto/compare/v1.7.0...v1.8.0) (2026-06-04)


### Bug Fixes

* **ci:** add APPIMAGE_EXTRACT_AND_RUN for universal AppImage compatibility ([a6d6858](https://github.com/Mvth1s/Verto/commit/a6d6858c02715b2ac2893ea4528242e3fa7948b0))


### Features

* **desktop:** keyboard shortcuts — Delete, Enter, Escape ([f3e31ff](https://github.com/Mvth1s/Verto/commit/f3e31ff291c9970bc4fa3b893abbbfa5bc379c0a))
* **web:** complete i18n audit and OS-aware download button ([4038b2b](https://github.com/Mvth1s/Verto/commit/4038b2bbac2b0dff446ee9c504d2a199ff338de0))
* **web:** replace inline GitHub SVG with icons8 logo in hero CTA ([e7c4ae2](https://github.com/Mvth1s/Verto/commit/e7c4ae2d0620e3f71626787022a4cb5618094f77))

# [1.7.0](https://github.com/Mvth1s/Verto/compare/v1.6.0...v1.7.0) (2026-06-03)


### Bug Fixes

* **backend:** extract readable error line from FFmpeg stderr ([d25600a](https://github.com/Mvth1s/Verto/commit/d25600abb4bbf3bc08a0ed1062b570b96fbf0f5a))
* **backend:** use next_back() instead of last() on DoubleEndedIterator ([f32e360](https://github.com/Mvth1s/Verto/commit/f32e360462be0c0947090fc326aa9c080e091172))
* **backend:** use rfind instead of filter+next_back (Clippy) ([807fc73](https://github.com/Mvth1s/Verto/commit/807fc73b09bae0ff30ebb0690aeea76569b745e2))
* lint error on the front ([3c555f8](https://github.com/Mvth1s/Verto/commit/3c555f8c4b92c4bdb66da5b7a2a32b18541ccc61))
* **web:** align download card buttons to bottom with flex: 1 ([cf0327a](https://github.com/Mvth1s/Verto/commit/cf0327a110934c184497274173ae1cbb8d92d23c))
* **web:** remove stray img and label elements from win mockup ([32e5108](https://github.com/Mvth1s/Verto/commit/32e5108a042fad5efa9e560e4ced454b5c3f5d69))
* **web:** replace linux svg icon with tux.png image ([06d9ae4](https://github.com/Mvth1s/Verto/commit/06d9ae4869abe62fab7c890c955063822853a275))


### Features

* **ci:** add curl one-liner installer script for Linux and macOS ([9ead626](https://github.com/Mvth1s/Verto/commit/9ead62603ac1bf790df61e1e078944d92bc9b9f8))
* **ci:** ensure AppImage build + Arch Linux compatibility ([57d79dc](https://github.com/Mvth1s/Verto/commit/57d79dcd030507f70e413b768bbe2183d910a235))
* **frontend:** check for updates in the background every hour ([208436d](https://github.com/Mvth1s/Verto/commit/208436df334d1ccd9f5b8b0df21117ab40edee53))
* **frontend:** check for updates on launch with per-version dismiss ([55120fc](https://github.com/Mvth1s/Verto/commit/55120fcf3e25b9f3b9231a19c0b9239613389b32))
* **frontend:** conversion history panel (session) ([52f7993](https://github.com/Mvth1s/Verto/commit/52f799390b90cc7314ea6cd7f6ec20353cb565ae))
* **frontend:** show open-folder prompt after conversion completes ([e692cf4](https://github.com/Mvth1s/Verto/commit/e692cf498411ebb3305ad8bb4843af11feac185e))
* **tooling:** add curl-based sidecar download script ([f19a79a](https://github.com/Mvth1s/Verto/commit/f19a79a61c27476eb82ccbd1d64b4f042ad3f05a))
* update the landing page ([8b2017a](https://github.com/Mvth1s/Verto/commit/8b2017a3f693f7d397357c52f581454deef3bcea))

## [Unreleased]

### Fixed

* **packaging:** confirmed FFmpeg and Pandoc sidecars isolated to app resource directory via `externalBin` — prevents conflict with system `ffmpeg`/`pandoc` packages on `.deb` install
* **ci:** set `APPIMAGE_EXTRACT_AND_RUN=1` in `build.yml` and `release.yml` so AppImage runs without FUSE on Arch Linux, Fedora 38+ and Ubuntu 24.04+

### Added

* **frontend:** keyboard shortcuts — `Delete` removes the selected queue item, `Enter` starts the conversion, `Escape` cancels an ongoing conversion (or closes settings if open); selected row highlighted with a subtle accent outline; shortcut hints on Convert (`↵`) and Cancel (`Esc`) buttons
* **web:** `typecheck` script in `apps/web/package.json` (`vue-tsc --noEmit`) for standalone type checking
* **web:** OS-aware hero download button — detects Linux / Windows / macOS via `navigator.userAgent` and links directly to the matching release asset; falls back to `#download` when the OS is unknown or the release has not loaded yet
* **web:** "See all platforms" secondary button in the hero section, always visible, scrolls to the full download grid
* **web:** complete i18n coverage — all previously hardcoded strings extracted to `en.json` / `fr.json`: privacy section detail texts, download section title and subtitle, OS badge labels, feature chips, and download button labels; download buttons now use `t('download.format', { ext })` interpolation instead of template concatenation
* **web:** new i18n keys — `os.{linux,windows,macos}`, `download.{section_title,section_sub,forOs,generic,allPlatforms,format}`, `privacy.{your_machine,no_upload,cloud_server,detail_1..5_{title,body}}`, `features.{batch,queue,history,local}_chip_{1,2,3}` — added in both `en.json` and `fr.json` with full French translations

* **frontend:** dismissible toast after conversion batch completes, offering to open the output folder in the file manager (auto-dismissed after 8 s)
* **backend:** new `open_output_folder` Tauri command backed by `tauri-plugin-opener`
* **ci:** add `libfuse2` to Linux apt-get step so AppImage is built correctly on ubuntu-22.04
* **docs:** explicit Arch Linux / Manjaro installation instructions with `fuse2` workaround
* **tooling:** `scripts/download-sidecars.sh` — unified curl-based script to populate `binaries/` for FFmpeg and Pandoc; surfaced as `pnpm --filter desktop download-sidecars`
* **frontend:** update check on launch — dismiss is tracked per version (persisted in `localStorage` as `verto.updateDismissedVersion`) so restarting the app doesn't re-show a banner already dismissed for the same version, but a newer release will show it again

# [1.6.0](https://github.com/Mvth1s/Verto/compare/v1.5.1...v1.6.0) (2026-06-02)


### Bug Fixes

* **backend:** allow too_many_arguments on convert_video (Clippy -D warnings) ([0daa233](https://github.com/Mvth1s/Verto/commit/0daa233b3bb3b9b450ea9df2b09cccfee6c2df61))
* **backend:** delete partial output file when FFmpeg fails or is cancelled ([9e8efe2](https://github.com/Mvth1s/Verto/commit/9e8efe20c6ea6c5bf936183864b07d2331dba3da))
* **ci:** add contents:write permission and version sync to release build job ([fafaa16](https://github.com/Mvth1s/Verto/commit/fafaa165aa011a824bea0c7a094bd86bd7b5d36b))
* **ci:** add FFmpeg download to release.yml + fix macOS ARM target ([c0acfd8](https://github.com/Mvth1s/Verto/commit/c0acfd8d936ad7a80bba7809448733014f2c9ebf))
* **ci:** add icon.icns to bundle.icon so macOS bundler skips ICO decoding ([ecd218c](https://github.com/Mvth1s/Verto/commit/ecd218c8edb9f4bfabe54be512fa7ee5ffb15402))
* **ci:** add icon.ico, generate icon.icns on macOS, bump Cargo version ([7fee873](https://github.com/Mvth1s/Verto/commit/7fee8739bdd0144b254dec796d0d3841de735eed))
* **ci:** add Pandoc sidecar download step to release.yml build matrix ([1d65654](https://github.com/Mvth1s/Verto/commit/1d6565483c0aadf0310a5d1c7aea8d0be229119a))
* **ci:** apply rustfmt corrections to Rust sources ([cfd3de9](https://github.com/Mvth1s/Verto/commit/cfd3de9d4cfd2f7b16cbb9eb7b1611481e70ee04))
* **ci:** commit formatted style.css, add libssl-dev and pkg-config to lint-rust ([77ff813](https://github.com/Mvth1s/Verto/commit/77ff813ee7e1bbb08b79a993431c8932083c1fce))
* **ci:** commit minimal icon.icns so bundle.icon resolves on all platforms ([b103247](https://github.com/Mvth1s/Verto/commit/b103247d9f0d9fb32376783333e4102c878b3442))
* **ci:** correct Vitest pnpm passthrough and rustfmt formatting ([599dd90](https://github.com/Mvth1s/Verto/commit/599dd9057a09d7bc817891f0ec844907da4445da))
* **ci:** download-ffmpeg.sh — apt-get primary, BtbN fallback ([47b269a](https://github.com/Mvth1s/Verto/commit/47b269a6f14eaf0a43e513f0fbc9f0459be11ede))
* **ci:** locate pandoc binary via find in macOS zip (structure varies) ([ca8ba43](https://github.com/Mvth1s/Verto/commit/ca8ba437a18d8e7f7ee6e7636ed1501805973ff8))
* **desktop:** regenerate icon PNGs as RGBA — required by tauri::generate_context! ([dedcb59](https://github.com/Mvth1s/Verto/commit/dedcb59d0948df2fefd5a71384aaaee004dc5c79))
* **desktop:** rustfmt — inline vec! args in ffmpeg converter ([3a8870b](https://github.com/Mvth1s/Verto/commit/3a8870bc6b8d8196824a8b0597c147f9e58e245c))
* **frontend:** clicking ✓ on a done queue item removes it ([34d298a](https://github.com/Mvth1s/Verto/commit/34d298a7493832c2138c86f3830f4d40c8328d24))
* **frontend:** extract setLocale() — multi-line Vue template handlers crash compiler ([4882ef4](https://github.com/Mvth1s/Verto/commit/4882ef4e5069e4fb964cb6c3a2fe4435e4d91e24))
* **web:** consistent download buttons with fallback labels, add localStorage cache ([8423559](https://github.com/Mvth1s/Verto/commit/8423559a1430b98f7e9eaa9bd20324f937b97a7f))


### Features

* **desktop:** add file picker, browse, cancel conversion, retry on error ([a4bebc1](https://github.com/Mvth1s/Verto/commit/a4bebc16e76a93438444029e12fea6e68c939ec4))
* **desktop:** add HEIC/HEIF input support via FFmpeg ([59a7b38](https://github.com/Mvth1s/Verto/commit/59a7b388e520938f3148cc630490185742a0f255))
* **desktop:** add settings page with persistence ([8029b24](https://github.com/Mvth1s/Verto/commit/8029b24b5a149cc64f09edc28610479aa4af9500))
* **desktop:** add video conversion (MP4, MKV, WebM, MOV) ([381f741](https://github.com/Mvth1s/Verto/commit/381f7419d8925dcaee6a6783844348819ba7c114))
* **desktop:** add video thumbnail preview in queue ([2ed9b70](https://github.com/Mvth1s/Verto/commit/2ed9b7005ae78c1824664e47280764ee1ca01464))
* **desktop:** cancel active FFmpeg conversion immediately ([24cc933](https://github.com/Mvth1s/Verto/commit/24cc933b39f6ff24e52b26175afb66bc7cce7686))
* **desktop:** integrate Verto logo — icons, landing page, desktop app ([99a8b34](https://github.com/Mvth1s/Verto/commit/99a8b34eba6f3509b5bcfab319a2eece7388a356))
* **desktop:** pandoc sidecar, document conversion, batch via folders ([c725764](https://github.com/Mvth1s/Verto/commit/c725764f9878d649c2f96a72e823b58c2c5c473b))
* **desktop:** real-time FFmpeg progress bar for audio and video ([3712204](https://github.com/Mvth1s/Verto/commit/3712204ef430204d1b539433aee2797fdf9f6d9e))
* **desktop:** show system notification when conversion completes ([f39f6d1](https://github.com/Mvth1s/Verto/commit/f39f6d152e81d7bb7576fd6b464ba3281259ec44))
* **desktop:** v0.3.0 — audio conversion via FFmpeg sidecar ([e72a7ee](https://github.com/Mvth1s/Verto/commit/e72a7ee92cd33461bd5e817ca551678faac30b9f))
* **desktop:** v0.4.0 — AVIF, image resize, quality presets ([5c71273](https://github.com/Mvth1s/Verto/commit/5c712732a62bbb3d3b4db2c814d785241e647a32))
* **desktop:** v0.4.0 — image thumbnail preview in queue ([60329b4](https://github.com/Mvth1s/Verto/commit/60329b4517b0094ace5d69db6b5a7a1c6e6bb0e6))
* **desktop:** v1.0.0 — i18n, accessibilité, auto-updater, coverage, SEO ([c868c6b](https://github.com/Mvth1s/Verto/commit/c868c6bb61df6498ed53a38c0ae3887775f5fb45))
* **web:** add favicon, apple-touch-icon and logo in hero mockup ([1f0dea4](https://github.com/Mvth1s/Verto/commit/1f0dea44345d88ee7de2100f8ba330008003cb9e))
* **web:** dynamic download links from GitHub API, update README ([20fde27](https://github.com/Mvth1s/Verto/commit/20fde2717973bee3a3fe675c8c968c0f996b95f7))
* **web:** i18n EN/FR + restore CSS mockup in hero ([bc2b92b](https://github.com/Mvth1s/Verto/commit/bc2b92b2325f632aea0fc18d3517ea8441666603))
* **web:** polish landing page — nav, features grid, privacy details, CHANGELOG ([0c4f277](https://github.com/Mvth1s/Verto/commit/0c4f277e752179c2eaceb8f24949779e90c91516))

## [1.5.1](https://github.com/Mvth1s/Verto/compare/v1.5.0...v1.5.1) (2026-06-01)


### Bug Fixes

* **ci:** drop macOS x86_64 target, revert scripts to original simplicity ([852ff52](https://github.com/Mvth1s/Verto/commit/852ff52cd6733bd9d548b02eb5e8e7f7a2baa6f5))
* **ci:** remove invalid --no-deps flag from brew fetch + robust bottle path detection ([f3ec3e3](https://github.com/Mvth1s/Verto/commit/f3ec3e31c28256a0d207faca5f426c966189562e))
* **ci:** replace retired macos-13 runner with macos-latest + cross-compile x86_64 ([e596d5a](https://github.com/Mvth1s/Verto/commit/e596d5a27834ec430c9dd9b962be755a55bb13d3))
* **ci:** use brew fetch --bottle-tag to get Intel FFmpeg on ARM runner ([f4a2cec](https://github.com/Mvth1s/Verto/commit/f4a2cec5e474dfd78a54b4aad8b560189708a294))

# [1.5.0](https://github.com/Mvth1s/Verto/compare/v1.4.0...v1.5.0) (2026-06-01)


### Bug Fixes

* **ci:** add FFmpeg download to release.yml + fix macOS ARM target ([5c45b34](https://github.com/Mvth1s/Verto/commit/5c45b343aebb604a72976ba8719299a57d50fed4))


### Features

* **desktop:** show system notification when conversion completes ([d86fe1b](https://github.com/Mvth1s/Verto/commit/d86fe1b2cf96d3660633b10f268d0f8c4e9e7649))

# [1.4.0](https://github.com/Mvth1s/Verto/compare/v1.3.0...v1.4.0) (2026-06-01)


### Bug Fixes

* **frontend:** extract setLocale() — multi-line Vue template handlers crash compiler ([29220f8](https://github.com/Mvth1s/Verto/commit/29220f84f93e05bf42c7e88c41d57c338897807b))


### Features

* **desktop:** add settings page with persistence ([cc7111c](https://github.com/Mvth1s/Verto/commit/cc7111c823be3db13e29ed564815ffc14f01cb1a))
* **desktop:** add video conversion (MP4, MKV, WebM, MOV) ([927b57b](https://github.com/Mvth1s/Verto/commit/927b57ba0de991141bddb20d42a5f5a8ae509cc1))
* **desktop:** add video thumbnail preview in queue ([6ce7332](https://github.com/Mvth1s/Verto/commit/6ce7332915f9a797af1d76e0600357d97db75520))
* **desktop:** v0.4.0 — AVIF, image resize, quality presets ([6096147](https://github.com/Mvth1s/Verto/commit/60961472ceea50e6619d6dd4e38593a4c9d800a9))
* **desktop:** v0.4.0 — image thumbnail preview in queue ([828d32b](https://github.com/Mvth1s/Verto/commit/828d32b48583984a870d4f4b1e00d2ca2af3e613))
* **desktop:** v1.0.0 — i18n, accessibilité, auto-updater, coverage, SEO ([2be5970](https://github.com/Mvth1s/Verto/commit/2be5970a85f419f8b3487dcbdedd5be06b408e8c))

> **Note:** From `v1.4.0` onward, this file is maintained automatically by Semantic Release.
> Entries below `v1.1.0` reflect pre-automation milestones written manually.

<!-- SEMANTIC RELEASE WILL PREPEND NEW VERSIONS ABOVE THIS LINE -->

---

## [1.3.0] - 2026-05-30

### Added
- Audio conversion: MP3, FLAC, OGG, WAV, AAC via FFmpeg sidecar
- Audio category in sidebar with bitrate selector
- FFmpeg sidecar download scripts (Linux/macOS/Windows)

### Fixed
- CI: download-ffmpeg.sh — apt-get primary, BtbN fallback
- Frontend: clicking ✓ on a done queue item removes it

---

## [1.2.0] - 2026-05-29

### Added
- Verto logo across app sidebar, landing page nav, hero
- App icons regenerated (RGBA PNG, ICO, ICNS)
- Husky v9 + commitlint (Conventional Commits enforced)
- Semantic Release configured (branch: main, no npm publish)
- Landing page: dynamic download links from GitHub API (1h cache)
- Landing page: Privacy section, expanded features grid

### Fixed
- `release.yml`: missing `permissions: contents: write` on upload job
- Version sync: `tauri.conf.json` patched with SR version before build
- macOS Pandoc sidecar: `find`-based binary detection
- Windows build: `icons/icon.ico` generated for `tauri-winres`
- Icons PNGs regenerated as RGBA to avoid Tauri panic

---

## [1.1.0] - 2026-05-29

### Added
- Document conversion via Pandoc sidecar (MD, DOCX, HTML, RST, ODT, EPUB)
- Batch conversion: drop a folder to enqueue all supported files recursively
- File picker on dropzone click, folder picker for output directory
- Cancel and retry buttons on the conversion queue
- Tauri commands `convert_document` and `list_directory`
- Build matrix Linux × Windows × macOS in CI
- 30 Vitest unit tests for stores

---

## [1.0.0] - 2026-05-28

### Added
- Monorepo pnpm workspaces (`apps/desktop`, `apps/web`)
- Desktop app with Tauri v2 + Vue 3 + Vite
- Image conversion: JPEG, PNG, WebP, BMP, TIFF, GIF via `image` crate
- Drag-and-drop file queue with per-file status
- Output format selector and quality slider
- Pinia stores: `useConversionStore`, `useSettingsStore`
- Landing page: hero, features, privacy, download, footer
- GitHub Actions: `lint.yml` + `build.yml` (Linux × Windows × macOS)
