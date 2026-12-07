![Laravel Rust US Privacy Notices](banners/laravel-rust-us-privacy-notices.png)

# Laravel Rust US Privacy Notices

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-us-privacy-notices?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-us-privacy-notices/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-us-privacy-notices/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-us-privacy-notices/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-us-privacy-notices?style=flat-square)](LICENSE.md)

Privacy notices under the US state privacy laws for [Laravel for Rust](https://laravel.com/rust). Register each processing purpose with the [laravel-rust-us-privacy](https://github.com/jeffersongoncalves/laravel-rust-us-privacy) models it uses, and the crate gives you everything the notice must disclose:

- the categories of personal data and the purposes;
- the categories shared with third parties, and those third parties;
- whether you sell personal data or use it for targeted advertising or profiling;
- the sensitive data you process;
- how consumers exercise their rights and appeal.

The privacy notice and the "Your Privacy Choices" links render as HTML in English or Spanish.

Rust port of [jeffersongoncalves/laravel-us-privacy-notices](https://github.com/jeffersongoncalves/laravel-us-privacy-notices).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own: have the generated texts reviewed.

## Installation

```toml
[dependencies]
laravel-rust-us-privacy = { git = "https://github.com/jeffersongoncalves/laravel-rust-us-privacy" }
laravel-rust-us-privacy-notices = { git = "https://github.com/jeffersongoncalves/laravel-rust-us-privacy-notices" }
```

```rust
providers.add(UsPrivacyServiceProvider::new().model(/* columns with sold, targeted_advertising, sensitive_type */));
providers.add(laravel_rust_us_privacy_notices::UsPrivacyNoticesServiceProvider); // migration + us-privacy:notices
```

| Env | Default | |
|---|---|---|
| `US_PRIVACY_BUSINESS_NAME` | `APP_NAME` | The business, as the notice names it |
| `US_PRIVACY_BUSINESS_CONTACT` | | Email or address for requests and appeals |
| `US_PRIVACY_REQUESTS_URL` | | The request page, when `Links::requests` is unset |

## Usage

```rust
use laravel_rust_us_privacy_notices::{self as notices, Activity, Links, Locale, Recipient};

notices::register(Activity {
    name: "Orders".into(),
    purpose: "Deliver purchases".into(),
    data_categories: vec!["contact data".into()],
    models: vec!["Customer".into()],               // its declared columns join in
    recipients: vec![Recipient { name: "AdNet".into(), role: Some("third_party".into()) }],
    retention: Some("7 years".into()),
    ..Activity::default()
}).await?;

let links = Links { requests: Some("/privacy/requests"), choices: Some("/privacy/choices"), consent: Some("/privacy/consent") };
notices::privacy_notice(Locale::En, links).await?;  // <article class="us-privacy-notice">
notices::privacy_choices(Locale::Es, links);         // only the links you must post
notices::needs_opt_out_link();                       // you sell, target ads or profile
notices::processes_sensitive();
notices::export().await?;                            // JSON: everything the notice discloses
```

```bash
your-app us-privacy:notices          # table + warnings about the links you must post
your-app us-privacy:notices --json
```

Recipient roles: `processor`, `third_party`, `affiliate`. Third parties are listed by name, with the categories shared.

## Errors

Every async function returns `laravel::Result` (query errors). Differences from the PHP package: no Blade components (the functions return escaped HTML strings); dates in the notice are `m/d/Y` in UTC.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
