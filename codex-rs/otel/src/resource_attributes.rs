use opentelemetry::KeyValue;
use opentelemetry_semantic_conventions as semconv;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub(crate) const ENV_ATTRIBUTE: &str = "env";
pub(crate) const HOST_NAME_ATTRIBUTE: &str = "host.name";
pub(crate) const SERVICE_NAME_ATTRIBUTE: &str = "service.name";
const SERVICE_VERSION_ATTRIBUTE: &str = semconv::attribute::SERVICE_VERSION;

pub(crate) fn build_resource_attributes(
    service_version: &str,
    environment: &str,
    configured_attributes: &BTreeMap<String, String>,
    extra_builtin_attributes: Vec<KeyValue>,
) -> Vec<KeyValue> {
    let mut attributes = vec![
        KeyValue::new(SERVICE_VERSION_ATTRIBUTE, service_version.to_string()),
        KeyValue::new(ENV_ATTRIBUTE, environment.to_string()),
    ];
    attributes.extend(extra_builtin_attributes);

    let protected_keys = protected_attribute_keys(&attributes);
    attributes.extend(
        configured_attributes
            .iter()
            .filter(|(key, _)| !protected_keys.contains(key.as_str()))
            .map(|(key, value)| KeyValue::new(key.clone(), value.clone())),
    );

    attributes
}

fn protected_attribute_keys(attributes: &[KeyValue]) -> BTreeSet<String> {
    let mut keys = BTreeSet::from([
        SERVICE_NAME_ATTRIBUTE.to_string(),
        SERVICE_VERSION_ATTRIBUTE.to_string(),
        ENV_ATTRIBUTE.to_string(),
        HOST_NAME_ATTRIBUTE.to_string(),
    ]);
    keys.extend(
        attributes
            .iter()
            .map(|attribute| attribute.key.as_str().to_string()),
    );
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn configured_resource_attributes_cannot_override_builtins() {
        let attributes = build_resource_attributes(
            "1.2.3",
            "prod",
            &BTreeMap::from([
                (
                    SERVICE_NAME_ATTRIBUTE.to_string(),
                    "spoofed-service".to_string(),
                ),
                (
                    SERVICE_VERSION_ATTRIBUTE.to_string(),
                    "spoofed-version".to_string(),
                ),
                (ENV_ATTRIBUTE.to_string(), "spoofed-env".to_string()),
                (HOST_NAME_ATTRIBUTE.to_string(), "spoofed-host".to_string()),
                ("deployment.team.name".to_string(), "codex".to_string()),
            ]),
            vec![KeyValue::new(HOST_NAME_ATTRIBUTE, "actual-host")],
        );

        let attrs = attributes
            .iter()
            .map(|attribute| {
                (
                    attribute.key.as_str().to_string(),
                    attribute.value.as_str().to_string(),
                )
            })
            .collect::<BTreeMap<_, _>>();

        assert_eq!(
            attrs.get(SERVICE_VERSION_ATTRIBUTE).map(String::as_str),
            Some("1.2.3")
        );
        assert_eq!(attrs.get(ENV_ATTRIBUTE).map(String::as_str), Some("prod"));
        assert_eq!(
            attrs.get(HOST_NAME_ATTRIBUTE).map(String::as_str),
            Some("actual-host")
        );
        assert_eq!(
            attrs.get("deployment.team.name").map(String::as_str),
            Some("codex")
        );
        assert!(!attrs.contains_key(SERVICE_NAME_ATTRIBUTE));
    }
}
