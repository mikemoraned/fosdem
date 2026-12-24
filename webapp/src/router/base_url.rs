use thiserror::Error;

#[derive(Debug, Error)]
#[error("host {0} is not allowed")]
pub struct HostNotAllowed(String);

pub fn base_url_from_host(host: &str) -> Result<String, HostNotAllowed> {
    let allowlist = ["fosdem.houseofmoran.io", "fosdem2024-staging.fly.dev"];
    if host == "localhost" || host.starts_with("localhost:") {
        Ok(format!("http://{}", host))
    } else if allowlist.contains(&host) {
        Ok(format!("https://{}", host))
    } else {
        Err(HostNotAllowed(host.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_localhost_uses_http() {
        assert_eq!(
            base_url_from_host("localhost:8000").unwrap(),
            "http://localhost:8000"
        );
    }

    #[test]
    fn test_allowlisted_host_uses_https() {
        assert_eq!(
            base_url_from_host("fosdem.houseofmoran.io").unwrap(),
            "https://fosdem.houseofmoran.io"
        );
    }

    #[test]
    fn test_other_host_is_rejected() {
        assert!(base_url_from_host("example.com").is_err());
    }
}
