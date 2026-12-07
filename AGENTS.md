maki-nvidia is a Lua provider plugin for maki. It loads through the maki pack
system and keeps NVIDIA NIM support outside maki core.

## Code guidelines

- Keep the plugin small and use maki's OpenAI codec.
- Let `api_key_env` resolve `NVIDIA_API_KEY` and `providers.toml` credentials.
- Keep `plugin.toml` permissions aligned with the Lua declaration.
- Keep model rows limited to metadata that NIM documents.
- Avoid hooks when the OpenAI codec already provides the behavior.

## Testing

- `just check`
- `just lint`
- `just test`

Tests load the package through `PluginHost::load_package`. The provider registry
and environment are global, so run the suite with `cargo-nextest`.

## Documentation

The README is the canonical home for installation and usage instructions.
