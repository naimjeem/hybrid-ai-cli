# Hybrid AI CLI (hybrid-ai-cli)

A lightweight CLI tool that dynamically routes user prompts to either a **Local AI model** (for simple tasks, saving cost and preserving privacy) or a **Cloud AI model** (for complex logic and reasoning). 

Built as a proof-of-concept for **Hybrid Agentic Development**.

## Features

- **Cost Efficient & Fast**: Uses `ollama` (default: `llama3.2`) to quickly assess intent and execute simple queries locally.
- **Multi-Cloud Support**: For complex queries, connects to your choice of Cloud AI. Supports:
  - **OpenAI** (`gpt-4o`, `gpt-4-turbo`, etc.)
  - **Anthropic** (`claude-3-5-sonnet-latest`, `claude-3-opus-20240229`, etc.)
  - **Google Gemini** (`gemini-2.5-pro`, `gemini-2.5-flash`, etc.)
  - **Zhipu AI / GLM** (`glm-4`, etc.)
- **Seamless Integration**: A full-screen terminal chat UI for the interactive mode, plus fast single-shot commands.

## Setup

1. **Prerequisites**: Make sure you have [Ollama](https://ollama.com/) running locally with a model.
   ```bash
   ollama pull llama3.2
   ```

2. **API Key Setup**:
   Copy `.env.example` to `.env` and add your OpenAI API key:
   ```bash
   cp .env.example .env
   ```

3. **Install & Build**:
   ```bash
   npm install
   npm run build
   npm link
   ```
   *(We have already run these commands! The tool is ready to use.)*

## Usage

### Interactive Chat Mode

Start the full-screen terminal UI:
```bash
hyai chat
```
The TUI shows message cards, live route status, model labels, and a docked prompt area. Use `/clear` to reset the viewport and `/quit` to exit.

You can optionally specify models:
```bash
hyai chat --local-model phi3 --cloud-model gpt-4-turbo
```

### Single Ask Mode

Ask a single question:
```bash
hyai ask "Write an email to my boss asking for a day off"
```
*(This should be intelligently routed to your LOCAL model)*

```bash
hyai ask "Write a Python script that calculates the nth Fibonacci number efficiently using dynamic programming and logs the memory usage"
```
*(This should be intelligently routed to your CLOUD model)*

## Architecture

1. **Intent Router**: `src/router.ts` asks a fast local model if a prompt is "SIMPLE" or "COMPLEX".
2. **Local Handler**: `src/localHandler.ts` uses `ollama` SDK.
3. **Cloud Handler**: `src/cloudHandler.ts` uses `openai` SDK.

## Rust Port

A Rust scaffold now lives in [rust/README.md](/Users/naimuddinshahjalal/Codespace/Personal/hybrid-ai-poc/rust/README.md). It mirrors the current TypeScript boundaries with:

- `rust/src/cli.rs`
- `rust/src/router.rs`
- `rust/src/local.rs`
- `rust/src/cloud.rs`
- `rust/src/config.rs`

The Rust version is intentionally dependency-light for now so we can lock down routing behavior and unit tests before wiring in real Ollama or cloud HTTP clients.
