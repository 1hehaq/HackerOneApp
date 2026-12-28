# Changelog

## 1.3.1 — 2026-12-28

First public release.

### Changed

- Removed the test notification action, the Test burner panel, and the in-app open-source licenses screen.
- Simplified **About** to version/update controls, a credit to [@1hehaq](https://github.com/1hehaq), a GitHub link, and a short independence/privacy note.
- Added the Dither Void launch video to the website and README.
- Updated the website, screenshots, and release metadata for 1.3.1.

### Fixed

- Reports now load past the first 50 items by requesting explicit page numbers and de-duplicating results, instead of stopping when the API omits `links.next`.

### Notes

- Release APKs are debug-signed. Verify checksums with `SHA256SUMS.txt`.
- Independent and unofficial; not affiliated with or endorsed by HackerOne.

## 0.3.1 — 2026-12-28

### Fixed

- Update prompt now renders release notes as Markdown instead of showing raw headings and bullets.

## 0.3.0 — 2026-12-28

### Added

- Download website at [hackerone-app.vercel.app](https://hackerone-app.vercel.app) for release downloads, checksums, and release notes.
- In-app update checker that reads `latest.json` from the website on launch and from **Settings → About**, shows the release notes when a newer version is available, and opens the matching download or GitHub release page.
- Release pipeline (`scripts/release.sh`) for repeatable Android and Linux builds, APK signature and 16 KB alignment checks, checksummed GitHub releases, and `site/latest.json` updates.
- Permissions page after connecting: allow notifications, enable app lock, and toggle screen-capture blocking before continuing to the app.

### Changed

- Onboarding connect form now sits in the bottom section of the page, below the HackerOne wordmark.

## 0.2.1 — 2026-12-28

### Changed

- Notifications now use the white H1 mark as both the status-bar small icon and the notification large icon, for Rune notifications and Android background checks, instead of the full dither launcher icon.
- Notification type labels now recognize payout and mention notifications.

## 0.2.0 — 2026-12-28

Rebuilt the app from scratch on the first Dither Void design system.

### Changed

- Black void surfaces with a native WGSL halftone dither shader, white type, and white primary buttons; interior screens add a soft fade over the dither.
- 8px radius on every control, card, field, chip, sheet, toggle, and overlay.
- Minimal copy across onboarding, connect, home, inbox, programs, reports, notifications, account, and settings; removed long descriptions, redundant eyebrows, and decorative icons.
- Cleaner component placement: compact top bars, grouped settings with dividers, consistent card spacing, and simplified empty states.
- Onboarding second page is the connect form on the same black dither background, with separate username and API token fields.
- Stronger 1.5px borders, deeper shadows, and opaque secondary text for readability over the dither.
- Native pull-to-refresh on every scrollable screen: elastic overscroll, a floating indicator, a 40pt trigger threshold, and refresh only when the pull is intentional; removed refresh icons.
- Native spring screen transitions with an opacity exit so the previous screen is never left hit-testable.
- App/System font setting in Settings; System uses the platform sans and monospace families.
- New Dither Void logo: the white H1 mark over a faded halftone dither, used for the adaptive launcher icon and docs.
- Hacktivity tab with in-app disclosure detail, filters, search, and sorting.
- Program and user logos load from HackerOne profile/program images.
- Performance pass: O(1) report/program/hacktivity lookups, index-based filtering and search, cached sorting, and virtualized long lists for smoother high-refresh-rate scrolling.
- Android background notification checks every 15 minutes via JobScheduler, including while the app is closed; local notifications remain content-tier aware.
- Updated screenshots and license notices for Rune Markdown and Rune Highlights.

### Kept

- All existing read-first features: inbox filters and sorting, report timelines, program scope/rewards/policy/updates/weaknesses/custom fields, notifications, profile, earnings, payouts, invitations, hacktivity, report intents, search, deep links, privacy cover, app lock, capture blocking, and encrypted local cache.
- Local notification polling, content-tier handling, unread tracking, and the test notification action.
- Notifications endpoint failures are isolated to the notifications screen and no longer show a global refresh banner.

## 0.1.0 — 2026-12-28

Initial release of HackerOne, an independent, read-first HackerOne client built with Rune.

### Included

- API-token connection with OS credential-store storage.
- Inbox, report timelines, program scope/rewards/policy/updates/weaknesses/custom fields, notifications, profile, earnings, payouts, invitations, hacktivity, and report intents.
- Local notifications with content-tier handling, unread tracking, and notification click routing.
- Futurist design system with Unbounded, Onest, and Martian Mono; dark default plus light/system themes; solid colours; Lucide icons.
- Encrypted local cache with fail-closed key handling, app-switcher privacy cover, Android screen-capture blocking, and optional Android app lock.
- HackerOne wordmark/H1 mark, electric-blue Dither Void onboarding, adaptive H1 launcher icon, `researcher://` deep links, 16 KB page-size alignment, and embedded third-party license texts.

### Known limitations

- Read-only; no report submission, comments, or state changes.
- Local notifications only; polling runs while the app is open.
- App lock is Android-only in the pinned Rune revision.
- iOS build is not verified on Linux.
- Release APKs require a maintainer-supplied keystore for production signing.
