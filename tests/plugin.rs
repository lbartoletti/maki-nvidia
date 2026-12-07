use std::path::Path;
use std::sync::Arc;

use maki_agent::tools::ToolRegistry;
use maki_lua::test_support::runtime;
use maki_lua::{PluginHost, PluginPermissions};
use maki_providers::model::Model;
use maki_providers::{Timeouts, plugin};
use serde_json::Value;

const PLUGIN_NAME: &str = "maki-nvidia";
const SLUG: &str = "nvidia";
const DISPLAY_NAME: &str = "NVIDIA NIM";
const API_KEY_ENV: &str = "NVIDIA_API_KEY";
const API_KEY: &str = "nvapi-test-key";
const NET_HOST: &str = "integrate.api.nvidia.com";
const KIMI: &str = "nvidia/moonshotai/kimi-k3.1-pro";
const MODEL_CONTEXT: u32 = 131_072;
const MODEL_OUTPUT: u32 = 16_384;

fn plugin_host() -> PluginHost {
    let dir = std::env::temp_dir().join(format!("maki-nvidia-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for var in [
        "HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
    ] {
        unsafe { std::env::set_var(var, &dir) };
    }
    unsafe { std::env::set_var(API_KEY_ENV, API_KEY) };

    let host = PluginHost::new(Arc::new(ToolRegistry::new())).unwrap();
    let mut permissions = PluginPermissions::from_approved(["net", "env"]);
    permissions.set_net_hosts(Some(Arc::from(vec![NET_HOST.to_owned()])));
    host.load_package(
        PLUGIN_NAME,
        Path::new(env!("CARGO_MANIFEST_DIR")),
        permissions,
        Default::default(),
    )
    .unwrap();
    plugin::commit_load();
    host
}

#[test]
fn registers_nvidia_provider() {
    let _host = plugin_host();
    assert_eq!(
        plugin::spec(SLUG).map(|spec| spec.display_name),
        Some(DISPLAY_NAME)
    );
}

#[test]
fn api_key_env_becomes_bearer_auth() {
    let _host = plugin_host();
    let provider = plugin::create(SLUG, Timeouts::default()).unwrap();
    runtime().block_on(provider.reload_auth()).unwrap();

    let headers = plugin::resolved_auth(SLUG).unwrap().headers;
    assert!(
        headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("authorization") && value == &format!("Bearer {API_KEY}")
        }),
        "{headers:?}"
    );
}

#[test]
fn kimi_row_declares_nim_limits_and_thinking() {
    let _host = plugin_host();
    let model = Model::from_spec(KIMI).unwrap();

    assert_eq!(model.context_window, MODEL_CONTEXT);
    assert_eq!(model.max_output_tokens, Some(MODEL_OUTPUT));
    assert!(model.supports_thinking());
    assert!(model.supports_vision());
    assert_eq!(
        model.thinking_fields.as_deref().and_then(|fields| {
            fields
                .levels
                .get(&maki_providers::Effort::Low)
                .and_then(|body| body.get("reasoning_effort"))
                .and_then(Value::as_str)
        }),
        Some("low")
    );
}
