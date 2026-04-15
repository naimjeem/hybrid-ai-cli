/**
 * API base URLs and local Ollama host. Override via environment variables.
 * Trailing slashes are normalized by each caller.
 */
export const OLLAMA_HOST = process.env.OLLAMA_HOST ?? 'http://127.0.0.1:11434';

/** OpenAI-compatible API root including `/v1` (used by OpenAI SDK `baseURL`). */
export const OPENAI_BASE_URL = process.env.OPENAI_BASE_URL ?? 'https://api.openai.com/v1';

/** Anthropic API origin; SDK appends `/v1/messages`. */
export const ANTHROPIC_BASE_URL = process.env.ANTHROPIC_BASE_URL ?? 'https://api.anthropic.com';

/** Google Generative Language API version root (e.g. `.../v1beta`). */
export const GEMINI_BASE_URL = process.env.GEMINI_BASE_URL ?? 'https://generativelanguage.googleapis.com/v1beta';

/** Zhipu GLM OpenAI-compatible API root (no trailing slash on path segment). */
export const ZHIPU_BASE_URL = process.env.ZHIPU_BASE_URL ?? 'https://open.bigmodel.cn/api/paas/v4';
