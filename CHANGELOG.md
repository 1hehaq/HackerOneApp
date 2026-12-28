# Changelog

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
