local SLUG = "nvidia"
local DISPLAY_NAME = "NVIDIA NIM"
local BASE_URL = "https://integrate.api.nvidia.com/v1"
local API_KEY_ENV = "NVIDIA_API_KEY"
local MODEL_CONTEXT = 131072
local MODEL_OUTPUT = 16384

local KIMI_THINKING = {
  low = { reasoning_effort = "low" },
  medium = { reasoning_effort = "medium" },
  high = { reasoning_effort = "high" },
}

maki.provider.register({
  slug = SLUG,
  display_name = DISPLAY_NAME,
  codec = "openai",
  base_url = BASE_URL,
  api_key_env = API_KEY_ENV,
  docs = {
    features = "OpenAI-compatible NIM API with reasoning effort support",
  },
  models = {
    {
      prefixes = { "moonshotai/kimi-k3.1-pro" },
      tier = "strong",
      default = true,
      context_window = MODEL_CONTEXT,
      max_output_tokens = MODEL_OUTPUT,
      supports_thinking = true,
      supports_vision = true,
      thinking_fields = KIMI_THINKING,
    },
    {
      prefixes = { "meta/llama-3.3-70b-instruct" },
      tier = "medium",
      default = true,
      context_window = MODEL_CONTEXT,
      max_output_tokens = MODEL_OUTPUT,
      supports_vision = false,
    },
    {
      prefixes = { "meta/llama-3.1-8b-instruct" },
      tier = "weak",
      default = true,
      context_window = MODEL_CONTEXT,
      max_output_tokens = MODEL_OUTPUT,
      supports_vision = false,
    },
  },
})
