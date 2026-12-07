# maki-nvidia

Use NVIDIA NIM in [maki](https://github.com/tontinton/maki) through an
OpenAI-compatible plugin provider.

The plugin structure is based on
[maki-claude](https://github.com/bzzimmy/maki-claude) and
[maki-antigravity](https://github.com/bzzimmy/maki-antigravity).

## Requirements

- maki 0.7.0 or newer
- an NVIDIA API key

## Install

Add the package to `~/.config/maki/init.lua`:

```lua
maki.pack.add({
  { src = "https://github.com/lbartoletti/maki-nvidia", version = "main" },
})
```

Approve the `nvidia` provider and network access to `integrate.api.nvidia.com`.

## Setup

Set the key in the environment:

```sh
export NVIDIA_API_KEY="your-key"
```

The key can also be stored in `~/.config/maki/providers.toml`:

```toml
[nvidia]
api_key = "your-key"
```

The default model is `nvidia/moonshotai/kimi-k3.1-pro`. Use `/model` to select
another available NIM model. The plugin asks NVIDIA's `/models` endpoint for
the current account catalog and keeps the bundled rows as offline defaults.

Kimi's supported thinking levels are mapped to `reasoning_effort` values.
Set the level with `/thinking`.

## Development

```sh
git clone https://github.com/lbartoletti/maki-nvidia.git
cd maki-nvidia
just check
just lint
just test
```

This project is not affiliated with or endorsed by NVIDIA.
