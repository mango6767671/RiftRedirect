//! Edit these, then rebuild. Use your PC's LAN IP or your domain, never 127.0.0.1.

/// Better-Reload backend ("port" in Config/config.json).
pub const BACKEND_URL: &str = "http://192.168.1.91:3551";

/// Party Hub: web login/register plus GraphQL over NSURLSession.
pub const USE_PARTYHUB: bool = true;
pub const LOGIN_URL: &str = "http://192.168.1.91:3551/login";
pub const REGISTER_URL: &str = "http://192.168.1.91:3551/register";

/// Requests to these domains (and their subdomains) go to BACKEND_URL.
pub const EPIC_DOMAINS: &[&str] = &[
    "ol.epicgames.com",
    "ol.epicgames.net",
    "on.epicgames.com",
    "ak.epicgames.com",
    "game-social.epicgames.com",
    "graphql.epicgames.com",
    "epicgames.dev",
];
