use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_us_privacy::{Field, ModelSpec, SensitiveType, UsField, UsPrivacyServiceProvider};
use laravel_rust_us_privacy_notices::{
    Activity, Links, Locale, Recipient, UsPrivacyNoticesServiceProvider, export,
    needs_opt_out_link, privacy_choices, privacy_notice, processes_sensitive, register,
};

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("US_PRIVACY_BUSINESS_NAME", "Acme & Co"),
            ("US_PRIVACY_REQUESTS_URL", "/privacy/requests"),
        ]))
        .with_providers(|providers| {
            providers.add(
                UsPrivacyServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(Field::new("email").targeted_advertising())
                        .field(
                            Field::new("location")
                                .sensitive_type(SensitiveType::PreciseGeolocation),
                        ),
                ),
            );
            providers.add(UsPrivacyNoticesServiceProvider);
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn discloses_sharing_flags_and_links() {
    app()
        .scope(async || {
            register(Activity {
                name: "Orders".into(),
                purpose: "Deliver purchases".into(),
                data_categories: vec!["contact data".into()],
                models: vec!["Customer".into()],
                sources: vec!["Directly from you".into()],
                recipients: vec![
                    Recipient {
                        name: "ShipFast".into(),
                        role: Some("processor".into()),
                    },
                    Recipient {
                        name: "AdNet".into(),
                        role: Some("third_party".into()),
                    },
                ],
                retention: Some("7 years".into()),
                ..Activity::default()
            })
            .await?;

            let data = export().await?;
            assert_eq!(data["sensitive"][0], "precise_geolocation");
            assert_eq!(data["targeted_advertising"], true);
            assert_eq!(data["sells"], false);
            assert_eq!(data["third_parties"][0], "AdNet");
            assert_eq!(data["shared_categories"][0], "contact data");
            assert_eq!(
                data["activities"][0]["personal_data"]
                    .as_array()
                    .map(Vec::len),
                Some(2)
            );
            assert!(needs_opt_out_link());
            assert!(processes_sensitive());

            let links = Links {
                choices: Some("/choices"),
                consent: Some("/consent"),
                ..Links::default()
            };
            let html = privacy_notice(Locale::En, links).await?;
            assert!(html.starts_with("<article class=\"us-privacy-notice\">"));
            assert!(html.contains("Acme &amp; Co"));
            assert!(html.contains("Sensitive data: precise geolocation."));
            assert!(html.contains("ShipFast (processor), AdNet (third party)"));
            assert!(html.contains("Third parties: AdNet."));
            assert!(html.contains("We process personal data for targeted advertising."));
            assert!(!html.contains("We sell personal data."));
            assert!(html.contains("<a href=\"/privacy/requests\">Submit a request</a>"));
            assert!(html.contains("<a href=\"/choices\">Your Privacy Choices</a>"));

            let es = privacy_notice(Locale::Es, Links::default()).await?;
            assert!(es.contains("Aviso de privacidad"));
            assert!(es.contains("geolocalización precisa"));
            assert!(privacy_choices(Locale::En, Links::default()).is_empty());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
