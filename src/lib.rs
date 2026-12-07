//! US state privacy notices for Laravel for Rust: register each processing purpose with the
//! `laravel-rust-us-privacy` models it uses, and get everything the privacy notice must disclose
//! under the state laws: the categories of personal data, the purposes, the categories shared with
//! third parties and those third parties, whether you sell personal data or use it for targeted
//! advertising or profiling, the sensitive data you process, and how consumers exercise their
//! rights and appeal. [`privacy_notice`] and [`privacy_choices`] render them in English or
//! Spanish; `us-privacy:notices` prints them and warns which links you must post.

mod policy;

use std::collections::{BTreeMap, BTreeSet};

use laravel::config::{Config, Env};
use laravel::console::clap;
use laravel::container::Registrar;
use laravel::db::Json;
use laravel::foundation::ServiceProvider;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use policy::{Links, Locale, privacy_choices, privacy_notice};

/// One purpose for which you process personal data.
#[model(table = "us_privacy_processing_activities")]
pub struct ProcessingActivity {
    pub id: i64,
    pub name: String,
    pub purpose: String,
    pub consumers: Option<Json<Vec<String>>>,
    pub data_categories: Option<Json<Vec<String>>>,
    pub models: Option<Json<Vec<String>>>,
    pub sources: Option<Json<Vec<String>>>,
    pub recipients: Option<Json<Vec<Recipient>>>,
    pub retention: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProcessingActivity {
    /// Names of the recipients that are third parties: the notice lists them and the categories
    /// shared.
    #[must_use]
    pub fn third_parties(&self) -> Vec<String> {
        list(self.recipients.as_ref())
            .into_iter()
            .filter(|r| r.role.as_deref() == Some("third_party"))
            .map(|r| r.name)
            .collect()
    }
}

/// Who the data is disclosed to. `role`: `processor`, `third_party` or `affiliate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipient {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// A purpose to register.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    pub name: String,
    pub purpose: String,
    /// Such as customers, website visitors.
    pub consumers: Vec<String>,
    /// Categories of personal data, as the notice names them (contact data, purchase history...).
    pub data_categories: Vec<String>,
    /// Privacy model names (`ModelSpec::new("Customer", ..)`): their declared columns join in.
    pub models: Vec<String>,
    pub sources: Vec<String>,
    pub recipients: Vec<Recipient>,
    pub retention: Option<String>,
}

/// The business, as the notice names it. The states require at least one secure and reliable
/// way to submit requests (and to appeal), described in the notice.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Business {
    /// `US_PRIVACY_BUSINESS_NAME`, default `APP_NAME`.
    pub name: Option<String>,
    /// `US_PRIVACY_BUSINESS_CONTACT`.
    pub contact: Option<String>,
    /// `US_PRIVACY_REQUESTS_URL`: used when [`Links::requests`] is unset.
    pub requests_url: Option<String>,
}

pub(crate) fn business() -> Business {
    laravel::config::config().section::<Business>().clone()
}

fn list<T: Clone>(value: Option<&Json<Vec<T>>>) -> Vec<T> {
    value.map(|json| json.0.clone()).unwrap_or_default()
}

/// Register a purpose.
///
/// # Errors
///
/// When the insert fails.
pub async fn register(activity: Activity) -> laravel::Result<ProcessingActivity> {
    create!(ProcessingActivity {
        name: activity.name,
        purpose: activity.purpose,
        consumers: Some(Json(activity.consumers)),
        data_categories: Some(Json(activity.data_categories)),
        models: Some(Json(activity.models)),
        sources: Some(Json(activity.sources)),
        recipients: Some(Json(activity.recipients)),
        retention: activity.retention,
    })
    .await
}

type Row = BTreeMap<String, String>;

fn yes(row: &Row, key: &str) -> bool {
    row.get(key).is_some_and(|value| value == "true")
}

fn is_sensitive(row: &Row) -> bool {
    row.get("category").map(String::as_str) == Some("sensitive")
}

fn inventory_any(check: impl Fn(&Row) -> bool) -> bool {
    laravel_rust_us_privacy::privacy::inventory()
        .iter()
        .any(check)
}

/// The sensitive data types of `rows` (`other` when undeclared), sorted, without duplicates.
fn sensitive_types<'a>(rows: impl Iterator<Item = &'a Row>) -> Vec<String> {
    rows.filter(|row| is_sensitive(row))
        .map(|row| {
            row.get("sensitive_type")
                .filter(|t| !t.is_empty())
                .cloned()
                .unwrap_or_else(|| "other".into())
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn unique(values: impl Iterator<Item = String>) -> Vec<String> {
    values
        .filter(|v| !v.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Everything the privacy notice discloses: `business`, `data_categories`, `sensitive` (types),
/// `sells`, `targeted_advertising`, `profiling`, `third_parties`, `shared_categories` and
/// `activities` (by name), each with its declared columns (`personal_data`).
///
/// # Errors
///
/// When the query fails.
pub async fn export() -> laravel::Result<Value> {
    let inventory = laravel_rust_us_privacy::privacy::inventory();
    let activities = ProcessingActivity::query()
        .order_by(ProcessingActivity::name.asc())
        .get()
        .await?;
    let sharing: Vec<&ProcessingActivity> = activities
        .iter()
        .filter(|a| !a.third_parties().is_empty())
        .collect();
    let rendered: Vec<Value> = activities
        .iter()
        .map(|activity| {
            let models = list(activity.models.as_ref());
            let rows: Vec<&Row> = inventory
                .iter()
                .filter(|row| row.get("model").is_some_and(|m| models.contains(m)))
                .collect();
            let columns: Vec<Value> = rows
                .iter()
                .map(|row| {
                    json!({
                        "table": row.get("table"),
                        "column": row.get("column"),
                        "sensitive_type": row.get("sensitive_type"),
                        "sensitive": is_sensitive(row),
                        "sold": yes(row, "sold"),
                        "targeted_advertising": yes(row, "targeted_advertising"),
                        "profiling": yes(row, "profiling"),
                        "retention": row.get("retention").filter(|r| !r.is_empty()),
                    })
                })
                .collect();
            json!({
                "name": activity.name,
                "purpose": activity.purpose,
                "consumers": list(activity.consumers.as_ref()),
                "data_categories": list(activity.data_categories.as_ref()),
                "sensitive": sensitive_types(rows.iter().copied()),
                "personal_data": columns,
                "sources": list(activity.sources.as_ref()),
                "recipients": list(activity.recipients.as_ref()),
                "retention": activity.retention,
            })
        })
        .collect();
    Ok(json!({
        "business": business(),
        "data_categories": unique(activities.iter().flat_map(|a| list(a.data_categories.as_ref()))),
        "sensitive": sensitive_types(inventory.iter()),
        "sells": sells(),
        "targeted_advertising": targets_advertising(),
        "profiling": profiles(),
        "third_parties": unique(sharing.iter().flat_map(|a| a.third_parties())),
        "shared_categories": unique(sharing.iter().flat_map(|a| list(a.data_categories.as_ref()))),
        "activities": rendered,
    }))
}

#[must_use]
pub fn sells() -> bool {
    inventory_any(|row| yes(row, "sold"))
}

#[must_use]
pub fn targets_advertising() -> bool {
    inventory_any(|row| yes(row, "targeted_advertising"))
}

#[must_use]
pub fn profiles() -> bool {
    inventory_any(|row| yes(row, "profiling"))
}

#[must_use]
pub fn processes_sensitive() -> bool {
    inventory_any(is_sensitive)
}

/// The "Your Privacy Choices" (opt-out) link is needed when you sell, target ads or profile.
#[must_use]
pub fn needs_opt_out_link() -> bool {
    sells() || targets_advertising() || profiles()
}

fn joined(values: &Value) -> String {
    let text = values
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() { "none".into() } else { text }
}

/// `us-privacy:notices [--json]`: what the privacy notice discloses.
#[derive(clap::Parser)]
#[command(
    name = "us-privacy:notices",
    about = "Show what your privacy notice discloses under the US state privacy laws"
)]
pub struct NoticesCommand {
    /// Print everything the privacy notice discloses, as JSON.
    #[arg(long)]
    json: bool,
}

#[laravel::console::command]
impl NoticesCommand {
    async fn handle(self) -> laravel::Result<()> {
        let data = export().await?;
        if self.json {
            println!("{data:#}");
            return Ok(());
        }
        println!("Activity | Purpose | Categories | Recipients | Retention");
        for activity in data["activities"].as_array().into_iter().flatten() {
            let recipients: Vec<&str> = activity["recipients"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|r| r["name"].as_str())
                .collect();
            let dash = |text: String| if text.is_empty() { "-".into() } else { text };
            println!(
                "{} | {} | {} | {} | {}",
                activity["name"].as_str().unwrap_or_default(),
                activity["purpose"].as_str().unwrap_or_default(),
                dash(joined(&activity["data_categories"]).replace("none", "")),
                dash(recipients.join(", ")),
                activity["retention"].as_str().unwrap_or("-"),
            );
        }
        println!(
            "Third parties: {}. Sensitive: {}.",
            joined(&data["third_parties"]),
            joined(&data["sensitive"])
        );
        if needs_opt_out_link() {
            println!(
                "You sell personal data, target ads or profile: disclose it and post a \"Your Privacy Choices\" opt-out link."
            );
        }
        if processes_sensitive() {
            println!(
                "You process sensitive data: most states require the consumer's consent first (laravel-rust-us-privacy-opt-out)."
            );
        }
        Ok(())
    }
}

/// Registers the `us_privacy_processing_activities` migration and `us-privacy:notices`.
pub struct UsPrivacyNoticesServiceProvider;

impl ServiceProvider for UsPrivacyNoticesServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let get = |name: &str| env.get::<String>(name).filter(|value| !value.is_empty());
        config.set(Business {
            name: get("US_PRIVACY_BUSINESS_NAME").or_else(|| get("APP_NAME")),
            contact: get("US_PRIVACY_BUSINESS_CONTACT"),
            requests_url: get("US_PRIVACY_REQUESTS_URL"),
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.commands().add::<NoticesCommand>();
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
