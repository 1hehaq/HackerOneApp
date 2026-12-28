# Changelog

## 0.2.0 — 2026-12-28

Rebuilt the app from scratch on the first Dither Void design system.

### Changed

- Black void surfaces with a full-screen white/gray halftone dither, white type, and white primary buttons.
- 8px radius on every control, card, field, chip, sheet, toggle, and overlay.
- Minimal copy across onboarding, connect, home, inbox, programs, reports, notifications, account, and settings; removed long descriptions, redundant eyebrows, and decorative icons.
- Cleaner component placement: compact top bars, grouped settings with dividers, consistent card spacing, and simplified empty states.
- Monochrome profile stats and quieter account/settings actions.
- Updated app icon, screenshots, and license notices for Rune Markdown and Rune Highlights.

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
