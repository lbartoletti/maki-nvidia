local SLUG = "nvidia"
local DISPLAY_NAME = "NVIDIA NIM"
local BASE_URL = "https://integrate.api.nvidia.com/v1"
local API_KEY_ENV = "NVIDIA_API_KEY"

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
})
