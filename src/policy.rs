//! The privacy notice and the "Your Privacy Choices" links, rendered from [`export`].

use std::fmt::Write as _;

use serde_json::Value;

use crate::{ProcessingActivity, export, needs_opt_out_link, processes_sensitive};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// Language of the notices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    Es,
}

/// Where the links go; a link without a URL isn't shown.
#[derive(Debug, Clone, Copy, Default)]
pub struct Links<'a> {
    /// Where consumers submit requests (default `US_PRIVACY_REQUESTS_URL`).
    pub requests: Option<&'a str>,
    /// "Your Privacy Choices": opt out of sale, targeted advertising and profiling.
    pub choices: Option<&'a str>,
    /// Where consumers manage their consent for sensitive data.
    pub consent: Option<&'a str>,
}

struct Text {
    title: &'static str,
    updated_at: &'static str,
    intro: &'static str,
    collected: &'static str,
    none: &'static str,
    sensitive: &'static str,
    processing: &'static str,
    purpose: &'static str,
    categories_label: &'static str,
    sources: &'static str,
    recipients: &'static str,
    retention: &'static str,
    third_parties: &'static str,
    no_third_parties: &'static str,
    shared: &'static str,
    third_parties_list: &'static str,
    sale_ads: &'static str,
    no_sale_ads: &'static str,
    sells: &'static str,
    targeted_advertising: &'static str,
    profiling: &'static str,
    opt_out_how: &'static str,
    rights: &'static str,
    rights_list: [&'static str; 5],
    rights_note: &'static str,
    how: &'static str,
    requests_link: &'static str,
    appeal: &'static str,
    no_discrimination: &'static str,
    choices: &'static str,
    sensitive_consent: &'static str,
    labels: [(&'static str, &'static str); 21],
}

const EN: Text = Text {
    title: "Privacy notice",
    updated_at: "Last updated on :date.",
    intro: "This notice explains how :name processes your personal data and the rights you have under the privacy laws of your state.",
    collected: "Personal data we process",
    none: "None.",
    sensitive: "Sensitive data: :types. We process it only with your consent where your state requires it.",
    processing: "Why we process it",
    purpose: "Purpose",
    categories_label: "Categories of personal data",
    sources: "Where it comes from",
    recipients: "Who we share it with",
    retention: "How long we keep it",
    third_parties: "Sharing with third parties",
    no_third_parties: "We do not share your personal data with third parties.",
    shared: "We share these categories of personal data with third parties: :categories.",
    third_parties_list: "Third parties: :names.",
    sale_ads: "Sale, targeted advertising and profiling",
    no_sale_ads: "We do not sell your personal data, use it for targeted advertising, or use it for profiling that produces legal or similarly significant effects.",
    sells: "We sell personal data.",
    targeted_advertising: "We process personal data for targeted advertising.",
    profiling: "We use personal data for profiling in furtherance of decisions that produce legal or similarly significant effects.",
    opt_out_how: "You can opt out at any time with the link below or with a Global Privacy Control signal from your browser.",
    rights: "Your rights",
    rights_list: [
        "Confirm whether we process your personal data and access it",
        "Correct inaccurate personal data",
        "Delete your personal data",
        "Get a copy of your personal data in a portable format",
        "Opt out of the sale of your personal data, targeted advertising and profiling",
    ],
    rights_note: "Some rights depend on your state.",
    how: "To exercise your rights:",
    requests_link: "Submit a request",
    appeal: "If we decline to act on your request, you can appeal our decision by replying to our answer or through the same request page. We will tell you in writing what we decided, and why. If we deny the appeal, you can contact your state attorney general.",
    no_discrimination: "We will not discriminate against you for exercising these rights.",
    choices: "Your Privacy Choices",
    sensitive_consent: "Manage your consent for sensitive data",
    labels: [
        ("racial_or_ethnic_origin", "racial or ethnic origin"),
        ("religious_beliefs", "religious beliefs"),
        ("health", "health data"),
        ("sex_life_or_orientation", "sex life or sexual orientation"),
        (
            "citizenship_or_immigration",
            "citizenship or immigration status",
        ),
        ("genetic", "genetic data"),
        ("biometric", "biometric data"),
        ("known_child", "data of a known child"),
        ("precise_geolocation", "precise geolocation"),
        ("national_origin", "national origin"),
        (
            "transgender_or_nonbinary_status",
            "transgender or nonbinary status",
        ),
        ("crime_victim_status", "status as a crime victim"),
        ("financial_account", "financial account data"),
        ("government_identifier", "government identifiers"),
        ("union_membership", "union membership"),
        ("neural_data", "neural data"),
        ("consumer_health", "consumer health data"),
        ("other", "other sensitive data"),
        ("processor", "processor"),
        ("third_party", "third party"),
        ("affiliate", "affiliate"),
    ],
};

const ES: Text = Text {
    title: "Aviso de privacidad",
    updated_at: "Última actualización: :date.",
    intro: "Este aviso explica cómo :name trata sus datos personales y los derechos que tiene según las leyes de privacidad de su estado.",
    collected: "Datos personales que tratamos",
    none: "Ninguno.",
    sensitive: "Datos sensibles: :types. Solo los tratamos con su consentimiento cuando su estado lo exige.",
    processing: "Por qué los tratamos",
    purpose: "Finalidad",
    categories_label: "Categorías de datos personales",
    sources: "De dónde provienen",
    recipients: "Con quién los compartimos",
    retention: "Cuánto tiempo los conservamos",
    third_parties: "Compartir con terceros",
    no_third_parties: "No compartimos sus datos personales con terceros.",
    shared: "Compartimos estas categorías de datos personales con terceros: :categories.",
    third_parties_list: "Terceros: :names.",
    sale_ads: "Venta, publicidad dirigida y elaboración de perfiles",
    no_sale_ads: "No vendemos sus datos personales, no los usamos para publicidad dirigida ni para elaborar perfiles que produzcan efectos legales o similarmente significativos.",
    sells: "Vendemos datos personales.",
    targeted_advertising: "Tratamos datos personales para publicidad dirigida.",
    profiling: "Usamos datos personales para elaborar perfiles en apoyo de decisiones que producen efectos legales o similarmente significativos.",
    opt_out_how: "Puede excluirse en cualquier momento con el enlace de abajo o con una señal Global Privacy Control de su navegador.",
    rights: "Sus derechos",
    rights_list: [
        "Confirmar si tratamos sus datos personales y acceder a ellos",
        "Corregir datos personales inexactos",
        "Eliminar sus datos personales",
        "Obtener una copia de sus datos personales en un formato portable",
        "Excluirse de la venta de sus datos personales, de la publicidad dirigida y de la elaboración de perfiles",
    ],
    rights_note: "Algunos derechos dependen de su estado.",
    how: "Para ejercer sus derechos:",
    requests_link: "Enviar una solicitud",
    appeal: "Si nos negamos a atender su solicitud, puede apelar nuestra decisión respondiendo a nuestra respuesta o desde la misma página de solicitudes. Le comunicaremos por escrito lo que decidimos y por qué. Si rechazamos la apelación, puede comunicarse con el fiscal general de su estado.",
    no_discrimination: "No lo discriminaremos por ejercer estos derechos.",
    choices: "Sus opciones de privacidad",
    sensitive_consent: "Gestionar su consentimiento para datos sensibles",
    labels: [
        ("racial_or_ethnic_origin", "origen racial o étnico"),
        ("religious_beliefs", "creencias religiosas"),
        ("health", "datos de salud"),
        (
            "sex_life_or_orientation",
            "vida sexual u orientación sexual",
        ),
        (
            "citizenship_or_immigration",
            "ciudadanía o situación migratoria",
        ),
        ("genetic", "datos genéticos"),
        ("biometric", "datos biométricos"),
        ("known_child", "datos de un menor conocido"),
        ("precise_geolocation", "geolocalización precisa"),
        ("national_origin", "origen nacional"),
        (
            "transgender_or_nonbinary_status",
            "condición de persona transgénero o no binaria",
        ),
        ("crime_victim_status", "condición de víctima de un delito"),
        ("financial_account", "datos de cuentas financieras"),
        ("government_identifier", "identificadores oficiales"),
        ("union_membership", "afiliación sindical"),
        ("neural_data", "datos neuronales"),
        ("consumer_health", "datos de salud del consumidor"),
        ("other", "otros datos sensibles"),
        ("processor", "encargado"),
        ("third_party", "tercero"),
        ("affiliate", "afiliada"),
    ],
};

fn text(locale: Locale) -> &'static Text {
    match locale {
        Locale::En => &EN,
        Locale::Es => &ES,
    }
}

impl Text {
    fn label<'a>(&self, key: &'a str) -> &'a str {
        self.labels
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(key, |(_, label)| label)
    }
}

fn strings(list: &Value) -> impl Iterator<Item = &str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn joined(list: &Value) -> String {
    strings(list).collect::<Vec<_>>().join(", ")
}

fn is_empty(list: &Value) -> bool {
    list.as_array().is_none_or(Vec::is_empty)
}

fn link(out: &mut String, url: &str, label: &str) {
    let _ = write!(out, "<a href=\"{}\">{}</a>", escape(url), escape(label));
}

fn entry(out: &mut String, term: &str, value: &str) {
    let _ = write!(out, "<dt>{}</dt><dd>{}</dd>", escape(term), escape(value));
}

fn paragraph(out: &mut String, text: &str) {
    let _ = write!(out, "<p>{}</p>", escape(text));
}

/// The links you must post: "Your Privacy Choices" when you sell, target ads or profile; the
/// sensitive data consent when you process sensitive data. Empty when none applies.
#[must_use]
pub fn privacy_choices(locale: Locale, links: Links<'_>) -> String {
    let t = text(locale);
    let mut inner = String::new();
    if let Some(url) = links.choices.filter(|_| needs_opt_out_link()) {
        link(&mut inner, url, t.choices);
    }
    if let Some(url) = links.consent.filter(|_| processes_sensitive()) {
        link(&mut inner, url, t.sensitive_consent);
    }
    if inner.is_empty() {
        return inner;
    }
    format!("<nav class=\"us-privacy-choices\">{inner}</nav>")
}

/// The privacy notice as an HTML `<article class="us-privacy-notice">`: the personal data
/// processed, each purpose, sharing with third parties, sale/targeted advertising/profiling, the
/// rights, how to make a request and appeal, and the choices links.
///
/// # Errors
///
/// When the query fails.
pub async fn privacy_notice(locale: Locale, links: Links<'_>) -> laravel::Result<String> {
    let t = text(locale);
    let data = export().await?;
    let updated_at = ProcessingActivity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.updated_at)
        .max();

    let mut out = String::from("<article class=\"us-privacy-notice\">");
    let _ = write!(out, "<h2>{}</h2>", escape(t.title));
    if let Some(at) = updated_at {
        let date = at.strftime("%m/%d/%Y").to_string();
        paragraph(&mut out, &t.updated_at.replace(":date", &date));
    }
    if let Some(name) = data["business"]["name"].as_str() {
        paragraph(&mut out, &t.intro.replace(":name", name));
    }

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.collected));
    if is_empty(&data["data_categories"]) {
        paragraph(&mut out, t.none);
    } else {
        paragraph(&mut out, &joined(&data["data_categories"]));
    }
    if !is_empty(&data["sensitive"]) {
        let types: Vec<&str> = strings(&data["sensitive"]).map(|k| t.label(k)).collect();
        paragraph(&mut out, &t.sensitive.replace(":types", &types.join(", ")));
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.processing));
    for activity in data["activities"].as_array().into_iter().flatten() {
        let _ = write!(
            out,
            "<section><h4>{}</h4><dl>",
            escape(activity["name"].as_str().unwrap_or_default())
        );
        entry(
            &mut out,
            t.purpose,
            activity["purpose"].as_str().unwrap_or_default(),
        );
        for (key, term) in [
            ("data_categories", t.categories_label),
            ("sources", t.sources),
        ] {
            if !is_empty(&activity[key]) {
                entry(&mut out, term, &joined(&activity[key]));
            }
        }
        if !is_empty(&activity["recipients"]) {
            let recipients: Vec<String> = activity["recipients"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| {
                    let name = r["name"].as_str().unwrap_or_default();
                    match r["role"].as_str() {
                        Some(role) => format!("{name} ({})", t.label(role)),
                        None => name.to_owned(),
                    }
                })
                .collect();
            entry(&mut out, t.recipients, &recipients.join(", "));
        }
        if let Some(retention) = activity["retention"].as_str().filter(|r| !r.is_empty()) {
            entry(&mut out, t.retention, retention);
        }
        out.push_str("</dl></section>");
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.third_parties));
    if is_empty(&data["third_parties"]) {
        paragraph(&mut out, t.no_third_parties);
    } else {
        if !is_empty(&data["shared_categories"]) {
            paragraph(
                &mut out,
                &t.shared
                    .replace(":categories", &joined(&data["shared_categories"])),
            );
        }
        paragraph(
            &mut out,
            &t.third_parties_list
                .replace(":names", &joined(&data["third_parties"])),
        );
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.sale_ads));
    let flags = [
        ("sells", t.sells),
        ("targeted_advertising", t.targeted_advertising),
        ("profiling", t.profiling),
    ];
    if flags.iter().all(|(key, _)| data[*key] != true) {
        paragraph(&mut out, t.no_sale_ads);
    } else {
        for (key, line) in flags {
            if data[key] == true {
                paragraph(&mut out, line);
            }
        }
        paragraph(&mut out, t.opt_out_how);
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3><ul>", escape(t.rights));
    for right in t.rights_list {
        let _ = write!(out, "<li>{}</li>", escape(right));
    }
    let _ = write!(
        out,
        "</ul><p>{}</p><p>{}",
        escape(t.rights_note),
        escape(t.how)
    );
    if let Some(url) = links.requests.or(data["business"]["requests_url"].as_str()) {
        out.push(' ');
        link(&mut out, url, t.requests_link);
    }
    if let Some(contact) = data["business"]["contact"].as_str() {
        let _ = write!(out, " &middot; {}", escape(contact));
    }
    out.push_str("</p>");
    paragraph(&mut out, t.appeal);
    paragraph(&mut out, t.no_discrimination);
    out.push_str(&privacy_choices(locale, links));
    out.push_str("</section></article>");
    Ok(out)
}
